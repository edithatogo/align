mod support;

use align::contracts::source_digest;
use align::interchange::*;
use std::sync::atomic::AtomicBool;

fn stop() -> AtomicBool {
    AtomicBool::new(false)
}

#[test]
fn canonical_json_round_trip_preserves_every_core_field() {
    let (document, _) = support::fixture();
    let bundle = export_bundle(
        &document,
        None,
        false,
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    let recovered = recover_bundle(
        &bundle.to_json(InterchangeLimits::default()).unwrap(),
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(
        recovered.document.normalized_json().unwrap(),
        document.normalized_json().unwrap()
    );
    assert_eq!(
        recovered.projection_verification,
        ProjectionVerification::NotIncluded
    );
    assert!(recovered.reviewed_assertion_claims.is_empty());
}

#[test]
fn review_state_is_exported_provenance_and_has_no_imported_authority_type() {
    let (document, texts) = support::fixture();
    let reviewed = support::reviewed(&document, &texts);
    let bundle = export_bundle(
        &document,
        Some(&reviewed),
        false,
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(bundle.reviewed_assertion_claims, ["map-a-b"]);
    assert!(
        bundle
            .losses
            .iter()
            .any(|l| l.code == LossCode::ReviewAuthorityNotTransferable)
    );
    let recovered = recover_bundle(
        &bundle.to_json(InterchangeLimits::default()).unwrap(),
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(recovered.reviewed_assertion_claims, ["map-a-b"]);
    // The recovered document remains the ordinary proposal-only wire contract.
    assert_eq!(
        serde_json::to_value(&recovered.document)
            .unwrap()
            .get("reviewed"),
        None
    );
}

#[test]
fn changed_companion_or_unbound_review_claim_is_rejected() {
    let (document, _) = support::fixture();
    let mut bundle = export_bundle(
        &document,
        None,
        false,
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    bundle.canonical_json = bundle
        .canonical_json
        .replace("Synthetic requirement a", "Different requirement a");
    assert_eq!(
        recover_bundle(
            &bundle.to_json(InterchangeLimits::default()).unwrap(),
            InterchangeLimits::default(),
            &stop()
        )
        .unwrap_err()
        .code(),
        "interchange_companion_mismatch"
    );
    let mut bundle = export_bundle(
        &document,
        None,
        false,
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    bundle
        .reviewed_assertion_claims
        .push("nonexistent-assertion".into());
    assert_eq!(
        recover_bundle(
            &bundle.to_json(InterchangeLimits::default()).unwrap(),
            InterchangeLimits::default(),
            &stop()
        )
        .unwrap_err()
        .code(),
        "invalid_exported_review_claim"
    );
}

#[test]
fn resource_limits_unknown_fields_and_cancellation_fail_before_export() {
    let (document, _) = support::fixture();
    let small = InterchangeLimits {
        max_bytes: 64,
        ..InterchangeLimits::default()
    };
    assert_eq!(
        export_bundle(&document, None, false, small, &stop())
            .unwrap_err()
            .code(),
        "interchange_byte_limit"
    );
    assert_eq!(
        export_bundle(
            &document,
            None,
            false,
            InterchangeLimits::default(),
            &AtomicBool::new(true)
        )
        .unwrap_err()
        .code(),
        "interchange_cancelled"
    );
    let bundle = export_bundle(
        &document,
        None,
        false,
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    let mut value = serde_json::to_value(bundle).unwrap();
    value["accepted"] = serde_json::json!(true);
    assert_eq!(
        recover_bundle(&value.to_string(), InterchangeLimits::default(), &stop())
            .unwrap_err()
            .code(),
        "invalid_interchange_json"
    );
}

#[test]
fn projection_integrity_is_checked_even_without_a_semantic_backend() {
    let (document, _) = support::fixture();
    let mut bundle = export_bundle(
        &document,
        None,
        false,
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    bundle.losses.extend([
        ProjectionLoss {
            code: LossCode::CanonicalCompanionRequired,
            assertion_id: None,
        },
        ProjectionLoss {
            code: LossCode::ContextAndAlternativesInCompanion,
            assertion_id: None,
        },
    ]);
    bundle.projection = Some(SemanticProjection {
        backend_revision: SEMANTIC_BACKEND_REVISION.into(),
        sssom_tsv: "unverified sidecar".into(),
        sssom_sha256: source_digest(b"different"),
        rdf_turtle: "unverified RDF".into(),
        rdf_sha256: source_digest(b"unverified RDF"),
    });
    assert_eq!(
        recover_bundle(
            &bundle.to_json(InterchangeLimits::default()).unwrap(),
            InterchangeLimits::default(),
            &stop()
        )
        .unwrap_err()
        .code(),
        "interchange_projection_mismatch"
    );
    let projection = bundle.projection.as_mut().unwrap();
    projection.backend_revision = "previous-codec.v1".into();
    projection.sssom_sha256 = source_digest(projection.sssom_tsv.as_bytes());
    let recovered = recover_bundle(
        &bundle.to_json(InterchangeLimits::default()).unwrap(),
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(
        recovered.document.normalized_json().unwrap(),
        document.normalized_json().unwrap()
    );
    assert_eq!(
        recovered.projection_verification,
        ProjectionVerification::UnsupportedBackend
    );
}

#[cfg(feature = "semantic")]
#[test]
fn correctly_hashed_sidecars_must_still_match_the_canonical_document() {
    let (document, _) = support::fixture();
    let baseline =
        export_bundle(&document, None, true, InterchangeLimits::default(), &stop()).unwrap();
    assert_eq!(
        recover_bundle(
            &baseline.to_json(InterchangeLimits::default()).unwrap(),
            InterchangeLimits::default(),
            &stop()
        )
        .unwrap()
        .projection_verification,
        ProjectionVerification::VerifiedCorrespondence
    );
    let mut changed_document = document.clone();
    changed_document.assertions[0].relation = align::contracts::Relation::Partial;
    let different = export_bundle(
        &changed_document,
        None,
        true,
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap()
    .projection
    .unwrap();
    for replace_rdf in [false, true] {
        let mut bundle = baseline.clone();
        let projection = bundle.projection.as_mut().unwrap();
        if replace_rdf {
            projection.rdf_turtle = different.rdf_turtle.clone();
            projection.rdf_sha256 = different.rdf_sha256.clone();
        } else {
            projection.sssom_tsv = different.sssom_tsv.clone();
            projection.sssom_sha256 = different.sssom_sha256.clone();
        }
        // Each sidecar has its correct digest, while the companion retains
        // the original full relation. Integrity alone cannot bind their meaning.
        assert_eq!(
            source_digest(projection.sssom_tsv.as_bytes()),
            projection.sssom_sha256
        );
        assert_eq!(
            source_digest(projection.rdf_turtle.as_bytes()),
            projection.rdf_sha256
        );
        assert_eq!(bundle.canonical_json, baseline.canonical_json);
        assert_eq!(bundle.document_sha256, baseline.document_sha256);
        assert_eq!(
            recover_bundle(
                &bundle.to_json(InterchangeLimits::default()).unwrap(),
                InterchangeLimits::default(),
                &stop()
            )
            .unwrap_err()
            .code(),
            "interchange_projection_mismatch",
            "replaced RDF sidecar: {replace_rdf}"
        );
    }
}

#[cfg(not(feature = "semantic"))]
#[test]
fn adapter_removal_preserves_json_recovery_with_an_explicit_unverified_projection() {
    let (document, _) = support::fixture();
    let mut bundle = export_bundle(
        &document,
        None,
        false,
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    bundle.losses.extend([
        ProjectionLoss {
            code: LossCode::CanonicalCompanionRequired,
            assertion_id: None,
        },
        ProjectionLoss {
            code: LossCode::ContextAndAlternativesInCompanion,
            assertion_id: None,
        },
    ]);
    bundle.projection = Some(SemanticProjection {
        backend_revision: SEMANTIC_BACKEND_REVISION.into(),
        sssom_tsv: "not qualified by this test".into(),
        sssom_sha256: source_digest(b"not qualified by this test"),
        rdf_turtle: "not qualified by this test".into(),
        rdf_sha256: source_digest(b"not qualified by this test"),
    });
    let recovered = recover_bundle(
        &bundle.to_json(InterchangeLimits::default()).unwrap(),
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(
        recovered.document.normalized_json().unwrap(),
        document.normalized_json().unwrap()
    );
    assert_eq!(
        recovered.projection_verification,
        ProjectionVerification::BackendUnavailable
    );
    assert_eq!(
        export_bundle(&document, None, true, InterchangeLimits::default(), &stop())
            .unwrap_err()
            .code(),
        "optional_backend_unavailable"
    );
}

#[cfg(feature = "semantic")]
#[test]
fn real_sssom_codec_preserves_direction_and_rdf_provenance() {
    let (document, texts) = support::fixture();
    let reviewed = support::reviewed(&document, &texts);
    let bundle = export_bundle(
        &document,
        Some(&reviewed),
        true,
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    let projection = bundle.projection.as_ref().unwrap();
    let inspected =
        inspect_sssom(&projection.sssom_tsv, InterchangeLimits::default(), &stop()).unwrap();
    assert_eq!(inspected.mapping_count, 1);
    assert_eq!(inspected.predicates, ["alignrel:full"]);
    assert!(!inspected.contains_exact_match_claim);
    assert!(projection.sssom_tsv.contains("documentary_reviewed"));
    assert!(
        projection
            .rdf_turtle
            .contains("http://www.w3.org/ns/prov#wasDerivedFrom")
    );
    assert!(
        projection
            .rdf_turtle
            .contains("urn:align:evidence:evidence-a")
    );
    let recovered = recover_bundle(
        &bundle.to_json(InterchangeLimits::default()).unwrap(),
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(
        recovered.projection_verification,
        ProjectionVerification::VerifiedCorrespondence
    );
    assert_eq!(
        recovered.document.normalized_json().unwrap(),
        document.normalized_json().unwrap()
    );
}

#[cfg(feature = "semantic")]
#[test]
fn tied_mapping_rows_and_negative_zero_round_trip_from_the_canonical_companion() {
    let (mut document, _) = support::fixture();
    let mut tied = document.assertions[0].clone();
    tied.id = "map-a-b-z".into();
    tied.method_revision = "manual.v2".into();
    tied.confidence = Some(-0.0);
    document.assertions.insert(0, tied);
    let bundle =
        export_bundle(&document, None, true, InterchangeLimits::default(), &stop()).unwrap();
    let recovered = recover_bundle(
        &bundle.to_json(InterchangeLimits::default()).unwrap(),
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(
        recovered.document.normalized_json().unwrap(),
        document.normalized_json().unwrap()
    );
    assert_eq!(
        recovered.projection_verification,
        ProjectionVerification::VerifiedCorrespondence
    );
    document.assertions.reverse();
    assert_eq!(
        export_bundle(&document, None, true, InterchangeLimits::default(), &stop()).unwrap(),
        bundle
    );
    document
        .assertions
        .iter_mut()
        .find(|a| a.id == "map-a-b-z")
        .unwrap()
        .confidence = Some(0.0);
    assert_eq!(
        export_bundle(&document, None, true, InterchangeLimits::default(), &stop()).unwrap(),
        bundle
    );
}

#[cfg(feature = "semantic")]
#[test]
fn compound_assertions_are_not_flattened_into_independent_binary_matches() {
    let (mut document, _) = support::fixture();
    let mut requirement = document.requirements[0].clone();
    requirement.id = "requirement-a-extra".into();
    document.requirements.push(requirement);
    document.assertions[0]
        .source_ids
        .push("requirement-a-extra".into());
    let bundle =
        export_bundle(&document, None, true, InterchangeLimits::default(), &stop()).unwrap();
    assert!(bundle.losses.contains(&ProjectionLoss {
        code: LossCode::CompoundMappingOmitted,
        assertion_id: Some("map-a-b".into())
    }));
    let projection = bundle.projection.as_ref().unwrap();
    assert_eq!(
        inspect_sssom(&projection.sssom_tsv, InterchangeLimits::default(), &stop())
            .unwrap()
            .mapping_count,
        0
    );
    assert!(
        projection
            .rdf_turtle
            .contains("urn:align:requirement:requirement-a-extra")
    );
    let recovered = recover_bundle(
        &bundle.to_json(InterchangeLimits::default()).unwrap(),
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(
        recovered.document.normalized_json().unwrap(),
        document.normalized_json().unwrap()
    );
}

#[cfg(feature = "semantic")]
#[test]
fn imported_skos_predicates_extras_and_blank_confidence_stay_distinct() {
    let input = include_str!("fixtures/interchange/skos.tsv");
    let inspected = inspect_sssom(input, InterchangeLimits::default(), &stop()).unwrap();
    assert!(inspected.contains_exact_match_claim);
    assert_eq!(inspected.mapping_count, 1);
    assert!(inspected.normalized_tsv.contains("skos:exactMatch"));
    assert!(inspected.normalized_tsv.contains("ext_note"));
    let alias = input.replace("skos:", "equivalence:");
    assert!(
        inspect_sssom(&alias, InterchangeLimits::default(), &stop())
            .unwrap()
            .contains_exact_match_claim
    );
    let different_namespace = input.replace(
        "http://www.w3.org/2004/02/skos/core#",
        "https://example.org/non-skos/",
    );
    assert!(
        !inspect_sssom(&different_namespace, InterchangeLimits::default(), &stop())
            .unwrap()
            .contains_exact_match_claim
    );
    let absolute_iri = input
        .replace(
            "#   skos: http://www.w3.org/2004/02/skos/core#",
            "#   alias: http:",
        )
        .replace(
            "skos:exactMatch",
            "alias://www.w3.org/2004/02/skos/core#exactMatch",
        );
    let absolute = inspect_sssom(&absolute_iri, InterchangeLimits::default(), &stop()).unwrap();
    assert!(!absolute.contains_exact_match_claim);
    assert_eq!(
        absolute.predicates,
        ["alias://www.w3.org/2004/02/skos/core#exactMatch"]
    );
    assert_eq!(
        inspect_sssom(
            &inspected.normalized_tsv,
            InterchangeLimits::default(),
            &stop()
        )
        .unwrap(),
        inspected
    );
    let nonfinite = input.replace("\t\tPreserve", "\tNaN\tPreserve");
    assert_eq!(
        inspect_sssom(&nonfinite, InterchangeLimits::default(), &stop())
            .unwrap_err()
            .code(),
        "invalid_sssom"
    );
}
