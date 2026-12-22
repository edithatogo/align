mod support;
use align::contracts::*;

#[test]
fn synthetic_round_trip_retains_direction_rights_and_times() {
    let (document, _) = support::fixture();
    let json = document.normalized_json().unwrap();
    let restored = AlignmentDocument::from_json(&json).unwrap();
    assert_eq!(restored, document);
    assert_eq!(restored.assertions[0].source_ids, ["requirement-a"]);
    assert_eq!(restored.assertions[0].target_ids, ["requirement-b"]);
    assert_eq!(restored.sources[0].rights, SourceRights::Synthetic);
    assert_eq!(restored.editions[0].effective_at, Some(1_700_000_000));
    assert!(!json.contains("Assess context."));
}

#[test]
fn permissible_record_and_evidence_order_is_normalized_but_direction_is_not() {
    let (document, _) = support::fixture();
    let mut reordered = document.clone();
    reordered.frameworks.reverse();
    reordered.editions.reverse();
    reordered.sources.reverse();
    reordered.requirements.reverse();
    reordered.evidence.reverse();
    reordered.assertions[0].evidence_sets[0].reverse();
    assert_eq!(
        document.normalized_json().unwrap(),
        reordered.normalized_json().unwrap()
    );
    let assertion = &mut reordered.assertions[0];
    std::mem::swap(&mut assertion.source_ids, &mut assertion.target_ids);
    assert_ne!(document.digest().unwrap(), reordered.digest().unwrap());
}

#[test]
fn unknown_fields_versions_and_duplicate_json_keys_fail() {
    let (document, _) = support::fixture();
    let json = document.normalized_json().unwrap();
    let with_authority = json.replacen('{', "{\"approved\":true,", 1);
    assert_eq!(
        AlignmentDocument::from_json(&with_authority)
            .unwrap_err()
            .code(),
        "invalid_json_contract"
    );
    let duplicate = json.replacen(
        "\"schema_version\":1",
        "\"schema_version\":1,\"schema_version\":1",
        1,
    );
    assert_eq!(
        AlignmentDocument::from_json(&duplicate).unwrap_err().code(),
        "invalid_json_contract"
    );
    let mut future = document;
    future.schema_version = 2;
    assert_eq!(
        future.validate().unwrap_err().code(),
        "unsupported_schema_version"
    );
}

#[test]
fn duplicate_malformed_and_unresolved_identifiers_fail_without_echoing_input() {
    let (document, _) = support::fixture();
    let mut duplicate = document.clone();
    duplicate
        .requirements
        .push(duplicate.requirements[0].clone());
    assert_eq!(
        duplicate.validate().unwrap_err().code(),
        "duplicate_identifier"
    );
    let mut malformed = document.clone();
    malformed.requirements[0].id = "secret source text\n".into();
    let error = malformed.validate().unwrap_err();
    assert_eq!(error.to_string(), "invalid_identifier");
    assert!(!format!("{error:?}").contains("secret"));
    let mut unknown = document;
    unknown.assertions[0].target_ids = vec!["absent".into()];
    assert_eq!(
        unknown.validate().unwrap_err().code(),
        "unknown_assertion_premise"
    );
}

#[test]
fn invalid_span_or_edition_fails_structural_validation() {
    let (document, _) = support::fixture();
    let mut invalid = document.clone();
    invalid.evidence[0].end += 1;
    assert_eq!(invalid.validate().unwrap_err().code(), "invalid_span_bound");
    invalid = document;
    invalid.evidence[0].edition_id = "edition-b".into();
    assert_eq!(
        invalid.validate().unwrap_err().code(),
        "evidence_scope_mismatch"
    );
}

#[test]
fn finite_confidence_bounds_and_negative_zero_are_explicit() {
    let (mut document, _) = support::fixture();
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.1, 1.1] {
        document.assertions[0].confidence = Some(value);
        assert_eq!(
            document.validate().unwrap_err().code(),
            "invalid_confidence"
        );
    }
    document.assertions[0].confidence = Some(-0.0);
    let negative_zero = document.normalized_json().unwrap();
    document.assertions[0].confidence = Some(0.0);
    assert_eq!(negative_zero, document.normalized_json().unwrap());
}

