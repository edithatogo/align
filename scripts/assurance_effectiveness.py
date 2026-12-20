#!/usr/bin/env python3
"""Fixed cargo-mutants/cargo-fuzz commands and honest result adaptation.

The existing byte-pinned collector owns process creation, log bounds and time
limits. This module supplies one explicit check at a time; it does not schedule,
retry, publish, accept tracks, or replace the collector's verification receipt.
"""

from __future__ import annotations

import argparse
from collections import Counter
import importlib.util
import json
from pathlib import Path
import re
import shutil
import tomllib


MUTANTS_VERSION = "27.1.0"
FUZZ_VERSION = "0.13.2"
NIGHTLY = "nightly-2026-12-19"
NIGHTLY_RUSTC = "rustc 1.103.0-nightly (f80689d74 2026-12-18)"
FUZZ_RUNS = 5000
FUZZ_BYTES = 4096
CONTROL_BYTES = b"align-fuzz-control"
CONTROL_MARKER = "ALIGN_EXPECTED_FUZZ_CONTROL"
MUTATION_FILTER = r" in (AlignmentDocument::from_json|text|spend)( |$)"
MODES = ("mutation", "mutation-control-killed", "mutation-control-survived",
         "mutation-control-unviable", "mutation-control-timeout", "fuzz", "fuzz-control")
MAX_REPORT_BYTES = 8 * 1024 * 1024


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def read_json(path: Path):
    require(path.stat().st_size <= MAX_REPORT_BYTES, "tool report exceeds the admitted byte bound")
    return json.loads(path.read_text(encoding="utf-8"))


def mutation_summary(report: dict, inventory: list) -> dict:
    """Reconcile tool totals to unique outcomes and actual phase statuses."""
    require(isinstance(report, dict) and isinstance(inventory, list), "invalid mutation report shape")
    require(report.get("cargo_mutants_version") == MUTANTS_VERSION, "unqualified mutation report version")
    require(isinstance(report.get("end_time"), str), "mutation report is incomplete")
    require(0 < len(inventory) <= 128, "selected mutation inventory must contain 1..128 entries")
    names = [item.get("name") for item in inventory if isinstance(item, dict)]
    require(len(names) == len(inventory) and all(isinstance(name, str) and name for name in names)
            and len(set(names)) == len(names), "mutation inventory has missing or duplicate identities")
    outcomes = report.get("outcomes")
    require(isinstance(outcomes, list), "mutation outcomes are absent")
    baseline = [row for row in outcomes if isinstance(row, dict) and row.get("scenario") == "Baseline"]
    require(len(baseline) == 1, "exactly one executed mutation baseline is required")
    counts = Counter()
    observed = []
    for row in outcomes:
        require(isinstance(row, dict), "invalid mutation outcome")
        phases = row.get("phase_results")
        require(isinstance(phases, list) and phases, "mutation outcome lacks executed phases")
        require(all(isinstance(phase, dict) and phase.get("phase") in ("Build", "Test", "Check")
                    and isinstance(phase.get("argv"), list) and phase["argv"] for phase in phases),
                "invalid mutation phase evidence")
        require([phase["phase"] for phase in phases] in (["Build"], ["Build", "Test"], ["Check"]),
                "mutation phases are missing or out of order")
        for phase in phases:
            status = phase.get("process_status")
            valid_status = status in ("Success", "Timeout", "Other") if isinstance(status, str) else (
                isinstance(status, dict) and len(status) == 1 and
                ((type(status.get("Failure")) is int and status["Failure"] != 0) or
                 (type(status.get("Signalled")) is int and status["Signalled"] > 0)))
            require(valid_status, "invalid mutation process status")
        last = phases[-1]
        timed_out = any(phase.get("process_status") == "Timeout" for phase in phases)
        build_failed = any(phase["phase"] != "Test" and isinstance(phase.get("process_status"), dict)
                           and "Failure" in phase["process_status"] for phase in phases)
        test_failed = last["phase"] == "Test" and isinstance(last.get("process_status"), dict) \
            and type(last["process_status"].get("Failure")) is int and last["process_status"]["Failure"] != 0
        test_passed = last["phase"] == "Test" and last.get("process_status") == "Success"
        if row["scenario"] == "Baseline":
            require(row.get("summary") == "Success" and test_passed and not timed_out
                    and all(phase.get("process_status") == "Success" for phase in phases),
                    "mutation baseline did not build and pass its tests")
            continue
        scenario = row.get("scenario")
        require(isinstance(scenario, dict) and set(scenario) == {"Mutant"}
                and isinstance(scenario["Mutant"], dict), "invalid mutant identity")
        observed.append(scenario["Mutant"].get("name"))
        summary = row.get("summary")
        expected = ("Unviable" if build_failed else "Timeout" if timed_out else
                    "CaughtMutant" if test_failed else "MissedMutant" if test_passed else
                    "Success" if last.get("process_status") == "Success" else "Failure")
        require(summary == expected, "mutation summary disagrees with executed phases")
        counts[summary] += 1
    require(len(observed) == len(names) and len(set(observed)) == len(observed)
            and set(observed) == set(names), "selected and completed mutation identities differ")
    require(type(report.get("total_mutants")) is int and report["total_mutants"] == len(observed),
            "mutation total disagrees with completed outcomes")
    for key, summary in (("caught", "CaughtMutant"), ("missed", "MissedMutant"),
                         ("timeout", "Timeout"), ("unviable", "Unviable"), ("success", "Success")):
        require(type(report.get(key)) is int and report[key] == counts[summary],
                "mutation counter disagrees with completed outcomes: " + key)
    viable = counts["CaughtMutant"] + counts["MissedMutant"]
    return {"selected": len(names), "completed": len(observed), "killed": counts["CaughtMutant"],
            "survived": counts["MissedMutant"], "timed_out": counts["Timeout"],
            "unviable": counts["Unviable"], "errors": counts["Failure"] + counts["Success"],
            "viable_denominator": viable,
            "kill_ratio": {"numerator": counts["CaughtMutant"], "denominator": viable} if viable else None,
            "equivalent": None, "uncovered": None,
            "classification_limit": "equivalence and per-mutant coverage are not measured by this run"}


