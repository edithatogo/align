#!/usr/bin/env python3
"""Align's bounded plan for the existing, pinned digital-equity collector.

This adapter imports the owner's collector; it does not copy or relicense it.
Dependencies are provisioned separately. Native contracts and measurements use
the same collector; a successful run does not itself accept the A16 track.
"""

from __future__ import annotations

import argparse
from contextlib import contextmanager
from datetime import datetime, timezone
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import tomllib


ROOT = Path(__file__).resolve().parents[1]
_PLAN_SPEC = importlib.util.spec_from_file_location("align_plan_sources", ROOT / "scripts/check_plan.py")
PLAN_CONTRACTS = importlib.util.module_from_spec(_PLAN_SPEC)
_PLAN_SPEC.loader.exec_module(PLAN_CONTRACTS)
_NATIVE_SPEC = importlib.util.spec_from_file_location("align_native_evidence", ROOT / "scripts/native_assurance.py")
NATIVE_EVIDENCE = importlib.util.module_from_spec(_NATIVE_SPEC)
_NATIVE_SPEC.loader.exec_module(NATIVE_EVIDENCE)
REPOSITORY = "edithatogo/align"
DONOR_REVISION = "0abdd804f40105f76027c4324607b619c7006b44"
DONOR_SHA256 = "f86eca2f94909be153d823bff3926bfb9ad8a97a5aafa199b178ce1ed08ea918"
CANONICAL_FILES = {
    "scripts/verify_receipt.py": "292110b543c676f7812d32e2961a321b5f9f19df26f7a80582367e7fedb3643e",
    "schemas/verification-receipt.schema.json": "ec2b6902a68328527b1d65e008a98874ca4103015a7535fda989a173b60d6c2e",
}
PRIVACY_REQUIRED = PLAN_CONTRACTS.REQUIRED_STANDARDS_SOURCES
SEED = 20261220
CANONICAL_PYTHON = "3.15.3"
MINIMUM_SUITES = (
    "test_plan_contract.py", "test_plan_assurance.py", "test_plan_views.py", "test_verification_harness.py",
    "test_native_assurance.py",
    "test_assurance_effectiveness.py",
    "test_package_assurance.py",
)
ENVIRONMENT_ALLOWLIST = (
    "PATH", "HOME", "TMPDIR", "TEMP", "TMP", "SYSTEMROOT", "CARGO_HOME", "RUSTUP_HOME",
)


def pinned_file(root: Path, relative: str, expected: str) -> Path:
    """Verify the bytes before loading code, including every path component."""
    path = (root / relative).absolute()
    if ".." in path.parts:
        raise ValueError("producer path traversal is not admitted")
    current = Path(path.anchor)
    for part in path.parts[1:]:
        current /= part
        if current.is_symlink():
            raise ValueError("producer symlink component is not admitted")
    if not path.is_file() or hashlib.sha256(path.read_bytes()).hexdigest() != expected:
        raise ValueError("producer source identity mismatch: " + relative)
    return path


def load_collector(root: Path):
    path = pinned_file(root, "tools/verify.py", DONOR_SHA256)
    name = "align_pinned_collector"
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise ValueError("collector import is unavailable")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def read_standards_lock(root: Path) -> dict:
    """Reject malformed control data with a retained, actionable failure."""
    lock = json.loads((root / "conductor/standards-lock.json").read_text())
    if not isinstance(lock, dict):
        raise ValueError("standards lock must be an object")
    revision = lock.get("revision")
    source_manifest = lock.get("source_manifest")
    if (type(lock.get("schema_version")) is not int or lock["schema_version"] != 1
            or lock.get("repository") != "edithatogo/repository-standards"
            or not isinstance(revision, str) or not re.fullmatch(r"[0-9a-f]{40}", revision)
            or source_manifest != "conductor/standards-source.sha256"):
        raise ValueError("standards lock has invalid identity or source inventory")
    return lock


@contextmanager
def limited_environment():
    """Run only public/synthetic checks without inherited credential variables."""
    previous = os.environ.copy()
    admitted = {key: previous[key] for key in ENVIRONMENT_ALLOWLIST if key in previous}
    os.environ.clear()
    os.environ.update(admitted)
    try:
        yield
    finally:
        os.environ.clear()
        os.environ.update(previous)


