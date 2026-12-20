use evidence_gate::{GateInput, gate_disposition};
use serde::Deserialize;

#[derive(Deserialize)]
struct Case {
    bits: u8,
    expected: String,
}
#[derive(Deserialize)]
struct Table {
    cases: Vec<Case>,
}

#[test]
fn pinned_original_python_disposition_oracle_matches_every_native_case() {
    let table: Table =
        serde_json::from_str(include_str!("fixtures/reference/dm02_truth_table.json")).unwrap();
    assert_eq!(table.cases.len(), 256);
    let mut seen = [false; 256];
    for case in table.cases {
        assert!(!seen[case.bits as usize]);
        seen[case.bits as usize] = true;
        let b = case.bits;
        let input = GateInput {
            hard_review: b & 1 != 0,
            source_conflict: b & 2 != 0,
            privacy_veto: b & 4 != 0,
            authority_veto: b & 8 != 0,
            all_required_valid: b & 16 != 0,
            calibrated: b & 32 != 0,
            uncertain: b & 64 != 0,
            eligible_continue: b & 128 != 0,
        };
        assert_eq!(
            gate_disposition(input).as_str(),
            case.expected,
            "original oracle input {b}"
        );
    }
}
