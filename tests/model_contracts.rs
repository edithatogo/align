mod support;
use align::contracts::*;
use align::evidence::{DecisionState, assertion_digest};
use align::models::*;
use serde::Deserialize;
use std::collections::BTreeMap;

struct Fixture {
    document: AlignmentDocument,
    texts: BTreeMap<String, String>,
    identity: ModelIdentity,
    expected: ProposalExpectation,
    output: StructuredModelOutput,
}

impl Fixture {
    fn new() -> Self {
        let (mut document, mut texts) = support::fixture();
        let text = "The assessor must assess context during training, except in emergencies.";
        for source in &mut document.sources {
            texts.insert(source.id.clone(), text.into());
            source.sha256 = source_digest(text.as_bytes());
            source.byte_len = text.len() as u64;
        }
        for span in &mut document.evidence {
            span.source_sha256 = source_digest(text.as_bytes());
            span.span_sha256 = source_digest(text.as_bytes());
            span.end = text.len() as u64;
        }
        let identity = ModelIdentity {
            model_id: "synthetic/fixture-model".into(),
            model_revision: "fixture-model.v1".into(),
            asset_sha256: source_digest(b"synthetic asset identity"),
            tokenizer_sha256: source_digest(b"synthetic tokenizer identity"),
            runtime_revision: "fixture-runtime.v1".into(),
            device: "cpu-fixture".into(),
            licence: "synthetic-test-only".into(),
            method_revision: "fixture-extractor.v1".into(),
            configuration_sha256: source_digest(b"synthetic-extractor-config"),
        };
        document.assertions[0].model_revision = Some(identity.model_revision.clone());
        document.assertions[0].method_revision = identity.method_revision.clone();
        document.assertions[0].configuration_sha256 = identity.configuration_sha256.clone();
        document.assertions[0].confidence = Some(0.9);
        let tuple = SemanticTuple {
            actor: Some("assessor".into()),
            action: "assess".into(),
            object: "context".into(),
            polarity: Polarity::Affirmed,
            conditions: vec!["during-training".into()],
            exceptions: vec!["emergency".into()],
        };
        let expected = ProposalExpectation {
            reference_id: "authored-semantic-fixture.v1".into(),
            document_sha256: document.digest().unwrap(),
            assertion_id: "map-a-b".into(),
            source: tuple.clone(),
            target: tuple.clone(),
            relation: Relation::Full,
            evidence_span_ids: vec!["evidence-a".into(), "evidence-b".into()],
        };
        let output = StructuredModelOutput {
            schema_version: 1,
            identity: identity.clone(),
            document_sha256: expected.document_sha256.clone(),
            assertion_id: expected.assertion_id.clone(),
            source: tuple.clone(),
            target: tuple,
            relation: Relation::Full,
            evidence_span_ids: expected.evidence_span_ids.clone(),
            confidence: 0.9,
        };
        Self {
            document,
            texts,
            identity,
            expected,
            output,
        }
    }

    fn check(&self) -> Result<ModelCheck, ContractError> {
        let mut context = support::context(&self.texts);
        context
            .calibrated_assertion_digests
            .insert(assertion_digest(&self.document, "map-a-b").unwrap());
        check_model_run(
            &self.identity,
            &self.expected,
            &self.document,
            &context,
            ObservedModelRun::Completed(Box::new(self.output.clone())),
        )
    }

    fn rebind(&mut self) {
        let digest = self.document.digest().unwrap();
        self.expected.document_sha256 = digest.clone();
        self.output.document_sha256 = digest;
    }
}

#[test]
fn validated_fixture_output_is_only_a_proposal_with_no_review_record() {
    let fixture = Fixture::new();
    let ModelCheck::Proposed(proposal) = fixture.check().unwrap() else {
        panic!("expected a proposed fixture");
    };
    assert_eq!(proposal.state(), DecisionState::Proposed);
    assert_eq!(proposal.history().records().len(), 1);
    assert!(proposal.history().latest().reviewer_id().is_none());
    assert!(proposal.history().latest().receipt_ids().is_empty());
    assert_eq!(proposal.reference_id, "authored-semantic-fixture.v1");
}

