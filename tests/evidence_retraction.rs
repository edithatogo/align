mod support;
use align::contracts::*;
use align::evidence::*;

#[test]
fn source_deletion_or_changed_bytes_withdraw_review_without_erasing_history() {
    let (document, mut texts) = support::fixture();
    let reviewed = support::history(&document, &texts, "map-a-b");
    texts.remove("source-a");
    let changed = reviewed
        .replay(&document, &support::context(&texts))
        .unwrap();
    assert_eq!(changed.latest().state(), DecisionState::Withdrawn);
    assert_eq!(changed.records()[..2], reviewed.records()[..]);
    assert_eq!(
        changed,
        changed
            .replay(&document, &support::context(&texts))
            .unwrap()
    );
    assert_eq!(reviewed.latest().state(), DecisionState::Reviewed);
    assert_eq!(
        ReviewedSelection::from_histories(
            &document,
            &support::context(&texts),
            &support::reviewers(&document),
            &[reviewed]
        )
        .unwrap_err()
        .code(),
        "stale_review"
    );
}

#[test]
fn method_configuration_model_and_direction_changes_invalidate_existing_review() {
    let (document, texts) = support::fixture();
    let reviewed = support::history(&document, &texts, "map-a-b");
    let mut variants = vec![];
    let mut method = document.clone();
    method.assertions[0].method_revision = "manual.v2".into();
    variants.push(method);
    let mut config = document.clone();
    config.assertions[0].configuration_sha256 = source_digest(b"config-v2");
    variants.push(config);
    let mut model = document.clone();
    model.assertions[0].model_revision = Some("model.v1".into());
    variants.push(model);
    let mut direction = document.clone();
    let item = &mut direction.assertions[0];
    std::mem::swap(&mut item.source_ids, &mut item.target_ids);
    variants.push(direction);
    for variant in variants {
        let replayed = reviewed
            .replay(&variant, &support::context(&texts))
            .unwrap();
        assert_eq!(replayed.latest().state(), DecisionState::Withdrawn);
        assert_eq!(reviewed.latest().state(), DecisionState::Reviewed);
    }
}

#[test]
fn reordered_alternatives_and_unrelated_records_preserve_review_identity() {
    let (mut document, texts) = support::fixture();
    // A second complete witness uses distinct spans over the same actual premises.
    let mut other_a = document.evidence[0].clone();
    other_a.id = "other-a".into();
    let mut other_b = document.evidence[1].clone();
    other_b.id = "other-b".into();
    document.evidence.extend([other_a, other_b]);
    document.assertions[0]
        .evidence_sets
        .push(vec!["other-a".into(), "other-b".into()]);
    let reviewed = support::history(&document, &texts, "map-a-b");
    document.assertions[0].evidence_sets.reverse();
    for alternative in &mut document.assertions[0].evidence_sets {
        alternative.reverse();
    }
    document.frameworks.push(Framework {
        id: "unrelated".into(),
        label: "Unrelated synthetic framework".into(),
    });
    assert_eq!(
        reviewed,
        reviewed
            .replay(&document, &support::context(&texts))
            .unwrap()
    );
}

#[test]
fn deleted_or_invalid_assertion_withdraws_and_empty_selection_is_explicit() {
    let (mut document, texts) = support::fixture();
    let reviewed = support::history(&document, &texts, "map-a-b");
    document.assertions.clear();
    let withdrawn = reviewed
        .replay(&document, &support::context(&texts))
        .unwrap();
    assert_eq!(withdrawn.latest().state(), DecisionState::Withdrawn);
    assert_eq!(withdrawn.latest().reasons(), ["unknown_assertion"]);
    let selected = ReviewedSelection::from_histories(
        &document,
        &support::context(&texts),
        &support::reviewers(&document),
        &[withdrawn],
    )
    .unwrap();
    assert!(selected.checked_ids_for(&document).unwrap().is_empty());
}

