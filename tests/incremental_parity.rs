mod support;
use align::evidence::DecisionState;
use align::lineage::*;

#[test]
fn warm_cache_reuses_transition_but_rechecks_current_authority() {
    let (document, texts) = support::fixture();
    let context = support::context(&texts);
    let mut reviewers = support::reviewers(&document);
    let histories = [support::history(&document, &texts, "map-a-b")];
    let cold = recompute(&document, &context, &reviewers, &histories, None).unwrap();
    let warm = recompute(
        &document,
        &context,
        &reviewers,
        &histories,
        Some(&cold.cache),
    )
    .unwrap();
    assert_eq!(warm.reused, 1);
    assert_eq!(warm.replayed, 0);
    assert_eq!(warm.histories, cold.histories);
    assert_eq!(warm.reviewed.checked_ids_for(&document).unwrap().len(), 1);
    reviewers.revoke("reviewer");
    assert!(
        recompute(
            &document,
            &context,
            &reviewers,
            &histories,
            Some(&cold.cache)
        )
        .is_err()
    );
}

#[test]
fn edits_and_retractions_match_full_replay_and_preserve_previous_history() {
    let (original, texts) = support::fixture();
    let context = support::context(&texts);
    let reviewers = support::reviewers(&original);
    let histories = [support::history(&original, &texts, "map-a-b")];
    let initial = recompute(&original, &context, &reviewers, &histories, None).unwrap();
    for edit in 0..6 {
        let mut document = original.clone();
        match edit {
            0 => {
                document.assertions[0].configuration_sha256 =
                    align::contracts::source_digest(b"new-config")
            }
            1 => document.assertions[0].model_revision = Some("model.v2".into()),
            2 => document.sources[0].rights = align::contracts::SourceRights::Unknown,
            3 => document.assertions.clear(),
            4 => document.assertions[0].evidence_sets.clear(),
            _ => document.requirements[0].availability = align::contracts::Availability::Missing,
        }
        let full = recompute(&document, &context, &reviewers, &histories, None).unwrap();
        let cached = recompute(
            &document,
            &context,
            &reviewers,
            &histories,
            Some(&initial.cache),
        )
        .unwrap();
        assert_eq!(cached.histories, full.histories);
        assert_eq!(cached.replayed, 1);
        assert!(
            cached
                .reviewed
                .checked_ids_for(&document)
                .unwrap()
                .is_empty()
        );
        assert_eq!(histories[0].latest().state(), DecisionState::Reviewed);
    }
}

#[test]
fn changed_source_observations_invalidate_cache_without_document_edit() {
    let (document, mut texts) = support::fixture();
    let reviewers = support::reviewers(&document);
    let histories = [support::history(&document, &texts, "map-a-b")];
    let initial = recompute(
        &document,
        &support::context(&texts),
        &reviewers,
        &histories,
        None,
    )
    .unwrap();
    texts.insert("source-a".into(), "Retracted source".into());
    let context = support::context(&texts);
    let full = recompute(&document, &context, &reviewers, &histories, None).unwrap();
    let cached = recompute(
        &document,
        &context,
        &reviewers,
        &histories,
        Some(&initial.cache),
    )
    .unwrap();
    assert_eq!(cached.histories, full.histories);
    assert_eq!(cached.replayed, 1);
    assert_eq!(
        cached.histories[0].latest().state(),
        DecisionState::Withdrawn
    );
}

#[test]
fn interrupted_invalid_update_leaves_cache_rebuildable() {
    let (document, texts) = support::fixture();
    let context = support::context(&texts);
    let reviewers = support::reviewers(&document);
    let history = support::history(&document, &texts, "map-a-b");
    let histories = [history.clone()];
    let initial = recompute(&document, &context, &reviewers, &histories, None).unwrap();
    assert!(
        recompute(
            &document,
            &context,
            &reviewers,
            &[history.clone(), history],
            Some(&initial.cache)
        )
        .is_err()
    );
    let recovered = recompute(
        &document,
        &context,
        &reviewers,
        &histories,
        Some(&initial.cache),
    )
    .unwrap();
    let rebuilt = recompute(&document, &context, &reviewers, &histories, None).unwrap();
    assert_eq!(recovered.histories, rebuilt.histories);
    assert_eq!(recovered.reused, 1);
}
