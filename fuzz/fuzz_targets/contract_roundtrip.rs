#![no_main]

use align::contracts::AlignmentDocument;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // This is an explicit tool-sensitivity control in the separate fuzz package.
    // It never enters the library, normal fuzz run, or runtime dependencies.
    #[cfg(feature = "failure-control")]
    if data == b"align-fuzz-control" {
        panic!("ALIGN_EXPECTED_FUZZ_CONTROL");
    }
    if data.len() > 4096 {
        return;
    }
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    if let Ok(document) = AlignmentDocument::from_json(text) {
        let normalized = document.normalized_json().unwrap();
        let decoded = AlignmentDocument::from_json(&normalized).unwrap();
        assert_eq!(decoded.normalized_json().unwrap(), normalized);
        assert_eq!(decoded.digest().unwrap(), document.digest().unwrap());
    }
});
