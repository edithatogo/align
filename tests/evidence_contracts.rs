mod support;
use align::contracts::*;
use align::evidence::*;

#[test]
fn complete_independent_source_spans_only_make_a_review_candidate() {
    let (document, texts) = support::fixture();
    let result = assess(&document, "map-a-b", &support::context(&texts)).unwrap();
    assert_eq!(result.disposition, "candidate_for_review");
    assert_eq!(result.state, DecisionState::NeedsReview);
    assert_eq!(result.valid_alternatives, 1);
    assert!(
        !serde_json::to_string(&result)
            .unwrap()
            .contains("Assess context.")
    );
}

#[test]
fn missing_or_wrong_source_bytes_cannot_become_valid_flags() {
    let (document, mut texts) = support::fixture();
    assert_eq!(
        assess(&document, "map-a-b", &EvidenceContext::default())
            .unwrap()
            .disposition,
        "abstain"
    );
    texts.insert("source-a".into(), "Changed source!".into());
    let result = assess(&document, "map-a-b", &support::context(&texts)).unwrap();
    assert_eq!(result.reasons, ["required_evidence_invalid"]);
}

#[test]
fn every_actual_premise_must_have_evidence_in_one_complete_alternative() {
    let (mut document, texts) = support::fixture();
    document.assertions[0].evidence_sets =
        vec![vec!["evidence-a".into()], vec!["evidence-b".into()]];
    let result = assess(&document, "map-a-b", &support::context(&texts)).unwrap();
    assert_eq!(result.valid_alternatives, 0);
    assert_eq!(result.disposition, "abstain");
    // Multiple partial alternatives are not stitched into a false complete witness.
}

#[test]
fn many_to_many_witness_requires_all_four_bound_premises() {
    let (mut document, texts) = support::fixture();
    for (index, suffix, start) in [(0usize, "a2", 7u64), (1, "b2", 9)] {
        let mut requirement = document.requirements[index].clone();
        requirement.id = format!("requirement-{suffix}");
        requirement.label = "The context clause".into();
        document.requirements.push(requirement);
        let mut span = document.evidence[index].clone();
        span.id = format!("evidence-{suffix}");
        span.requirement_id = format!("requirement-{suffix}");
        span.start = start;
        span.end = start + 7;
        span.span_sha256 = source_digest(b"context");
        document.evidence.push(span);
        document.assertions[0].evidence_sets[0].push(format!("evidence-{suffix}"));
    }
    document.assertions[0]
        .source_ids
        .push("requirement-a2".into());
    document.assertions[0]
        .target_ids
        .push("requirement-b2".into());
    assert_eq!(
        assess(&document, "map-a-b", &support::context(&texts))
            .unwrap()
            .disposition,
        "candidate_for_review"
    );
    document.assertions[0].evidence_sets[0].pop();
    assert_eq!(
        assess(&document, "map-a-b", &support::context(&texts))
            .unwrap()
            .disposition,
        "abstain"
    );
}

#[test]
fn an_extra_unrelated_premise_does_not_count_as_support() {
    let (mut document, texts) = support::fixture();
    let mut requirement = document.requirements[0].clone();
    requirement.id = "requirement-extra".into();
    document.requirements.push(requirement);
    document.evidence[0].requirement_id = "requirement-extra".into();
    assert_eq!(
        assess(&document, "map-a-b", &support::context(&texts))
            .unwrap()
            .disposition,
        "abstain"
    );
}

#[test]
fn utf8_boundaries_and_span_hashes_use_actual_source_bytes() {
    let (mut document, mut texts) = support::fixture();
    texts.insert("source-a".into(), "é context".into());
    let bytes = texts["source-a"].as_bytes();
    document.sources[0].sha256 = source_digest(bytes);
    document.sources[0].byte_len = bytes.len() as u64;
    document.evidence[0].source_sha256 = source_digest(bytes);
    document.evidence[0].start = 1;
    document.evidence[0].end = 2;
    document.evidence[0].span_sha256 = source_digest(&bytes[1..2]);
    assert_eq!(
        assess(&document, "map-a-b", &support::context(&texts))
            .unwrap()
            .disposition,
        "abstain"
    );
    document.evidence[0].start = 0;
    document.evidence[0].span_sha256 = source_digest("é".as_bytes());
    assert_eq!(
        assess(&document, "map-a-b", &support::context(&texts))
            .unwrap()
            .disposition,
        "candidate_for_review"
    );
}

