mod support;

use align::contracts::*;
use align::graph::{Direction, TraversalLimits, traverse};

#[test]
fn unicode_labels_and_json_line_endings_preserve_the_versioned_document() {
    let (mut document, _) = support::fixture();
    document.requirements[0].label = "Invented résumé λ 文書 🧪".into();
    let compact = document.normalized_json().unwrap();
    let pretty = serde_json::to_string_pretty(&document).unwrap();
    for input in [pretty.clone(), pretty.replace('\n', "\r\n")] {
        assert_eq!(
            AlignmentDocument::from_json(&input)
                .unwrap()
                .normalized_json()
                .unwrap(),
            compact
        );
    }
    assert!(compact.contains("résumé λ 文書 🧪"));
}

#[test]
fn byte_bounds_are_utf8_bytes_and_source_line_endings_are_not_silently_rewritten() {
    let (mut document, _) = support::fixture();
    document.requirements[0].label = "λ".repeat(2048);
    assert!(document.validate().is_ok());
    document.requirements[0].label.push('λ');
    assert_eq!(
        document.validate().unwrap_err().code(),
        "invalid_text_bound"
    );
    assert_ne!(
        source_digest(b"Invented\ntext"),
        source_digest(b"Invented\r\ntext")
    );
}

#[test]
fn structural_order_is_stable_without_locale_or_path_settings() {
    let (mut document, _) = support::fixture();
    let baseline = traverse(
        &document,
        &["requirement-a"],
        &[Relation::Full],
        Direction::Forward,
        TraversalLimits::default(),
    )
    .unwrap();
    document.requirements.reverse();
    document.editions.reverse();
    assert_eq!(
        traverse(
            &document,
            &["requirement-a"],
            &[Relation::Full],
            Direction::Forward,
            TraversalLimits::default()
        )
        .unwrap(),
        baseline
    );
    eprintln!(
        "ALIGN_EXECUTED_TARGET os={} arch={}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
}

#[cfg(all(feature = "process-bridge", not(unix)))]
#[test]
fn optional_process_bridge_reports_unsupported_on_non_unix_targets() {
    use align::bridge::*;
    use std::sync::atomic::AtomicBool;
    let command = ReferenceCommand {
        executable: "missing".into(),
        arguments: vec![],
    };
    let request = ReferenceRequest {
        schema_version: 1,
        payload: serde_json::json!({"invented":true}),
    };
    assert_eq!(
        invoke(
            &command,
            &request,
            "synthetic.v1",
            BridgeLimits::default(),
            &AtomicBool::new(false)
        )
        .unwrap_err(),
        BridgeError::Unsupported
    );
}
