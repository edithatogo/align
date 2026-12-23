mod support;

use align::contracts::*;
use align::evidence::DecisionState;

// Hand-authored wire fixture, independent of the serializer. The source digest
// is only declared metadata: this fixture claims no observed source or review.
const VERSION_ONE: &str = r#"{"schema_version":1,"frameworks":[{"id":"framework","label":"Invented framework"}],"editions":[{"id":"edition","framework_id":"framework","revision":"edition.v1","source_id":"source","effective_at":null,"known_at":0}],"sources":[{"id":"source","revision":"source.v1","sha256":"0000000000000000000000000000000000000000000000000000000000000000","byte_len":1,"rights":"synthetic"}],"requirements":[{"id":"a","edition_id":"edition","label":"Invented A","applicability":"applicable","availability":"present"},{"id":"b","edition_id":"edition","label":"Invented B","applicability":"unknown","availability":"missing"}],"evidence":[],"assertions":[{"id":"a-to-b","source_ids":["a"],"target_ids":["b"],"relation":"related","applicability":"unknown","confidence":null,"uncertain":true,"evidence_sets":[],"method_revision":"manual.v1","configuration_sha256":"0000000000000000000000000000000000000000000000000000000000000000","model_revision":null}]}"#;

#[test]
fn frozen_v1_wire_fixture_retains_exact_documented_encoding() {
    let document = AlignmentDocument::from_json(VERSION_ONE).unwrap();
    assert_eq!(SCHEMA_VERSION, 1);
    assert_eq!(document.normalized_json().unwrap(), VERSION_ONE);
    assert_eq!(document.assertions[0].source_ids, ["a"]);
    assert_eq!(document.assertions[0].target_ids, ["b"]);
    assert_eq!(
        document.requirements[1].applicability,
        Applicability::Unknown
    );
    assert_eq!(document.requirements[1].availability, Availability::Missing);
}

#[test]
fn unsupported_versions_and_imported_authority_have_stable_diagnostics() {
    for version in [0, 2, u32::MAX] {
        let input = VERSION_ONE.replacen(
            "\"schema_version\":1",
            &format!("\"schema_version\":{version}"),
            1,
        );
        assert_eq!(
            AlignmentDocument::from_json(&input).unwrap_err().code(),
            "unsupported_schema_version"
        );
    }
    for input in [
        "{",
        r#"{"schema_version":1}"#,
        &VERSION_ONE.replacen('{', "{\"reviewed\":true,", 1),
        &VERSION_ONE.replacen("\"id\":\"a\"", "\"id\":\"a\",\"id\":\"a\"", 1),
    ] {
        assert_eq!(
            AlignmentDocument::from_json(input).unwrap_err().code(),
            "invalid_json_contract"
        );
    }
}

#[test]
fn public_error_and_enum_contracts_compile_and_serialize_without_source_text() {
    fn accepts_standard_error(error: &dyn std::error::Error) -> String {
        error.to_string()
    }
    let error = AlignmentDocument::from_json("invented private diagnostic text").unwrap_err();
    assert_eq!(accepts_standard_error(&error), "invalid_json_contract");
    assert_eq!(
        serde_json::to_string(&Relation::Contradicts).unwrap(),
        "\"contradicts\""
    );
    assert_eq!(
        serde_json::to_string(&SourceRights::PublicCleared).unwrap(),
        "\"public_cleared\""
    );
    assert_eq!(
        serde_json::to_string(&DecisionState::Withdrawn).unwrap(),
        "\"withdrawn\""
    );
}

#[test]
fn proposal_wire_roundtrip_does_not_create_review_authority() {
    let (document, texts) = support::fixture();
    let imported = AlignmentDocument::from_json(&document.normalized_json().unwrap()).unwrap();
    let empty = align::evidence::ReviewedSelection::from_histories(
        &imported,
        &support::context(&texts),
        &support::reviewers(&imported),
        &[],
    )
    .unwrap();
    let summary = align::graph::coverage(&imported, &empty, "edition-a", "edition-b").unwrap();
    assert!(summary.full.is_empty());
    assert_eq!(summary.unresolved, ["requirement-b"]);
}

#[cfg(feature = "process-bridge")]
#[test]
fn optional_bridge_wire_is_versioned_separately_from_documentary_contracts() {
    let request: align::bridge::ReferenceRequest =
        serde_json::from_str(r#"{"schema_version":1,"payload":{"invented":true}}"#).unwrap();
    assert_eq!(request.schema_version, 1);
    assert!(
        serde_json::from_str::<align::bridge::ReferenceRequest>(
            r#"{"schema_version":1,"payload":{},"command":"ignored"}"#
        )
        .is_err()
    );
}

#[test]
fn public_core_module_surface_and_stable_error_codes_remain_available() {
    // Compile-time surface check across all documented core modules.
    let _ = std::any::type_name::<align::contracts::AlignmentDocument>();
    let _ = std::any::type_name::<align::evidence::DecisionHistory>();
    let _ = std::any::type_name::<align::graph::Reachability>();
    let _ = std::any::type_name::<align::ingestion::ExtractedDocument>();
    let _ = std::any::type_name::<align::retrieval::RetrievalRequest>();
    let _ = std::any::type_name::<align::interchange::InterchangeBundle>();
    let _ = std::any::type_name::<align::evaluation::EvaluationDataset>();
    let _ = std::any::type_name::<align::models::StructuredModelOutput>();
    let _ = std::any::type_name::<align::composition::Observation>();
    let _ = std::any::type_name::<align::lineage::Snapshot>();
    let _ = std::any::type_name::<align::evaluation::SamplingFrame>();
    let _ = std::any::type_name::<align::evaluation::ReviewerAgreementReport>();
    let _ = std::any::type_name::<align::graph::NetworkTopology>();

    let err = align::contracts::AlignmentDocument::from_json("").unwrap_err();
    assert_eq!(err.code(), "invalid_json_contract");
    assert_eq!(err.to_string(), err.code());
}
