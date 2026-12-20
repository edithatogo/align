mod support;
use align::contracts::AlignmentDocument;
use align::graph::coverage;

#[test]
fn public_api_consumer_preserves_frozen_input_across_candidate_and_rollback() {
    // Public API replay only. Actual downstream private caller cutover is separate.
    let (original, texts) = support::fixture();
    let frozen = original.normalized_json().unwrap();
    let retained = AlignmentDocument::from_json(&frozen).unwrap();
    let old = coverage(
        &retained,
        &support::reviewed(&retained, &texts),
        "edition-a",
        "edition-b",
    )
    .unwrap();
    let candidate = AlignmentDocument::from_json(&frozen).unwrap();
    let new = coverage(
        &candidate,
        &support::reviewed(&candidate, &texts),
        "edition-a",
        "edition-b",
    )
    .unwrap();
    assert_eq!(old, new);
    assert_eq!(new.full, ["requirement-b"]);
    assert_eq!(new.eligible, 1);
    let mut changed = candidate.clone();
    changed.assertions[0].uncertain = true;
    assert_ne!(changed.digest().unwrap(), retained.digest().unwrap());
    let restored = AlignmentDocument::from_json(&frozen).unwrap();
    assert_eq!(
        coverage(
            &restored,
            &support::reviewed(&restored, &texts),
            "edition-a",
            "edition-b"
        )
        .unwrap(),
        old
    );
    assert_eq!(original.normalized_json().unwrap(), frozen);
}