def build_plan(collector, root: Path, output: Path, standards: Path, donor: Path,
               lane: str, seed: int, privacy_python: str | None, gitleaks: str | None,
               semantic_python: str | None = None):
    """Select the complete implemented surface; there is no empty/diff shortcut."""
    Check = collector.Check
    python = (sys.executable, "-I", "-B")
    environment = (("PYTHONDONTWRITEBYTECODE", "1"),
                   ("ALIGN_ASSURANCE_SEED", str(seed)), ("ALIGN_DONOR_ROOT", str(donor)),
                   ("ALIGN_STANDARDS_ROOT", str(standards)))
    python_version_code = "import platform, sys; print(platform.python_version()); sys.exit(0 if platform.python_version() == sys.argv[1] else 'Python differs from the qualified exact version')"
    checks = [Check("python/toolchain", (*python, "-c", python_version_code, CANONICAL_PYTHON),
                    environment=environment, timeout_seconds=30),
              Check("plan/contracts", (*python, str(root / "scripts/check_plan.py"),
                    "--standards-root", str(standards)),
                    dependencies=("python/toolchain",),
                    inputs=("scripts/check_plan.py", "conductor/standards-lock.json"),
                    environment=environment, timeout_seconds=120)]
    suites = sorted({*MINIMUM_SUITES, *(path.name for path in (root / "tests").glob("test_*.py"))})
    for filename in suites:
        checks.append(Check("python/" + Path(filename).stem,
                            (*python, "-c", collector.TEST_RUNNER, str(root), filename),
                            dependencies=("python/toolchain",),
                            inputs=("tests/" + filename,), environment=environment,
                            timeout_seconds=180))
    if lane == "deep":
        for repeat_seed in (seed + 1, seed + 2):
            repeat_environment = tuple((key, str(repeat_seed) if key == "ALIGN_ASSURANCE_SEED" else value)
                                       for key, value in environment)
            checks.append(Check("determinism/seed-" + str(repeat_seed),
                                (*python, "-c", collector.TEST_RUNNER, str(root), "test_plan_assurance.py"),
                                dependencies=("python/toolchain",),
                                inputs=("tests/test_plan_assurance.py",),
                                environment=repeat_environment, timeout_seconds=180))
    if lane != "control":
        pin = tomllib.loads((root / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
        if not isinstance(pin, str) or not re.fullmatch(r"\d+\.\d+\.\d+", pin):
            raise ValueError("Rust toolchain must be an exact version")
        native_env = (*environment, ("RUSTUP_TOOLCHAIN", pin), ("RUSTUP_AUTO_INSTALL", "0"),
                      ("CARGO_TARGET_DIR", str(output / "cargo-target")),
                      ("CARGO_BUILD_JOBS", "2"), ("CARGO_INCREMENTAL", "0"),
                      ("CARGO_PROFILE_DEV_DEBUG", "0"), ("CARGO_PROFILE_TEST_DEBUG", "0"),
                      ("CARGO_NET_OFFLINE", "true"), ("CARGO_TERM_COLOR", "never"),
                      ("RUSTDOCFLAGS", "-D warnings"))
        toolchain_code = """import subprocess, sys
for name in ('rustc', 'cargo'):
    value = subprocess.check_output([name, '--version'], text=True).strip()
    print(value)
    if value.split()[1] != sys.argv[1]:
        raise SystemExit('installed native toolchain differs from the exact pin')
"""
        checks.append(Check("native/toolchain", (*python, "-c", toolchain_code, pin),
                            dependencies=("python/toolchain",),
                            inputs=("rust-toolchain.toml",), environment=native_env))

        def native_check(name, command, *, dependencies=("native/toolchain",), inputs=(), outputs=(), timeout_seconds=900):
            # This log convention belongs to the byte-pinned collector and is
            # checked by the adapter tests; commands are never executed here.
            logfile = f"{len(checks):02d}-" + re.sub(r"[^A-Za-z0-9_.-]", "-", name) + ".log"
            checks.append(Check(name, tuple(command), dependencies=dependencies,
                                inputs=tuple(inputs), outputs=tuple(outputs),
                                environment=native_env, timeout_seconds=timeout_seconds))
            return output / logfile

        def native_result(name, mode, logfile, dependency, *, minimal=False):
            destination = name.replace("/", "-") + ".json"
            arguments = (*python, str(root / "scripts/native_assurance.py"), mode,
                         "--input", str(logfile), "--output", str(output / destination))
            dependencies = (dependency,)
            if mode == "rust-tests":
                feature_set = "minimal" if minimal else "all"
                arguments += ("--inventory", str(output / f"native-suite-inventory-{feature_set}.json"))
                dependencies += (f"native/suite-inventory-{feature_set}",)
            if minimal:
                arguments += ("--minimal",)
            native_check(name, arguments, dependencies=dependencies,
                         inputs=("scripts/native_assurance.py",), outputs=(destination,))

        def property_result(name, logfile, dependency, observed_seed):
            destination = name.replace("/", "-") + ".json"
            native_check(name, (*python, str(root / "scripts/native_assurance.py"), "properties",
                          "--input", str(logfile), "--output", str(output / destination),
                          "--seed", str(observed_seed)), dependencies=(dependency,),
                         inputs=("scripts/native_assurance.py",), outputs=(destination,))

        for name, args in (
            ("format", ("fmt", "--all", "--check")),
            ("clippy", ("clippy", "--locked", "--offline", "--workspace", "--all-targets", "--all-features", "--", "-D", "warnings")),
            ("documentation", ("doc", "--locked", "--offline", "--no-deps")),
        ):
            native_check("native/" + name, ("cargo", *args), inputs=("Cargo.toml", "Cargo.lock", "src/lib.rs"))
        native_test_logs = {}
        for feature_set, feature_argument in (("all", "--all-features"), ("minimal", "--no-default-features")):
            inventory_command = ["cargo", "test", "--locked", "--offline", feature_argument]
            for suite in NATIVE_EVIDENCE.REQUIRED_SUITES:
                inventory_command.extend(("--test", suite))
            inventory_name = "native/suite-list-" + feature_set
            inventory_log = native_check(inventory_name, (*inventory_command, "--", "--list"),
                                         inputs=tuple("tests/" + name + ".rs" for name in NATIVE_EVIDENCE.REQUIRED_SUITES))
            native_result("native/suite-inventory-" + feature_set, "inventory", inventory_log,
                          inventory_name, minimal=feature_set == "minimal")
            name = "native/tests-" + feature_set
            logfile = native_check(name, ("cargo", "test", "--locked", "--offline", feature_argument, "--", "--nocapture", "--test-threads=1"),
                                    dependencies=("native/suite-inventory-" + feature_set,))
            native_test_logs[feature_set] = logfile
            native_result("native/results-" + feature_set, "rust-tests", logfile, name,
                          minimal=feature_set == "minimal")
            property_result("properties/" + feature_set, logfile, "native/results-" + feature_set, seed)
        native_check("reference/oracle", (*python, str(root / "tests/fixtures/reference/generate_dm02_reference.py"), "--check"),
                     inputs=("tests/fixtures/reference/generate_dm02_reference.py",))
        reference_log = native_check("reference/bridge", (*python, "-m", "unittest", "discover", "-s",
                                       "tests/fixtures/reference", "-p", "test_dm02_bridge.py", "-v"),
                                     inputs=("tests/fixtures/reference/test_dm02_bridge.py",))
        native_result("reference/bridge-results", "python-tests", reference_log, "reference/bridge")
        native_check("research/canonical-envelope", (*python,
                      str(root / "tests/fixtures/evaluation/research_contracts.py"),
                      "--standards-root", str(standards), "--source-revision",
                      collector.source_identity(root)["revision"]),
                     inputs=("tests/fixtures/evaluation/research_contracts.py",
                             "tests/fixtures/evaluation/research_definition.json",
                             "tests/fixtures/evaluation/research_pipeline.json"))
        native_check("supply-chain/lock-inventory", (*python, str(standards / "scripts/cargo_lock_sbom.py"),
                      "--lockfile", str(root / "Cargo.lock"), "--output", str(output / "resolved.cdx.json"),
                      "--name", REPOSITORY, "--source-sha", collector.source_identity(root)["revision"]),
                     inputs=("Cargo.lock",), outputs=("resolved.cdx.json",))
        native_check("supply-chain/fuzz-lock-inventory", (*python, str(standards / "scripts/cargo_lock_sbom.py"),
                      "--lockfile", str(root / "fuzz/Cargo.lock"), "--output", str(output / "fuzz-resolved.cdx.json"),
                      "--name", REPOSITORY + "/fuzz", "--source-sha", collector.source_identity(root)["revision"]),
                     inputs=("fuzz/Cargo.lock",), outputs=("fuzz-resolved.cdx.json",))
        if lane == "deep":
            semantic = (semantic_python or "align-unprovisioned-semantic-python", "-I", "-B")
            semantic_inputs = (
                "tests/semantic_differential.py", "tests/semantic_reference_controls.py",
                "tests/requirements-semantic-reference.lock", "scripts/native_assurance.py",
                "tests/semantic_validation.rs", "tests/support/mod.rs", "src/interchange.rs",
                "tests/fixtures/interchange/valid.ttl",
                "tests/fixtures/interchange/differential/cases.json",
                "tests/fixtures/interchange/differential/documentary-shapes.ttl",
                "tests/fixtures/interchange/differential/projection.ttl",
            )
            native_check("semantic/toolchain", (*semantic, "-c", python_version_code, "3.15.1"),
                         dependencies=("python/toolchain",),
                         inputs=("tests/requirements-semantic-reference.lock",), timeout_seconds=30)
            semantic_log = native_check(
                "semantic/reference-controls",
                (*semantic, "-c", collector.TEST_RUNNER, str(root), "semantic_reference_controls.py"),
                dependencies=("semantic/toolchain",), inputs=semantic_inputs, timeout_seconds=180)
            native_result("semantic/reference-controls-results", "python-tests", semantic_log,
                          "semantic/reference-controls")
            native_check("semantic/differential",
                         (*semantic, str(root / "tests/semantic_differential.py"), "--repo", str(root),
                          "--native-log", str(native_test_logs["all"]),
                          "--native-inventory", str(output / "native-suite-inventory-all.json"),
                          "--output", str(output / "semantic-differential.json")),
                         dependencies=("native/results-all", "semantic/reference-controls-results"),
                         inputs=semantic_inputs, outputs=("semantic-differential.json",),
                         timeout_seconds=180)
            for repeat_seed in (seed + 1, seed + 2):
                property_env = tuple((key, str(repeat_seed) if key == "ALIGN_ASSURANCE_SEED" else value)
                                     for key, value in native_env)
                name = "properties/seed-" + str(repeat_seed)
                logfile = output / (f"{len(checks):02d}-" + name.replace("/", "-") + ".log")
                checks.append(Check(name,
                                    ("cargo", "test", "--locked", "--offline", "--all-features",
                                     "--test", "property_contracts", "--", "--nocapture"),
                                    dependencies=("native/results-all",),
                                    inputs=("tests/property_contracts.rs",), environment=property_env,
                                    timeout_seconds=180))
                property_result(name + "-results", logfile, name, repeat_seed)
            for mode, timeout in (("mutation", 1500), ("mutation-control-killed", 420),
                                  ("mutation-control-survived", 420), ("mutation-control-unviable", 420),
                                  ("mutation-control-timeout", 420), ("fuzz", 840), ("fuzz-control", 840)):
                destination = "effectiveness-" + mode
                native_check("effectiveness/" + mode, (*python,
                              str(root / "scripts/assurance_effectiveness.py"), mode,
                              "--root", str(root), "--donor-root", str(donor),
                              "--output-dir", str(output / destination), "--seed", str(seed)),
                             dependencies=("native/results-all", "native/results-minimal"),
                             inputs=("scripts/assurance_effectiveness.py", "fuzz/Cargo.toml", "fuzz/Cargo.lock",
                                     "fuzz/fuzz_targets/contract_roundtrip.rs"),
                             outputs=(destination + "/result.json",), timeout_seconds=timeout)
        coverage_version_code = "import subprocess; value = subprocess.check_output(['cargo', 'llvm-cov', '--version'], text=True).strip(); print(value); raise SystemExit(0 if value == 'cargo-llvm-cov 0.8.7' else 'unreviewed coverage tool')"
        native_check("coverage/toolchain", (*python, "-c", coverage_version_code))
        coverage_log = native_check("coverage/rust", ("cargo", "llvm-cov", "--locked", "--offline", "--workspace", "--all-features",
                                      "--lcov", "--output-path", str(output / "rust-raw-lcov.info"), "--", "--nocapture", "--test-threads=1"),
                                    dependencies=("coverage/toolchain", "native/results-all", "native/results-minimal"),
                                    outputs=("rust-raw-lcov.info",))
        native_result("coverage/rust-tests", "rust-tests", coverage_log, "coverage/rust")
        native_check("coverage/normalize", (*python, str(root / "scripts/native_assurance.py"), "coverage",
                      "--input", str(output / "rust-raw-lcov.info"), "--root", str(root),
                      "--output", str(output / "rust-coverage-inventory.json"), "--normalized", str(output / "rust-lcov.info")),
                     dependencies=("coverage/rust-tests",), inputs=("scripts/native_assurance.py",),
                     outputs=("rust-lcov.info", "rust-coverage-inventory.json"))
        dependency_env = tuple(pair for pair in native_env if pair[0] != "CARGO_NET_OFFLINE")
        deny_version_code = """import subprocess
value = subprocess.check_output(['cargo', 'deny', '--version'], text=True).strip()
print(value)
if value != 'cargo-deny 0.22.2':
    raise SystemExit('cargo-deny differs from the admitted canonical action version')
"""
        checks.append(Check("dependency/toolchain", (*python, "-c", deny_version_code),
                            environment=dependency_env, timeout_seconds=30))
        checks.append(Check("dependency/policy", ("cargo", "deny", "--all-features", "--locked", "check"),
                            dependencies=("native/toolchain", "dependency/toolchain"),
                            inputs=("deny.toml", "Cargo.lock"),
                            environment=dependency_env, timeout_seconds=300))
        checks.append(Check("dependency/fuzz-policy", ("cargo", "deny", "--manifest-path", str(root / "fuzz/Cargo.toml"),
                            "--all-features", "--locked", "--config", str(root / "deny.toml"), "check"),
                            dependencies=("native/toolchain", "dependency/toolchain"),
                            inputs=("deny.toml", "fuzz/Cargo.lock"),
                            environment=dependency_env, timeout_seconds=300))
        checks.append(Check("privacy/source", (privacy_python or "align-unprovisioned-privacy-python", "-I",
                            str(standards / "scripts/privacy_guard.py"), "--root", str(root), "--binary",
                            gitleaks or "align-unprovisioned-gitleaks", "--mode", "full", "--profile", "repository"),
                            dependencies=("python/toolchain",),
                            environment=environment, timeout_seconds=1200))
    return checks


def track_readiness(root: Path) -> dict:
    dag = json.loads((root / "conductor/dependencies.json").read_text())
    rows = dag.get("milestones") if isinstance(dag, dict) else None
    if not isinstance(rows, list) or not rows:
        raise ValueError("readiness requires a nonempty milestone list")
    milestones = {}
    for row in rows:
        if (not isinstance(row, dict) or not isinstance(row.get("id"), str)
                or not isinstance(row.get("status"), str) or not isinstance(row.get("requires"), list)
                or any(not isinstance(item, str) for item in row["requires"])
                or row["id"] in milestones):
            raise ValueError("readiness milestone has invalid fields or duplicate identity")
        milestones[row["id"]] = row
    if "A16" not in milestones or any(name not in milestones for name in milestones["A16"]["requires"]):
        raise ValueError("readiness references an absent milestone")
    missing = [name for name in milestones["A16"]["requires"]
               if milestones[name]["status"] != "complete"]
    folder = root / "conductor/tracks/A16-deterministic-assurance"
    if not folder.is_dir():
        folder = root / "conductor/archive/A16-deterministic-assurance"
    tasks = re.findall(r"^- \[([ x!~-])\] \*\*(A16\.\d{2})", (folder / "plan.md").read_text(), re.M)
    if not tasks:
        raise ValueError("readiness requires a nonempty A16 task inventory")
    open_tasks = [identifier for marker, identifier in tasks if marker != "x"]
    return {"status": "blocked" if missing or open_tasks else "recorded_complete",
            "unreceived_prerequisites": missing, "unfulfilled_tasks": open_tasks,
            "scope": "Conductor readiness only; no independent scientific or release authority"}


def source_inventory(collector, root: Path) -> list[dict]:
    """Retain inspectable paths in addition to the reused collector's digest."""
    names = subprocess.check_output(("git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"),
                                    cwd=root, timeout=15)
    inventory = []
    for name in sorted({value.decode("utf-8") for value in names.split(b"\0") if value}):
        path = root / name
        collector.no_symlink_components(path.parent)
        if path.is_symlink():
            row = {"path": name, "kind": "symlink", "sha256": hashlib.sha256(os.fsencode(os.readlink(path))).hexdigest()}
        elif path.is_file():
            row = {"path": name, "kind": "file", "sha256": collector.digest(path)}
        elif not path.exists():
            row = {"path": name, "kind": "missing"}
        elif path.is_dir():
            entry = subprocess.check_output(("git", "ls-files", "--stage", "--", name), cwd=root, timeout=15).decode()
            mode, object_id, _ = entry.split(None, 2)
            if mode != "160000":
                raise ValueError("source inventory directory is not a gitlink")
            row = {"path": name, "kind": "gitlink", "object": object_id}
        else:
            raise ValueError("source inventory contains an unsupported file type")
        inventory.append(row)
    return inventory


def validate_receipt(collector, standards: Path, output: Path, receipt: dict, cutoff: str) -> dict:
    """Reuse the canonical parser; this is consistency, never provenance."""
    verifier = pinned_file(standards, "scripts/verify_receipt.py", CANONICAL_FILES["scripts/verify_receipt.py"])
    pinned_file(standards, "schemas/verification-receipt.schema.json",
                CANONICAL_FILES["schemas/verification-receipt.schema.json"])
    path = output / "verification.json"
    command = [sys.executable, "-I", "-B", str(verifier), str(path), "--sha256", collector.digest(path),
               "--repository", REPOSITORY, "--revision", receipt["revision"], "--not-before", cutoff]
    for check in receipt["checks"]:
        command.extend(("--require-check", check["name"]))
    # The producer is outside Align's measured source. Keep its machine-readable
    # response free of inherited instrumentation and credential variables.
    with limited_environment():
        validation = collector.run_command(collector.Check("receipt/consistency", tuple(command), timeout_seconds=30),
                                           ROOT, output / "receipt-validation.log")
    try:
        report = json.loads((output / "receipt-validation.log").read_text())
    except (OSError, ValueError):
        report = {}
    valid = (validation["exit_code"] in (0, 1) and report.get("mode") == "offline_consistency_only"
             and report.get("result") == receipt["result"]
             and report.get("check_count") == len(receipt["checks"]))
    result = {"command": command, **validation, "valid": valid, "observed": report,
              "receipt_sha256": collector.digest(path), "provenance_verified": False}
    collector.write_json(output / "receipt-validation.json", result)
    return result


def verify(collector, root: Path, output: Path, standards: Path, donor: Path,
           lane: str, seed: int, require_a16: bool = False,
           privacy_python: str | None = None, gitleaks: str | None = None,
           semantic_python: str | None = None) -> tuple[dict, dict]:
    started = datetime.now(timezone.utc).isoformat()
    before = after = None
    records, commands, artifacts = [], [], []
    readiness = {"status": "unknown"}
    standards_revision = None
    source_manifest_identity = None
    try:
        before = collector.source_identity(root)
        collector.write_json(output / "source-inventory.json", source_inventory(collector, root))
        artifacts.append("source-inventory.json")
        records.append({"name": "source/committed-candidate", "result": "fail" if before["dirty"] else "pass",
                        "reason": "uncommitted source requires a new candidate" if before["dirty"] else "clean committed source",
                        "evidence": "manifest.json"})
        lock = read_standards_lock(root)
        standards_revision = lock["revision"]
        sources = PLAN_CONTRACTS.source_pins(root, lock)
        if not CANONICAL_FILES.keys() <= sources.keys() or (lane != "control" and not PRIVACY_REQUIRED <= sources.keys()):
            raise ValueError("required canonical source closure is absent from the manifest")
        source_manifest_identity = {"path": lock["source_manifest"],
                                    "sha256": collector.digest(root / lock["source_manifest"])}
        for relative, expected in sources.items():
            pinned_file(standards, relative, expected)
        for relative, expected in CANONICAL_FILES.items():
            pinned_file(standards, relative, expected)
        checks = build_plan(collector, root, output, standards, donor, lane, seed,
                            privacy_python, gitleaks, semantic_python)
        with limited_environment():
            results, commands, check_artifacts = collector.run_checks(root, output, checks)
        artifacts.extend(check_artifacts)
        records.extend(results)
        after = collector.source_identity(root)
        records.append({"name": "source/unchanged", "result": "pass" if before == after else "fail",
                        "reason": "source identity unchanged" if before == after else "source changed during verification"})
        readiness = track_readiness(root)
        if require_a16:
            records.append({"name": "acceptance/A16", "result": "pass" if readiness["status"] == "recorded_complete" else "skip",
                            "reason": "Conductor prerequisite and task acceptance is separately required",
                            "evidence": "manifest.json"})
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        records.append({"name": "harness/prerequisite", "result": "fail", "reason": type(error).__name__ + ": " + str(error)})
    outcome = "fail" if any(row["result"] == "fail" for row in records) else "partial" if any(row["result"] == "skip" for row in records) else "pass"
    manifest = {"repository": REPOSITORY, "lane": lane, "source_before": before, "source_after": after,
                "commands": commands, "seed": seed, "selection": "full implemented test inventory; no diff selection",
                "a16_readiness": readiness,
                "native_scope": "not selected in control lane" if lane == "control" else "all-feature and minimal Rust contracts, retained reference and measured LLVM coverage",
                "donor": {"repository": "edithatogo/digitalequity", "revision": DONOR_REVISION, "sha256": DONOR_SHA256},
                "canonical_source_manifest": source_manifest_identity,
                "standards_revision": standards_revision,
                "runtime": {"python": sys.version, "system": platform.system(), "machine": platform.machine()},
                "retention": {"log_bytes_per_command": collector.MAX_LOG_BYTES, "retries": 0,
                              "inputs": "public and synthetic only; inherited credentials excluded",
                              "upload_policy": "public-safe review required; do not upload native build directories"},
                "environment_allowlist": list(ENVIRONMENT_ALLOWLIST)}
    collector.write_json(output / "manifest.json", manifest)
    artifacts.append("manifest.json")
    receipt = {"schema_version": 1, "repository": REPOSITORY,
               "revision": before["revision"] if before else "unavailable", "generated_at": started,
               "seed": seed, "result": outcome, "checks": records,
               "artifacts": [{"path": name, "sha256": collector.digest(output / name)} for name in dict.fromkeys(artifacts)]}
    collector.write_json(output / "verification.json", receipt)
    try:
        validation = validate_receipt(collector, standards, output, receipt, started)
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        validation = {"valid": False, "reason": "canonical validation unavailable: " + type(error).__name__,
                      "provenance_verified": False, "receipt_sha256": collector.digest(output / "verification.json")}
        collector.write_json(output / "receipt-validation.json", validation)
    return receipt, validation


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--standards-root", type=Path)
    parser.add_argument("--donor-root", type=Path)
    parser.add_argument("--output-dir", type=Path)
    parser.add_argument("--lane", choices=("control", "pr", "deep"), default="pr")
    parser.add_argument("--seed", type=int, default=SEED)
    parser.add_argument("--privacy-python", default=os.environ.get("ALIGN_PRIVACY_PYTHON"))
    parser.add_argument("--semantic-python", default=os.environ.get("ALIGN_SEMANTIC_PYTHON"))
    parser.add_argument("--gitleaks", default=os.environ.get("ALIGN_GITLEAKS"))
    parser.add_argument("--require-a16", action="store_true")
    args = parser.parse_args()
    try:
        if args.standards_root is None or args.donor_root is None:
            raise ValueError("--standards-root and --donor-root are required")
        if not 0 < args.seed < 2 ** 32 - 2:
            raise ValueError("seed must be positive and its two repeat values must fit an unsigned 32-bit integer")
        standards, donor = args.standards_root.absolute(), args.donor_root.absolute()
        collector = load_collector(donor)
        output = collector.new_output_directory(ROOT, args.output_dir)
        receipt, validation = verify(collector, ROOT, output, standards, donor, args.lane, args.seed,
                                       args.require_a16, args.privacy_python, args.gitleaks,
                                       args.semantic_python)
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        parser.error(str(error))
    print(json.dumps({"result": receipt["result"], "receipt_valid": validation["valid"],
                      "receipt": str(output / "verification.json"), "lane": args.lane,
                      "a16_accepted": False}))
    return 0 if receipt["result"] == "pass" and validation["valid"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