#[test]
fn metadata_rights_cannot_override_trusted_source_rights() {
    let (document, texts) = support::fixture();
    let mut context = support::context(&texts);
    context.sources.get_mut("source-a").unwrap().rights = SourceRights::Restricted;
    assert_eq!(
        assess(&document, "map-a-b", &context).unwrap().reasons,
        ["privacy_veto"]
    );
    context.allow_restricted = true;
    assert_eq!(
        assess(&document, "map-a-b", &context).unwrap().reasons,
        ["privacy_veto"]
    );
}

#[test]
fn source_revision_must_match_and_calibration_is_external() {
    let (mut document, texts) = support::fixture();
    let mut context = support::context(&texts);
    context.sources.get_mut("source-a").unwrap().revision = "different.v2";
    assert_eq!(
        assess(&document, "map-a-b", &context).unwrap().disposition,
        "abstain"
    );
    context.sources.get_mut("source-a").unwrap().revision = "source.v1";
    document.assertions[0].confidence = Some(0.99);
    document.assertions[0].model_revision = Some("model.v1".into());
    assert_eq!(
        assess(&document, "map-a-b", &context).unwrap().reasons,
        ["uncalibrated"]
    );
    context
        .calibrated_assertion_digests
        .insert(assertion_digest(&document, "map-a-b").unwrap());
    assert_eq!(
        assess(&document, "map-a-b", &context).unwrap().state,
        DecisionState::NeedsReview
    );
    document.assertions[0].model_revision = Some("model.v2".into());
    assert_eq!(
        assess(&document, "map-a-b", &context).unwrap().disposition,
        "abstain"
    );
}

#[test]
fn unavailable_inapplicable_uncertain_or_conflicting_evidence_stays_unreviewed() {
    let (document, texts) = support::fixture();
    for availability in [
        Availability::Missing,
        Availability::Unknown,
        Availability::Negative,
    ] {
        let mut changed = document.clone();
        changed.requirements[0].availability = availability;
        assert_eq!(
            assess(&changed, "map-a-b", &support::context(&texts))
                .unwrap()
                .disposition,
            "abstain"
        );
    }
    let mut changed = document.clone();
    changed.assertions[0].applicability = Applicability::NotApplicable;
    assert_eq!(
        assess(&changed, "map-a-b", &support::context(&texts))
            .unwrap()
            .disposition,
        "abstain"
    );
    changed = document.clone();
    changed.assertions[0].uncertain = true;
    assert_eq!(
        assess(&changed, "map-a-b", &support::context(&texts))
            .unwrap()
            .reasons,
        ["uncertain"]
    );
    let mut context = support::context(&texts);
    context.conflicting_assertion_ids.insert("map-a-b".into());
    assert_eq!(
        assess(&document, "map-a-b", &context).unwrap().disposition,
        "escalate"
    );
}

#[test]
fn shared_ranges_and_alternative_references_do_not_repeat_hash_work() {
    let (mut document, texts) = support::fixture();
    let mut short = document.evidence[1].clone();
    short.id = "short-b".into();
    short.start = 9;
    short.end = 16;
    short.span_sha256 = source_digest(b"context");
    let mut duplicate_range = short.clone();
    duplicate_range.id = "same-range-b".into();
    document.evidence.extend([short, duplicate_range]);
    document.assertions[0]
        .evidence_sets
        .push(vec!["evidence-a".into(), "short-b".into()]);
    document.assertions[0]
        .evidence_sets
        .push(vec!["evidence-a".into(), "same-range-b".into()]);
    let context = support::context(&texts);
    let result = assess(&document, "map-a-b", &context).unwrap();
    assert_eq!(result.valid_alternatives, 3);
    // Two source ranges, one distinct shorter span, and two metadata digests.
    // Whole-source spans reuse the observed source digest, even under distinct IDs.
    assert_eq!(result.work.hash_operations, 5);
    assert_eq!(result.work.evidence_references, 6);
    let exact = EvidenceLimits {
        max_hash_bytes: result.work.hash_bytes,
        max_hash_operations: 5,
        max_evidence_references: 6,
    };
    assert_eq!(
        result,
        assess_with_limits(&document, "map-a-b", &context, exact).unwrap()
    );
    for limits in [
        EvidenceLimits {
            max_hash_bytes: exact.max_hash_bytes - 1,
            ..exact
        },
        EvidenceLimits {
            max_hash_operations: 4,
            ..exact
        },
        EvidenceLimits {
            max_evidence_references: 5,
            ..exact
        },
    ] {
        assert_eq!(
            assess_with_limits(&document, "map-a-b", &context, limits)
                .unwrap_err()
                .code(),
            "evidence_work_budget_exceeded"
        );
    }
}

