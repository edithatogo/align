mod support;

use std::io::Write;
use std::sync::{Arc, Mutex};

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

#[test]
fn tracing_events_record_safe_metadata_without_canary_text() {
    let captured = Arc::new(Mutex::new(Vec::<u8>::new()));
    let writer_handle = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_max_level(tracing::Level::DEBUG)
        .with_writer(move || BufWriter(writer_handle.clone()))
        .finish();

    tracing::subscriber::set_global_default(subscriber).unwrap();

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