def fuzz_summary(log: str) -> dict:
    """Accept terminal libFuzzer evidence, never configured work as completed."""
    done = re.findall(r"^Done (\d+) runs in \d+ second\(s\)\s*$", log, re.MULTILINE)
    terminal = re.findall(r"^#(\d+)\s+DONE\b", log, re.MULTILINE)
    require(len(done) == 1 and len(terminal) == 1 and done[0] == terminal[0],
            "fuzzer lacks a consistent terminal executed-run count")
    executed = int(done[0])
    require(0 < executed <= FUZZ_RUNS, "fuzzer executed no inputs or exceeded its configured run bound")
    require("ERROR: libFuzzer" not in log and "SUMMARY: AddressSanitizer" not in log
            and "LeakSanitizer has encountered a fatal error" not in log
            and "panicked at" not in log, "fuzzer reported a failure")
    return {"executed_runs": executed, "configured_max_runs": FUZZ_RUNS,
            "max_input_bytes": FUZZ_BYTES, "finding_count": 0,
            "scope": "bounded public contract parsing and normalization"}


def mutation_command(crate: Path, output: Path, *, control: str | None = None) -> tuple[str, ...]:
    common = ("cargo", "mutants", "--no-config", "--no-shuffle", "--baseline=run", "--jobs=1",
              "--jobserver-tasks=2", "--no-default-features", "--copy-target=false", "--colors=never",
              "--annotations=none", "--cargo-arg=--locked", "--cargo-arg=--offline",
              "--build-timeout=180", "--timeout=" + ("2" if control == "timeout" else "60"),
              "--dir", str(crate), "--output", str(output))
    if control:
        pattern = r"replace observed -> usize with 0$" if control == "unviable" else r"replace observed -> bool with false$"
        return (*common, "--file=src/lib.rs", "--re", pattern)
    return (*common, "--file=src/contracts.rs", "--file=src/graph.rs", "--re", MUTATION_FILTER)


def control_crate(path: Path, kind: str) -> None:
    (path / "src").mkdir(parents=True)
    (path / "Cargo.toml").write_text(
        '[package]\nname="align-mutation-control"\nversion="0.0.0"\nedition="2024"\npublish=false\n[workspace]\n',
        encoding="utf-8")
    function = "pub fn observed() -> bool { true }"
    test = {"killed": "assert!(observed());", "survived": "let _ = observed();",
            "timeout": "if !observed() { loop { std::thread::sleep(std::time::Duration::from_millis(100)); } }"}.get(kind)
    if kind == "unviable":
        function = "pub const fn observed() -> usize { 1 }\nconst _: [(); observed()] = [(); 1];"
        test = "assert_eq!(observed(), 1);"
    require(test is not None, "unknown mutation control")
    (path / "src/lib.rs").write_text(function + "\n#[cfg(test)] mod tests { use super::*; #[test] fn control() { "
                                    + test + " } }\n", encoding="utf-8")


