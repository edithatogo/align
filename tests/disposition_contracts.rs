mod support;
use align::evidence::*;
use evidence_gate::{GateInput, explain_disposition};
use std::collections::BTreeSet;

fn input(bits: u8) -> GateInput {
    GateInput {
        hard_review: bits & 1 != 0,
        source_conflict: bits & 2 != 0,
        privacy_veto: bits & 4 != 0,
        authority_veto: bits & 8 != 0,
        all_required_valid: bits & 16 != 0,
        calibrated: bits & 32 != 0,
        uncertain: bits & 64 != 0,
        eligible_continue: bits & 128 != 0,
    }
}

#[test]
fn all_256_provider_combinations_and_ordered_reasons_are_preserved() {
    let mut counts = [0usize; 4];
    for bits in 0..=u8::MAX {
        let expected = explain_disposition(input(bits));
        let actual = explain_checked_flags(input(bits));
        assert_eq!(
            actual.disposition,
            expected.disposition.as_str(),
            "combination {bits}"
        );
        assert_eq!(
            actual.reasons,
            expected
                .reasons
                .iter()
                .map(|reason| reason.as_str().to_owned())
                .collect::<Vec<_>>()
        );
        let index = match actual.disposition.as_str() {
            "abstain" => 0,
            "escalate" => 1,
            "candidate_for_review" => 2,
            "continue_bounded_step" => 3,
            _ => panic!("unknown provider outcome"),
        };
        counts[index] += 1;
    }
    assert_eq!(counts, [206, 48, 1, 1]);
}

#[test]
fn all_dispositions_match_the_retained_independent_rcagent_oracle() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/reference/dm02_truth_table.json")).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 256);
    let mut observed = BTreeSet::new();
    for case in cases {
        let bits = u8::try_from(case["bits"].as_u64().unwrap()).unwrap();
        assert!(observed.insert(bits));
        assert_eq!(
            explain_checked_flags(input(bits)).disposition,
            case["expected"].as_str().unwrap(),
            "legacy oracle input {bits}"
        );
    }
}

#[test]
fn independent_precedence_examples_keep_decisive_tier_and_order() {
    let cases = [
        (255, "abstain", vec!["privacy_veto", "authority_veto"]),
        (3, "escalate", vec!["hard_review", "source_conflict"]),
        (
            64,
            "abstain",
            vec!["required_evidence_invalid", "uncalibrated", "uncertain"],
        ),
        (48, "candidate_for_review", vec!["review_candidate"]),
        (176, "continue_bounded_step", vec!["eligible_continue"]),
    ];
    for (bits, disposition, reasons) in cases {
        let actual = explain_checked_flags(input(bits));
        assert_eq!(actual.disposition, disposition);
        assert_eq!(actual.reasons, reasons);
    }
}

#[test]
fn untrusted_wrong_scope_and_unreceipted_reviews_are_rejected() {
    let (document, texts) = support::fixture();
    let history = DecisionHistory::propose(&document, "map-a-b").unwrap();
    let context = support::context(&texts);
    let mut reviewers = TrustedReviewers::new();
    let review = |registry: &TrustedReviewers, receipts| {
        history.review(&document, &context, registry, "reviewer", receipts)
    };
    assert_eq!(
        review(&reviewers, vec!["receipt".into()])
            .unwrap_err()
            .code(),
        "untrusted_reviewer"
    );
    reviewers
        .register("reviewer", BTreeSet::from(["edition-a".into()]))
        .unwrap();
    assert_eq!(
        review(&reviewers, vec!["receipt".into()])
            .unwrap_err()
            .code(),
        "reviewer_scope_mismatch"
    );
    assert_eq!(
        review(&support::reviewers(&document), vec![])
            .unwrap_err()
            .code(),
        "review_receipt_required"
    );
    assert_eq!(history.latest().state(), DecisionState::Proposed);
}

#[test]
fn valid_review_is_immutable_scoped_idempotent_and_can_be_revoked() {
    let (document, texts) = support::fixture();
    let original = DecisionHistory::propose(&document, "map-a-b").unwrap();
    let context = support::context(&texts);
    let mut reviewers = support::reviewers(&document);
    let reviewed = original
        .review(
            &document,
            &context,
            &reviewers,
            "reviewer",
            vec!["receipt".into()],
        )
        .unwrap();
    assert_eq!(original.latest().state(), DecisionState::Proposed);
    assert_eq!(reviewed.latest().state(), DecisionState::Reviewed);
    assert_eq!(reviewed.records()[0], original.records()[0]);
    assert_eq!(
        reviewed,
        reviewed
            .review(
                &document,
                &context,
                &reviewers,
                "reviewer",
                vec!["receipt".into()]
            )
            .unwrap()
    );
    let selection = ReviewedSelection::from_histories(
        &document,
        &context,
        &reviewers,
        std::slice::from_ref(&reviewed),
    )
    .unwrap();
    assert_eq!(
        selection.checked_ids_for(&document).unwrap(),
        &BTreeSet::from(["map-a-b".into()])
    );
    reviewers.revoke("reviewer");
    assert_eq!(
        ReviewedSelection::from_histories(&document, &context, &reviewers, &[reviewed])
            .unwrap_err()
            .code(),
        "untrusted_reviewer"
    );
}

#[test]
fn conflicts_and_stale_selections_never_count_as_reviewed() {
    let (mut document, texts) = support::fixture();
    let selection = support::reviewed(&document, &texts);
    document.assertions[0].relation = align::contracts::Relation::Partial;
    assert_eq!(
        selection.checked_ids_for(&document).unwrap_err().code(),
        "stale_reviewed_selection"
    );
    let history = DecisionHistory::propose(&document, "map-a-b").unwrap();
    let mut context = support::context(&texts);
    context.conflicting_assertion_ids.insert("map-a-b".into());
    assert_eq!(
        history
            .review(
                &document,
                &context,
                &support::reviewers(&document),
                "reviewer",
                vec!["receipt".into()]
            )
            .unwrap_err()
            .code(),
        "review_not_eligible"
    );
}

#[test]
fn explicit_opposed_documentary_claims_escalate_without_inference() {
    let (mut document, texts) = support::fixture();
    let mut negative = document.assertions[0].clone();
    negative.id = "negative-map".into();
    negative.relation = align::contracts::Relation::Contradicts;
    document.assertions.push(negative);
    assert_eq!(
        assess(&document, "map-a-b", &support::context(&texts))
            .unwrap()
            .reasons,
        ["source_conflict"]
    );
    assert_eq!(
        assess(&document, "negative-map", &support::context(&texts))
            .unwrap()
            .reasons,
        ["source_conflict"]
    );
}
