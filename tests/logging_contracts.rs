mod support;

use std::io::Write;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone)]
struct BufWriter(Arc<Mutex<Vec<u8>>>);

impl Write for BufWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn captured_logs() -> &'static Arc<Mutex<Vec<u8>>> {
    static CAPTURED: OnceLock<Arc<Mutex<Vec<u8>>>> = OnceLock::new();
    CAPTURED.get_or_init(|| {
        let captured = Arc::new(Mutex::new(Vec::<u8>::new()));
        let writer_handle = captured.clone();
        let subscriber = tracing_subscriber::fmt()
            .json()
            .with_max_level(tracing::Level::DEBUG)
            .with_writer(move || BufWriter(writer_handle.clone()))
            .finish();
        tracing::subscriber::set_global_default(subscriber)
            .expect("install test tracing subscriber");
        captured
    })
}

#[test]
fn invalid_input_diagnostics_do_not_echo_submitted_text() {
    let _ = captured_logs();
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
    let _ = captured_logs();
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
    let _ = captured_logs();
    let (original, _) = support::fixture();
    let mut current = original.clone();
    current.assertions[0].method_revision = "method.v2".into();
    let result = align::lineage::difference(&original, &current).unwrap();
    let output = serde_json::to_string(&result).unwrap();
    assert!(output.contains("map-a-b"));
    assert!(!output.contains("Assess context."));
    assert!(!output.contains("Synthetic requirement"));
}

#[test]
fn tracing_events_record_safe_metadata_without_canary_text() {
    let captured = captured_logs();
    let canary = "PRIVATE-SYNTHETIC-CANARY-DO-NOT-ECHO";
    let _ = align::contracts::AlignmentDocument::from_json(canary);
    let (document, mut texts) = support::fixture();
    texts.insert("source-a".into(), canary.into());
    let _ = align::evidence::assess(&document, canary, &support::context(&texts));
    let _ = align::evidence::assess(&document, "map-a-b", &support::context(&texts)).unwrap();
    let mut current = document.clone();
    current.assertions[0].method_revision = "method.v2".into();
    let _ = align::lineage::difference(&document, &current).unwrap();
    let diag = align::graph::structural_diagnostics(
        &document,
        &[
            align::contracts::Relation::Full,
            align::contracts::Relation::Partial,
        ],
    )
    .unwrap();
    assert!(diag.node_count >= 1);

    let emitted = String::from_utf8(captured.lock().unwrap().clone()).unwrap();
    assert!(emitted.contains("align.contracts.from_json"));
    assert!(emitted.contains("align.evidence.assess"));
    assert!(emitted.contains("align.graph.structural_diagnostics"));
    assert!(!emitted.contains(canary));
}