#[test]
fn missing_unknown_negative_and_not_applicable_are_distinct() {
    let (mut document, _) = support::fixture();
    let mut encodings = std::collections::BTreeSet::new();
    for state in [
        Availability::Present,
        Availability::Missing,
        Availability::Unknown,
        Availability::Negative,
    ] {
        document.requirements[0].availability = state;
        encodings.insert(document.normalized_json().unwrap());
    }
    assert_eq!(encodings.len(), 4);
    document.requirements[0].applicability = Applicability::NotApplicable;
    assert!(
        document
            .normalized_json()
            .unwrap()
            .contains("not_applicable")
    );
}

#[test]
fn wire_and_record_bounds_are_enforced() {
    assert_eq!(
        AlignmentDocument::from_json(&" ".repeat(MAX_INPUT_BYTES + 1))
            .unwrap_err()
            .code(),
        "input_too_large"
    );
    let (mut document, _) = support::fixture();
    document.frameworks = vec![document.frameworks[0].clone(); MAX_RECORDS + 1];
    assert_eq!(document.validate().unwrap_err().code(), "record_limit");
}

#[test]
fn aggregate_source_bytes_are_bounded_before_evidence_work() {
    let (mut document, _) = support::fixture();
    document.sources[0].byte_len = MAX_SOURCE_BYTES;
    document.sources[1].byte_len = MAX_SOURCE_BYTES;
    for suffix in ["c", "d", "e"] {
        let mut source = document.sources[0].clone();
        source.id = format!("source-{suffix}");
        document.sources.push(source);
    }
    assert_eq!(
        document.validate().unwrap_err().code(),
        "total_source_size_bound"
    );
}

#[test]
fn duplicate_alternatives_and_overlapping_premises_are_not_silent() {
    let (mut document, _) = support::fixture();
    document.assertions[0]
        .evidence_sets
        .push(vec!["evidence-b".into(), "evidence-a".into()]);
    assert_eq!(
        document.validate().unwrap_err().code(),
        "duplicate_evidence_alternative"
    );
    document.assertions[0].evidence_sets.pop();
    document.assertions[0].target_ids = vec!["requirement-a".into()];
    assert_eq!(
        document.validate().unwrap_err().code(),
        "overlapping_premises"
    );
}

#[test]
fn remaining_contract_validation_errors_are_explicit() {
    let (document, _) = support::fixture();

    let mut bad_sha = document.clone();
    bad_sha.sources[0].sha256 = "not-a-sha256".into();
    assert_eq!(bad_sha.validate().unwrap_err().code(), "invalid_sha256");

    let mut zero_source = document.clone();
    zero_source.sources[0].byte_len = 0;
    assert_eq!(
        zero_source.validate().unwrap_err().code(),
        "source_size_bound"
    );

    let mut bad_edition = document.clone();
    bad_edition.editions[0].framework_id = "missing-framework".into();
    assert_eq!(
        bad_edition.validate().unwrap_err().code(),
        "unknown_edition_reference"
    );

    let mut bad_req_edition = document.clone();
    bad_req_edition.requirements[0].edition_id = "missing-edition".into();
    assert_eq!(
        bad_req_edition.validate().unwrap_err().code(),
        "unknown_requirement_edition"
    );

    let mut bad_span_sha = document.clone();
    bad_span_sha.evidence[0].source_sha256 = "0".repeat(64);
    assert_eq!(
        bad_span_sha.validate().unwrap_err().code(),
        "evidence_source_mismatch"
    );

    let mut too_many_alts = document.clone();
    too_many_alts.assertions[0].evidence_sets =
        (0..=64).map(|_| vec!["evidence-a".into()]).collect();
    assert_eq!(
        too_many_alts.validate().unwrap_err().code(),
        "evidence_alternative_limit"
    );

    let mut empty_alt = document.clone();
    empty_alt.assertions[0].evidence_sets = vec![vec![]];
    assert_eq!(
        empty_alt.validate().unwrap_err().code(),
        "evidence_set_limit"
    );

    let mut unknown_span = document;
    unknown_span.assertions[0].evidence_sets = vec![vec!["missing-span".into()]];
    assert_eq!(
        unknown_span.validate().unwrap_err().code(),
        "unknown_evidence_span"
    );
}