#[test]
fn every_model_runtime_asset_configuration_and_licence_component_is_bound() {
    for component in 0..9 {
        let mut fixture = Fixture::new();
        let other_digest = source_digest(b"different fixture identity");
        match component {
            0 => fixture.output.identity.model_id = "another/model".into(),
            1 => fixture.output.identity.model_revision = "fixture-model.v2".into(),
            2 => fixture.output.identity.asset_sha256 = other_digest,
            3 => fixture.output.identity.tokenizer_sha256 = other_digest,
            4 => fixture.output.identity.runtime_revision = "fixture-runtime.v2".into(),
            5 => fixture.output.identity.device = "different-device".into(),
            6 => fixture.output.identity.licence = "different-licence".into(),
            7 => fixture.output.identity.method_revision = "different-method.v1".into(),
            _ => fixture.output.identity.configuration_sha256 = other_digest,
        }
        assert_eq!(fixture.check().unwrap_err().code(), "model_tuple_mismatch");
    }
    let mut fixture = Fixture::new();
    fixture.identity.model_revision = "latest".into();
    assert_eq!(
        fixture.check().unwrap_err().code(),
        "mutable_model_revision"
    );
}

#[test]
fn rebinding_document_digests_cannot_hide_assertion_model_or_method_changes() {
    assert!(matches!(
        Fixture::new().check().unwrap(),
        ModelCheck::Proposed(_)
    ));
    for component in 0..5 {
        let mut fixture = Fixture::new();
        let assertion = &mut fixture.document.assertions[0];
        match component {
            0 => assertion.model_revision = Some("fixture-model.v2".into()),
            1 => assertion.method_revision = "fixture-extractor.v2".into(),
            2 => assertion.configuration_sha256 = source_digest(b"different fixture configuration"),
            3 => assertion.confidence = Some(0.8),
            _ => assertion.relation = Relation::Partial,
        }
        // Both outer bindings are current, so a stale-document check cannot
        // substitute for checking the assertion against the selected model run.
        fixture.rebind();
        assert_eq!(
            fixture.expected.document_sha256,
            fixture.document.digest().unwrap()
        );
        assert_eq!(
            fixture.output.document_sha256,
            fixture.expected.document_sha256
        );
        assert_eq!(
            fixture.check().unwrap_err().code(),
            "model_assertion_mismatch",
            "assertion component {component}"
        );
    }
}

#[derive(Deserialize)]
struct Negative {
    case: String,
    expected: String,
}

#[test]
fn independent_actor_negation_condition_exception_and_full_match_expectations_veto_outputs() {
    let cases: Vec<Negative> =
        serde_json::from_str(include_str!("fixtures/evaluation/model_negatives.json")).unwrap();
    assert_eq!(cases.len(), 10);
    for negative in cases {
        let mut fixture = Fixture::new();
        match negative.case.as_str() {
            "actor_swap" => fixture.output.source.actor = Some("supervisor".into()),
            "negation" => fixture.output.source.polarity = Polarity::Negated,
            "exception_omitted" => fixture.output.source.exceptions.clear(),
            "condition_changed" => fixture.output.source.conditions = vec!["always".into()],
            "action_changed" => fixture.output.source.action = "delegate".into(),
            "object_changed" => fixture.output.source.object = "diagnosis".into(),
            "unknown_actor" => {
                fixture.expected.source.actor = None;
                fixture.expected.target.actor = None;
                fixture.output.source.actor = None;
                fixture.output.target.actor = None;
            }
            "uncertain_polarity" => {
                fixture.expected.source.polarity = Polarity::Uncertain;
                fixture.expected.target.polarity = Polarity::Uncertain;
                fixture.output.source.polarity = Polarity::Uncertain;
                fixture.output.target.polarity = Polarity::Uncertain;
            }
            "different_target_role" => {
                fixture.expected.target.actor = Some("supervisor".into());
                fixture.output.target = fixture.expected.target.clone();
            }
            "opposed_target_polarity" => {
                fixture.expected.target.polarity = Polarity::Negated;
                fixture.output.target = fixture.expected.target.clone();
            }
            _ => panic!("unrecognized frozen negative"),
        }
        assert_eq!(
            fixture.check().unwrap_err().code(),
            negative.expected,
            "{}",
            negative.case
        );
    }
}