#[test]
fn re_review_requires_explicit_receipt_and_preserves_prior_decision() {
    let (mut document, texts) = support::fixture();
    let reviewed = support::history(&document, &texts, "map-a-b");
    document.assertions[0].relation = Relation::Partial;
    let context = support::context(&texts);
    let reviewers = support::reviewers(&document);
    assert_eq!(
        reviewed
            .review(
                &document,
                &context,
                &reviewers,
                "reviewer",
                vec!["new-receipt".into()]
            )
            .unwrap_err()
            .code(),
        "stale_review_requires_replay"
    );
    let invalidated = reviewed.replay(&document, &context).unwrap();
    let current = invalidated
        .review(
            &document,
            &context,
            &reviewers,
            "reviewer",
            vec!["new-receipt".into()],
        )
        .unwrap();
    assert_eq!(current.records().len(), 4);
    assert_eq!(current.records()[1].state(), DecisionState::Reviewed);
    assert_eq!(current.records()[2].state(), DecisionState::Withdrawn);
    assert_eq!(current.latest().state(), DecisionState::Reviewed);
}

#[test]
fn authorized_withdrawal_and_validated_supersession_are_distinct() {
    let (mut document, texts) = support::fixture();
    let mut successor = document.assertions[0].clone();
    successor.id = "new-map".into();
    successor.relation = Relation::Partial;
    document.assertions.push(successor);
    let old = support::history(&document, &texts, "map-a-b");
    let proposed = DecisionHistory::propose(&document, "new-map").unwrap();
    let context = support::context(&texts);
    let reviewers = support::reviewers(&document);
    assert_eq!(
        old.supersede(
            &document, &context, &reviewers, "reviewer", &proposed, "receipt"
        )
        .unwrap_err()
        .code(),
        "successor_not_reviewed"
    );
    let replacement = support::history(&document, &texts, "new-map");
    assert_eq!(
        old.supersede(&document, &context, &reviewers, "reviewer", &old, "receipt")
            .unwrap_err()
            .code(),
        "invalid_successor"
    );
    let unreviewed = DecisionHistory::propose(&document, "map-a-b").unwrap();
    assert_eq!(
        unreviewed
            .supersede(
                &document,
                &context,
                &reviewers,
                "reviewer",
                &replacement,
                "receipt"
            )
            .unwrap_err()
            .code(),
        "supersede_requires_reviewed"
    );
    let superseded = old
        .supersede(
            &document,
            &context,
            &reviewers,
            "reviewer",
            &replacement,
            "receipt",
        )
        .unwrap();
    assert_eq!(superseded.latest().state(), DecisionState::Superseded);
    assert_eq!(superseded.latest().successor_id(), Some("new-map"));
    assert_eq!(superseded, superseded.replay(&document, &context).unwrap());
    let withdrawn = replacement
        .withdraw(&document, &reviewers, "reviewer", "withdrawal-receipt")
        .unwrap();
    assert_eq!(withdrawn.latest().state(), DecisionState::Withdrawn);
    assert_eq!(withdrawn, withdrawn.replay(&document, &context).unwrap());
}

#[test]
fn reviewed_successors_cannot_transfer_authority_to_different_premises() {
    for source_side in [true, false] {
        let (mut document, texts) = support::fixture();
        let index = if source_side { 0 } else { 1 };
        let mut requirement = document.requirements[index].clone();
        requirement.id = "replacement-requirement".into();
        let mut span = document.evidence[index].clone();
        span.id = "replacement-evidence".into();
        span.requirement_id = requirement.id.clone();
        let mut successor = document.assertions[0].clone();
        successor.id = "new-map".into();
        if source_side {
            successor.source_ids = vec![requirement.id.clone()];
        } else {
            successor.target_ids = vec![requirement.id.clone()];
        }
        successor.evidence_sets[0][index] = span.id.clone();
        document.requirements.push(requirement);
        document.evidence.push(span);
        document.assertions.push(successor);
        let old = support::history(&document, &texts, "map-a-b");
        let replacement = support::history(&document, &texts, "new-map");
        let context = support::context(&texts);
        let reviewers = support::reviewers(&document);
        // Both histories are current and authorized for their own premises.
        ReviewedSelection::from_histories(
            &document,
            &context,
            &reviewers,
            &[old.clone(), replacement.clone()],
        )
        .unwrap();
        assert_eq!(
            old.supersede(
                &document,
                &context,
                &reviewers,
                "reviewer",
                &replacement,
                "receipt"
            )
            .unwrap_err()
            .code(),
            "successor_scope_mismatch",
            "changed source side: {source_side}"
        );
    }
}
