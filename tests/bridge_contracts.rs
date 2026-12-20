#![cfg(all(feature = "process-bridge", unix))]
use align::bridge::*;
use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

fn command(script: &str) -> ReferenceCommand {
    let interpreter =
        std::env::var_os("ALIGN_REFERENCE_PYTHON").unwrap_or_else(|| "/usr/bin/python3".into());
    ReferenceCommand {
        executable: PathBuf::from(interpreter),
        arguments: vec!["-I".into(), "-B".into(), "-c".into(), script.into()],
    }
}
fn request() -> ReferenceRequest {
    ReferenceRequest {
        schema_version: 1,
        payload: json!({"items":["synthetic"]}),
    }
}
const ECHO: &str = "import sys,json\nr=json.load(sys.stdin)\nprint(json.dumps({'schema_version':1,'method_revision':'reference.v1','payload':r['payload']}))";

#[test]
fn selected_reference_round_trips_and_identifies_the_method() {
    let result = invoke(
        &command(ECHO),
        &request(),
        "reference.v1",
        BridgeLimits::default(),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(result.payload, request().payload);
    assert_eq!(
        invoke(
            &command(ECHO),
            &request(),
            "other.v1",
            BridgeLimits::default(),
            &AtomicBool::new(false)
        )
        .unwrap_err(),
        BridgeError::MethodMismatch
    );
}

#[test]
fn missing_runtime_bad_protocol_and_nonzero_exit_fail_without_fallback() {
    let missing = ReferenceCommand {
        executable: PathBuf::from("/definitely-absent-align-runtime"),
        arguments: vec![],
    };
    assert_eq!(
        invoke(
            &missing,
            &request(),
            "reference.v1",
            BridgeLimits::default(),
            &AtomicBool::new(false)
        )
        .unwrap_err(),
        BridgeError::MissingRuntime
    );
    for script in [
        "import sys\nsys.stdin.read()\nprint('{')",
        "import sys\nsys.stdin.read()\nsys.exit(7)",
        "import sys\nsys.stdin.read()\nprint('{}')",
    ] {
        assert!(
            invoke(
                &command(script),
                &request(),
                "reference.v1",
                BridgeLimits::default(),
                &AtomicBool::new(false)
            )
            .is_err()
        );
    }
}

#[test]
fn budgets_bound_input_output_and_diagnostics_without_leaking_text() {
    let cancelled = AtomicBool::new(false);
    assert_eq!(
        invoke(
            &command(ECHO),
            &request(),
            "reference.v1",
            BridgeLimits {
                input_bytes: 2,
                ..Default::default()
            },
            &cancelled
        )
        .unwrap_err(),
        BridgeError::InputLimit
    );
    let out = "import sys\nsys.stdin.read()\nsys.stdout.write('x'*4096)";
    assert_eq!(
        invoke(
            &command(out),
            &request(),
            "reference.v1",
            BridgeLimits {
                output_bytes: 16,
                ..Default::default()
            },
            &cancelled
        )
        .unwrap_err(),
        BridgeError::OutputLimit
    );
    let err = "import sys\nsys.stdin.read()\nsys.stderr.write('PRIVATE-SYNTHETIC-MARKER'*4096)";
    let result = invoke(
        &command(err),
        &request(),
        "reference.v1",
        BridgeLimits {
            stderr_bytes: 16,
            ..Default::default()
        },
        &cancelled,
    )
    .unwrap_err();
    assert_eq!(result, BridgeError::DiagnosticLimit);
    assert!(!result.to_string().contains("PRIVATE-SYNTHETIC-MARKER"));
}

#[test]
fn hanging_or_unread_input_is_terminated_with_a_typed_timeout() {
    let before = Instant::now();
    let result = invoke(
        &command("import time\ntime.sleep(30)"),
        &request(),
        "reference.v1",
        BridgeLimits {
            timeout: Duration::from_millis(50),
            ..Default::default()
        },
        &AtomicBool::new(false),
    );
    assert_eq!(result.unwrap_err(), BridgeError::Timeout);
    assert!(before.elapsed() < Duration::from_secs(3));
}

#[test]
fn cancellation_and_invalid_configuration_prevent_execution() {
    assert_eq!(
        invoke(
            &command(ECHO),
            &request(),
            "reference.v1",
            BridgeLimits::default(),
            &AtomicBool::new(true)
        )
        .unwrap_err(),
        BridgeError::Cancelled
    );
    let mut relative = command(ECHO);
    relative.executable = PathBuf::from("python3");
    assert_eq!(
        invoke(
            &relative,
            &request(),
            "reference.v1",
            BridgeLimits::default(),
            &AtomicBool::new(false)
        )
        .unwrap_err(),
        BridgeError::InvalidConfiguration
    );
    let mut bad = request();
    bad.schema_version = 99;
    assert_eq!(
        invoke(
            &command(ECHO),
            &bad,
            "reference.v1",
            BridgeLimits::default(),
            &AtomicBool::new(false)
        )
        .unwrap_err(),
        BridgeError::InvalidRequest
    );
}

#[test]
fn cancellation_during_execution_terminates_the_selected_process() {
    let flag = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(40));
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
        });
        let result = invoke(
            &command("import time\ntime.sleep(30)"),
            &request(),
            "reference.v1",
            BridgeLimits::default(),
            &flag,
        );
        assert_eq!(result.unwrap_err(), BridgeError::Cancelled);
    });
}

#[test]
fn inherited_pipes_are_closed_with_the_provider_process_group() {
    let script = "import sys,subprocess,time\nsys.stdin.read()\nsubprocess.Popen([sys.executable,'-c','import time;time.sleep(30)'])\ntime.sleep(30)";
    let before = Instant::now();
    assert_eq!(
        invoke(
            &command(script),
            &request(),
            "reference.v1",
            BridgeLimits {
                timeout: Duration::from_millis(100),
                ..Default::default()
            },
            &AtomicBool::new(false)
        )
        .unwrap_err(),
        BridgeError::Timeout
    );
    assert!(before.elapsed() < Duration::from_secs(3));
}

#[test]
fn actual_retained_python_function_matches_native_for_all_256_cases() {
    use evidence_gate::{GateInput, gate_disposition};
    let mut provider = command("");
    provider.arguments = vec![
        "-I".into(),
        "-B".into(),
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/reference/dm02_bridge.py")
            .into_os_string(),
    ];
    let request = ReferenceRequest {
        schema_version: 1,
        payload: json!({"bits":(0..=255u16).collect::<Vec<_>>()}),
    };
    let response = invoke(
        &provider,
        &request,
        "rcagent.379669bbe71495bae9542cd4afa04dbd3edf7afc.gate_disposition",
        BridgeLimits::default(),
        &AtomicBool::new(false),
    )
    .unwrap();
    let cases = response.payload["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 256);
    for (i, case) in cases.iter().enumerate() {
        assert_eq!(case["bits"].as_u64(), Some(i as u64));
        let b = i as u8;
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
            case["disposition"].as_str().unwrap(),
            gate_disposition(input).as_str()
        );
    }
}