#[test]
fn schema_valid_hallucinations_stale_editions_and_omitted_spans_fail_evidence_checks() {
    let mut fixture = Fixture::new();
    fixture
        .texts
        .insert("source-a".into(), "Different actual source.".into());
    assert_eq!(
        fixture.check().unwrap_err().code(),
        "model_evidence_requires_review"
    );
    fixture = Fixture::new();
    fixture.document.editions[0].revision = "edition.v2".into();
    assert_eq!(fixture.check().unwrap_err().code(), "model_scope_mismatch");
    fixture = Fixture::new();
    fixture.output.evidence_span_ids.pop();
    assert_eq!(
        fixture.check().unwrap_err().code(),
        "model_evidence_mismatch"
    );
    fixture = Fixture::new();
    fixture
        .output
        .evidence_span_ids
        .push("hallucinated-span".into());
    assert_eq!(
        fixture.check().unwrap_err().code(),
        "model_evidence_mismatch"
    );
}

#[test]
fn model_calibration_and_conflict_flags_must_come_from_separate_context() {
    let fixture = Fixture::new();
    let mut context = support::context(&fixture.texts);
    let run = || ObservedModelRun::Completed(Box::new(fixture.output.clone()));
    assert_eq!(
        check_model_run(
            &fixture.identity,
            &fixture.expected,
            &fixture.document,
            &context,
            run()
        )
        .unwrap_err()
        .code(),
        "model_evidence_requires_review"
    );
    context
        .calibrated_assertion_digests
        .insert(assertion_digest(&fixture.document, "map-a-b").unwrap());
    context.conflicting_assertion_ids.insert("map-a-b".into());
    assert_eq!(
        check_model_run(
            &fixture.identity,
            &fixture.expected,
            &fixture.document,
            &context,
            run()
        )
        .unwrap_err()
        .code(),
        "model_evidence_requires_review"
    );
}

#[test]
fn partial_proposals_do_not_gain_full_match_or_review_authority() {
    let mut fixture = Fixture::new();
    fixture.document.assertions[0].relation = Relation::Partial;
    fixture.expected.relation = Relation::Partial;
    fixture.expected.target.actor = Some("supervisor".into());
    fixture.output.relation = Relation::Partial;
    fixture.output.target = fixture.expected.target.clone();
    fixture.rebind();
    let ModelCheck::Proposed(proposal) = fixture.check().unwrap() else {
        panic!("expected a partial proposal");
    };
    assert_eq!(proposal.state(), DecisionState::Proposed);
}

#[test]
fn unavailable_timeout_cancellation_failure_and_unsupported_are_distinct() {
    let fixture = Fixture::new();
    let context = support::context(&fixture.texts);
    let runs = [
        (ObservedModelRun::Unavailable, "unavailable"),
        (ObservedModelRun::TimedOut, "timed_out"),
        (ObservedModelRun::Cancelled, "cancelled"),
        (ObservedModelRun::Failed, "failed"),
        (ObservedModelRun::Unsupported, "unsupported"),
    ];
    for (run, expected) in runs {
        let result = check_model_run(
            &fixture.identity,
            &fixture.expected,
            &fixture.document,
            &context,
            run,
        )
        .unwrap();
        assert_eq!(serde_json::to_value(result).unwrap()["state"], expected);
    }
}

#[test]
fn imported_authority_duplicate_fields_nonfinite_scores_and_oversize_outputs_are_rejected() {
    let mut fixture = Fixture::new();
    let json = serde_json::to_string(&fixture.output).unwrap();
    let authority = json.replacen('{', "{\"approved\":true,", 1);
    assert!(StructuredModelOutput::from_json(&authority).is_err());
    let duplicate = json.replacen(
        "\"schema_version\":1",
        "\"schema_version\":1,\"schema_version\":1",
        1,
    );
    assert!(StructuredModelOutput::from_json(&duplicate).is_err());
    assert!(StructuredModelOutput::from_json(&" ".repeat(MAX_INPUT_BYTES + 1)).is_err());
    for confidence in [f64::NAN, f64::INFINITY, -0.1, 1.1] {
        fixture.output.confidence = confidence;
        assert_eq!(
            fixture.check().unwrap_err().code(),
            "invalid_model_confidence"
        );
    }
}