def adapter_module(root: Path):
    spec = importlib.util.spec_from_file_location("align_effectiveness_collector_adapter", root / "scripts/verify.py")
    require(spec is not None and spec.loader is not None, "verification adapter is unavailable")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def execute(args) -> int:
    root = args.root.resolve(strict=True)
    adapter = adapter_module(root)
    collector = adapter.load_collector(args.donor_root)
    output = collector.new_output_directory(root, args.output_dir)
    result = {"schema_version": 1, "mode": args.mode, "seed": args.seed, "result": "fail",
              "commands": [], "measurement": None, "authority": "candidate software evidence only"}
    stable = tomllib.loads((root / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
    require(isinstance(stable, str) and re.fullmatch(r"\d+\.\d+\.\d+", stable) is not None,
            "stable Rust must have an exact pin")
    (output / "tmp").mkdir()
    environment = (("CARGO_TARGET_DIR", str(output / "cargo-target")), ("CARGO_NET_OFFLINE", "true"),
                   ("CARGO_INCREMENTAL", "0"), ("CARGO_BUILD_JOBS", "2"), ("CARGO_TERM_COLOR", "never"),
                   ("RUSTUP_AUTO_INSTALL", "0"), ("RUSTUP_TOOLCHAIN", stable),
                   ("ALIGN_ASSURANCE_SEED", str(args.seed)), ("TMPDIR", str(output / "tmp")))

    def command(name, argv, *, cwd=root, timeout=180, nightly=False):
        env = tuple((key, NIGHTLY if nightly and key == "RUSTUP_TOOLCHAIN" else value) for key, value in environment)
        logfile = output / (name + ".log")
        check = collector.Check(name, tuple(argv), environment=env, timeout_seconds=timeout)
        observed = collector.run_command(check, cwd, logfile)
        result["commands"].append({"name": name, "argv": list(argv), "cwd": str(cwd), "environment": dict(env),
                                   "timeout_seconds": timeout, **observed, "log": logfile.name,
                                   "log_sha256": collector.digest(logfile)})
        require(observed["reason"] is None and not observed["log_truncated"],
                name + " did not finish with complete bounded diagnostics")
        return observed["exit_code"], logfile.read_text(encoding="utf-8", errors="replace")

    try:
        with adapter.limited_environment():
            if args.mode.startswith("mutation"):
                code, version = command("tool-version", ("cargo", "mutants", "--version"), timeout=30)
                require(code == 0 and version.strip() == "cargo-mutants " + MUTANTS_VERSION, "unqualified cargo-mutants")
                kind = args.mode.removeprefix("mutation-control-") if args.mode != "mutation" else None
                crate = root
                if kind:
                    crate = output / "control"
                    control_crate(crate, kind)
                    code, _ = command("control-lock", ("cargo", "generate-lockfile", "--offline"), cwd=crate, timeout=30)
                    require(code == 0, "mutation control lock generation failed")
                argv = mutation_command(crate, output, control=kind)
                code, selected = command("mutation-inventory", (*argv, "--list", "--json"), timeout=60)
                require(code == 0, "mutation enumeration failed")
                inventory = json.loads(selected)
                require(isinstance(inventory, list) and 0 < len(inventory) <= 128, "mutation selection is empty or excessive")
                collector.write_json(output / "selected.json", inventory)
                code, _ = command("mutation-execution", argv, timeout=1200 if kind is None else 240)
                raw = output / "mutants.out"
                actual_inventory = read_json(raw / "mutants.json")
                require(inventory == actual_inventory, "mutation selection changed between enumeration and execution")
                measurement = mutation_summary(read_json(raw / "outcomes.json"), inventory)
                result["measurement"] = measurement
                result["raw_reports"] = {name: collector.digest(raw / name) for name in ("mutants.json", "outcomes.json")}
                expected_exit = 3 if measurement["timed_out"] else 2 if measurement["survived"] else 0
                require(code == expected_exit, "mutation exit disagrees with completed outcomes")
                if kind:
                    expected = {"killed": "killed", "survived": "survived", "timeout": "timed_out", "unviable": "unviable"}[kind]
                    require(measurement["selected"] == 1 and measurement[expected] == 1,
                            "mutation control did not produce its declared outcome")
                else:
                    require(measurement["killed"] > 0 and all(measurement[key] == 0 for key in
                            ("survived", "timed_out", "unviable", "errors")), "product mutation gate has unresolved outcomes")
            else:
                code, version = command("tool-version", ("cargo", "fuzz", "--version"), timeout=30)
                require(code == 0 and version.strip() == "cargo-fuzz " + FUZZ_VERSION, "unqualified cargo-fuzz")
                code, version = command("nightly-version", ("rustc", "--version"), timeout=30, nightly=True)
                require(code == 0 and version.strip() == NIGHTLY_RUSTC, "unqualified fuzz nightly")
                workspace = output / "fuzz-workspace"
                (workspace / "fuzz_targets").mkdir(parents=True)
                manifest = (root / "fuzz/Cargo.toml").read_text(encoding="utf-8")
                old = 'align = { package = "align-frame", path = "..", default-features = false }'
                require(manifest.count(old) == 1, "fuzz path dependency requires explicit review")
                manifest = manifest.replace(old, 'align = { package = "align-frame", path = ' + json.dumps(str(root)) + ', default-features = false }')
                (workspace / "Cargo.toml").write_text(manifest, encoding="utf-8")
                for relative in ("Cargo.lock", "fuzz_targets/contract_roundtrip.rs"):
                    source = collector.no_symlink_components(root / "fuzz" / relative)
                    shutil.copyfile(source, workspace / relative)
                locked = collector.digest(workspace / "Cargo.lock")
                code, _ = command("fuzz-lock-check", ("cargo", "metadata", "--locked", "--offline", "--no-deps", "--format-version=1"),
                                  cwd=workspace, timeout=60, nightly=True)
                require(code == 0, "fuzz lock preflight failed")
                corpus = output / "corpus"
                corpus.mkdir()
                control = args.mode == "fuzz-control"
                if control:
                    (corpus / "intentional-control").write_bytes(CONTROL_BYTES)
                else:
                    # Reuse the hand-authored compatibility fixture as a public seed.
                    fixture = (root / "tests/compatibility_contracts.rs").read_text(encoding="utf-8")
                    matches = re.findall(r'const VERSION_ONE: &str = r#"(.*?)"#;', fixture, re.DOTALL)
                    require(len(matches) == 1 and len(matches[0].encode()) <= FUZZ_BYTES, "public version-one seed is unavailable")
                    (corpus / "version-one.json").write_text(matches[0], encoding="utf-8")
                    (corpus / "empty.json").write_text('{"schema_version":1,"frameworks":[],"editions":[],"sources":[],"requirements":[],"evidence":[],"assertions":[]}', encoding="utf-8")
                argv = ["cargo", "fuzz", "run", "--fuzz-dir", str(workspace), "--target-dir", str(output / "cargo-target"),
                        "--target=x86_64-unknown-linux-gnu", "--jobs=1"]
                if control:
                    argv.extend(("--features", "failure-control"))
                argv.extend(("contract_roundtrip", str(corpus), "--", "-runs=" + str(FUZZ_RUNS), "-max_len=" + str(FUZZ_BYTES),
                             "-timeout=2", "-rss_limit_mb=512", "-max_total_time=30", "-seed=" + str(args.seed)))
                code, log = command("fuzz-execution", argv, cwd=workspace, timeout=600, nightly=True)
                require(collector.digest(workspace / "Cargo.lock") == locked, "cargo-fuzz changed the admitted lock")
                artifacts = sorted((workspace / "artifacts/contract_roundtrip").glob("*"))
                result["artifacts"] = [{"path": str(path.relative_to(output)), "bytes": path.stat().st_size,
                                         "sha256": collector.digest(path)} for path in artifacts if path.is_file()]
                if control:
                    require(code != 0 and CONTROL_MARKER in log and "ERROR: libFuzzer" in log,
                            "fuzz control did not observe the intended panic")
                    require(any(path.is_file() and path.read_bytes() == CONTROL_BYTES for path in artifacts),
                            "fuzz control did not retain its exact failing input")
                    result["measurement"] = {"expected_failure_observed": True, "finding_count": 1,
                                               "scope": "intentional tool control; not a product finding"}
                else:
                    require(code == 0 and not artifacts, "product fuzzing failed or retained a failure artifact")
                    result["measurement"] = fuzz_summary(log)
                result["fuzz_lock_sha256"] = locked
            result["result"] = "pass"
    except (ValueError, OSError, KeyError, TypeError) as exc:
        result["reason"] = str(exc)
    collector.write_json(output / "result.json", result)
    print(json.dumps({"mode": args.mode, "result": result["result"], "evidence": str(output / "result.json"),
                      "measurement": result["measurement"]}, sort_keys=True, allow_nan=False))
    return 0 if result["result"] == "pass" else 1


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=MODES)
    parser.add_argument("--root", required=True, type=Path)
    parser.add_argument("--donor-root", required=True, type=Path)
    parser.add_argument("--output-dir", required=True, type=Path)
    parser.add_argument("--seed", type=int, default=20261220)
    args = parser.parse_args()
    require(0 < args.seed <= 2**32 - 1, "seed must be a nonzero unsigned 32-bit integer")
    return execute(args)


if __name__ == "__main__":
    raise SystemExit(main())
