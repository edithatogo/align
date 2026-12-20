mod support;

use align::contracts::*;
use align::evidence::{DecisionState, ReviewedSelection};
use align::graph::coverage;

#[test]
fn every_truncated_wire_prefix_fails_and_frozen_input_remains_replayable() {
    let (document, _) = support::fixture();
    let frozen = document.normalized_json().unwrap();
    for (offset, _) in frozen.char_indices() {
        assert!(
            AlignmentDocument::from_json(&frozen[..offset]).is_err(),
            "offset={offset}"
        );
    }
    assert_eq!(
        AlignmentDocument::from_json(&frozen)
            .unwrap()
            .normalized_json()
            .unwrap(),
        frozen
    );
}

#[test]
fn invalidated_source_withdraws_once_and_does_not_rewrite_accepted_history() {
    let (document, texts) = support::fixture();
    let history = support::history(&document, &texts, "map-a-b");
    let frozen_history = serde_json::to_string(&history).unwrap();
    let mut changed_texts = texts.clone();
    changed_texts.insert("source-a".into(), "Invented replacement source.".into());
    let failed_context = support::context(&changed_texts);
    assert!(
        ReviewedSelection::from_histories(
            &document,
            &failed_context,
            &support::reviewers(&document),
            std::slice::from_ref(&history)
        )
        .is_err()
    );
    let withdrawn = history.replay(&document, &failed_context).unwrap();
    assert_eq!(withdrawn.latest().state(), DecisionState::Withdrawn);
    assert_eq!(
        withdrawn.replay(&document, &failed_context).unwrap(),
        withdrawn
    );
    assert_eq!(serde_json::to_string(&history).unwrap(), frozen_history);
    let restored = ReviewedSelection::from_histories(
        &document,
        &support::context(&texts),
        &support::reviewers(&document),
        &[history],
    )
    .unwrap();
    assert_eq!(
        coverage(&document, &restored, "edition-a", "edition-b")
            .unwrap()
            .full,
        ["requirement-b"]
    );
}

#[test]
fn stale_selection_fails_then_exact_snapshot_restore_recovers() {
    let (document, texts) = support::fixture();
    let frozen = document.normalized_json().unwrap();
    let selection = support::reviewed(&document, &texts);
    let before = coverage(&document, &selection, "edition-a", "edition-b").unwrap();
    let mut changed = document.clone();
    changed.assertions[0].method_revision = "new.v2".into();
    assert_eq!(
        coverage(&changed, &selection, "edition-a", "edition-b")
            .unwrap_err()
            .code(),
        "stale_reviewed_selection"
    );
    let restored = AlignmentDocument::from_json(&frozen).unwrap();
    assert_eq!(
        coverage(&restored, &selection, "edition-a", "edition-b").unwrap(),
        before
    );
    assert_eq!(document.normalized_json().unwrap(), frozen);
}

#[cfg(all(feature = "process-bridge", unix))]
#[test]
fn pre_cancelled_bridge_preserves_input_without_starting_a_runtime() {
    use align::bridge::*;
    use std::sync::atomic::AtomicBool;
    let command = ReferenceCommand {
        executable: "/no-such-align-reference".into(),
        arguments: vec![],
    };
    let request = ReferenceRequest {
        schema_version: 1,
        payload: serde_json::json!({"invented":true}),
    };
    let frozen = serde_json::to_string(&request).unwrap();
    assert_eq!(
        invoke(
            &command,
            &request,
            "synthetic.v1",
            BridgeLimits::default(),
            &AtomicBool::new(true)
        )
        .unwrap_err(),
        BridgeError::Cancelled
    );
    assert_eq!(serde_json::to_string(&request).unwrap(), frozen);
    assert_eq!(
        invoke(
            &command,
            &request,
            "synthetic.v1",
            BridgeLimits::default(),
            &AtomicBool::new(false)
        )
        .unwrap_err(),
        BridgeError::MissingRuntime
    );
}
