mod support;

#[test]
fn invalid_input_diagnostics_do_not_echo_submitted_text() {
    let canary = "PRIVATE-SYNTHETIC-CANARY-DO-NOT-ECHO";
    let error = align::contracts::AlignmentDocument::from_json(canary).unwrap_err();
    for rendered in [
        error.to_string(),
        format!("{error:?}"),
        error.code().to_owned(),
    ] {
        assert!(!rendered.contains(canary));
        assert!(rendered.len() < 256);
    }
}

#[test]
fn source_failure_explanations_retain_codes_without_raw_material() {
    let (document, mut texts) = support::fixture();
    let canary = "PRIVATE-SYNTHETIC-CANARY-DO-NOT-ECHO";
    texts.insert("source-a".into(), canary.into());
    let result = align::evidence::assess(&document, "map-a-b", &support::context(&texts)).unwrap();
    let output = serde_json::to_string(&result).unwrap();
    assert!(!output.contains(canary));
    assert_ne!(result.disposition, "candidate_for_review");
    assert!(!result.reasons.is_empty());
}

#[test]
fn lineage_notifications_contain_identities_not_source_text() {
    let (original, _) = support::fixture();
    let mut current = original.clone();
    current.assertions[0].method_revision = "method.v2".into();
    let result = align::lineage::difference(&original, &current).unwrap();
    let output = serde_json::to_string(&result).unwrap();
    assert!(output.contains("map-a-b"));
    assert!(!output.contains("Assess context."));
    assert!(!output.contains("Synthetic requirement"));
}