#[test]
fn observed_size_revision_and_rights_are_checked_before_source_hashing() {
    let (document, texts) = support::fixture();
    for mismatch in 0..3 {
        let mut context = support::context(&texts);
        context.sources.remove("source-b");
        let source = context.sources.get_mut("source-a").unwrap();
        match mismatch {
            0 => source.text = "A different observed length",
            1 => source.revision = "wrong-revision",
            _ => source.rights = SourceRights::Restricted,
        }
        let limits = EvidenceLimits {
            max_hash_operations: 2,
            ..EvidenceLimits::default()
        };
        let result = assess_with_limits(&document, "map-a-b", &context, limits).unwrap();
        assert_eq!(result.disposition, "abstain");
        assert_eq!(result.work.hash_operations, 2); // Scoped and binding metadata only.
        assert_eq!(result.valid_alternatives, 0);
    }
}

#[test]
fn repeated_span_ids_cannot_hide_independently_wrong_expected_bytes() {
    let (mut document, texts) = support::fixture();
    let mut other = document.evidence[1].clone();
    other.id = "wrong-digest-b".into();
    other.span_sha256 = source_digest(b"Different bytes");
    document.evidence.push(other);
    document.assertions[0]
        .evidence_sets
        .push(vec!["evidence-a".into(), "wrong-digest-b".into()]);
    let result = assess(&document, "map-a-b", &support::context(&texts)).unwrap();
    assert_eq!(result.valid_alternatives, 1);
    assert_eq!(result.work.hash_operations, 4); // Two sources, two metadata digests.
}

#[test]
fn hash_budget_is_checked_before_even_the_first_digest_and_cannot_be_relaxed() {
    let (document, texts) = support::fixture();
    let limits = EvidenceLimits {
        max_hash_bytes: 1,
        ..EvidenceLimits::default()
    };
    assert_eq!(
        assess_with_limits(&document, "map-a-b", &support::context(&texts), limits)
            .unwrap_err()
            .code(),
        "evidence_work_budget_exceeded"
    );
    let excessive = EvidenceLimits {
        max_hash_bytes: EvidenceLimits::default().max_hash_bytes + 1,
        ..EvidenceLimits::default()
    };
    assert_eq!(
        assess_with_limits(&document, "map-a-b", &support::context(&texts), excessive)
            .unwrap_err()
            .code(),
        "invalid_evidence_limits"
    );
}

#[test]
fn reviewer_scope_revision_length_and_history_accessors_are_enforced() {
    let (document, texts) = support::fixture();
    let mut long_rev_ctx = support::context(&texts);
    let long_revision = "r".repeat(257);
    long_rev_ctx.sources.get_mut("source-a").unwrap().revision = &long_revision;
    assert_eq!(
        assess(&document, "map-a-b", &long_rev_ctx)
            .unwrap_err()
            .code(),
        "invalid_source_context"
    );

    let mut reviewers = TrustedReviewers::new();
    assert_eq!(
        reviewers
            .register("rev-empty", std::collections::BTreeSet::new())
            .unwrap_err()
            .code(),
        "invalid_reviewer_scope"
    );
    let scope = std::collections::BTreeSet::from(["edition-a".into(), "edition-b".into()]);
    reviewers.register("rev-1", scope.clone()).unwrap();
    assert_eq!(
        reviewers.register("rev-1", scope).unwrap_err().code(),
        "duplicate_reviewer"
    );

    let history = support::history(&document, &texts, "map-a-b");
    let latest = history.latest();
    assert_eq!(latest.sequence(), 1);
    assert_eq!(latest.binding_digest().len(), 64);
    assert!(
        latest
            .binding_digest()
            .bytes()
            .all(|b| b.is_ascii_hexdigit())
    );
}
