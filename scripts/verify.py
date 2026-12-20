#!/usr/bin/env python3
"""Align's bounded plan for the existing, pinned digital-equity collector.

This adapter imports the owner's collector; it does not copy or relicense it.
Dependencies are provisioned separately. A successful implemented-scope run is
not acceptance of missing mapping behavior, native coverage, or the A16 track.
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
REPOSITORY = "edithatogo/align"
DONOR_REVISION = "0abdd804f40105f76027c4324607b619c7006b44"
DONOR_SHA256 = "f86eca2f94909be153d823bff3926bfb9ad8a97a5aafa199b178ce1ed08ea918"
CANONICAL_FILES = {
    "scripts/verify_receipt.py": "292110b543c676f7812d32e2961a321b5f9f19df26f7a80582367e7fedb3643e",
    "schemas/verification-receipt.schema.json": "ec2b6902a68328527b1d65e008a98874ca4103015a7535fda989a173b60d6c2e",
}
PRIVACY_FILES = {
    "scripts/privacy_guard.py": "e2ab2ecb706afc6052e79d1304262810840b11b64739cffae82d6ca7f80b8150",
    "scripts/privacy_scan.py": "de38d36f1af8cccc31d2c105f2d6fef30c36c16dda24a246115db66ac8f17fd9",
    "scripts/secrets_scan.py": "a64465d41bb1337da4f1948b7a7e0d8c5a7a672d75bcfcbe0f6a19fc65c54924",
    "privacy/gitleaks.toml": "5af3992cf320cebbc933af0680ca9fee2053967c909d11c41b3e77f3c358e330",
    "privacy/reviewed-findings.json": "ecb3403c3f407778cf0f2726414bd08960ef4e1f1429cabfff02acbdffb628f2",
    "privacy/reviewed-privacy-findings.json": "5322822bce11a72987369ffecfda9c4dfcb8c08293cfdb78d6e209a3fcc0551c",
}
SEED = 20261220
MINIMUM_SUITES = (
    "test_plan_contract.py", "test_plan_assurance.py", "test_verification_harness.py",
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
    sources = lock.get("source_files_sha256")
    if (type(lock.get("schema_version")) is not int or lock["schema_version"] != 1
            or lock.get("repository") != "edithatogo/repository-standards"
            or not isinstance(revision, str) or not re.fullmatch(r"[0-9a-f]{40}", revision)
            or not isinstance(sources, dict) or not sources):
        raise ValueError("standards lock has invalid identity or source inventory")
    for relative, digest in sources.items():
        if (not isinstance(relative, str) or not relative or Path(relative).is_absolute()
                or ".." in Path(relative).parts or not isinstance(digest, str)
                or not re.fullmatch(r"[0-9a-f]{64}", digest)):
            raise ValueError("standards lock has invalid source path or digest")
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


def check_bootstrap(root: Path) -> None:
    """Retain the empty-Rust guard until real native qualification replaces it."""
    listed = subprocess.check_output(("git", "ls-files", "--cached", "--others", "--exclude-standard", "-z", "--", "*.rs"),
                                     cwd=root, timeout=15)
    rust_files = {name.decode() for name in listed.split(b"\0") if name}
    # Cargo can discover these native sources even when an ignore rule hides
    # them. Producer checkouts under .repo-tools are outside this package.
    for folder in ("src", "tests", "examples", "benches"):
        rust_files.update(str(path.relative_to(root)) for path in (root / folder).rglob("*.rs"))
    if (root / "build.rs").exists():
        rust_files.add("build.rs")
    rust_files = sorted(rust_files)
    if rust_files != ["src/lib.rs"]:
        raise ValueError("new Rust sources require native suites and coverage qualification")
    entries = (root / ".github/bootstrap-source.sha256").read_text().splitlines()
    expected_files = {"Cargo.toml", "Cargo.lock", "src/lib.rs"}
    seen = set()
    for line in entries:
        expected, relative = line.split(None, 1)
        if relative in seen or relative not in expected_files or not re.fullmatch(r"[0-9a-f]{64}", expected):
            raise ValueError("invalid bootstrap source inventory")
        pinned_file(root, relative, expected)
        seen.add(relative)
    if seen != expected_files:
        raise ValueError("incomplete bootstrap source inventory")


def build_plan(collector, root: Path, output: Path, standards: Path, donor: Path,
               lane: str, seed: int, privacy_python: str | None, gitleaks: str | None):
    """Select the complete implemented surface; there is no empty/diff shortcut."""
    Check = collector.Check
    python = (sys.executable, "-I", "-B")
    environment = (("PYTHONDONTWRITEBYTECODE", "1"),
                   ("ALIGN_ASSURANCE_SEED", str(seed)), ("ALIGN_DONOR_ROOT", str(donor)),
                   ("ALIGN_STANDARDS_ROOT", str(standards)))
    checks = [Check("plan/contracts", (*python, str(root / "scripts/check_plan.py"),
                    "--standards-root", str(standards)),
                    inputs=("scripts/check_plan.py", "conductor/standards-lock.json"),
                    environment=environment, timeout_seconds=120)]
    suites = sorted({*MINIMUM_SUITES, *(path.name for path in (root / "tests").glob("test_*.py"))})
    for filename in suites:
        checks.append(Check("python/" + Path(filename).stem,
                            (*python, "-c", collector.TEST_RUNNER, str(root), filename),
                            inputs=("tests/" + filename,), environment=environment,
                            timeout_seconds=180))
    if lane == "deep":
        for repeat_seed in (seed + 1, seed + 2):
            repeat_environment = tuple((key, str(repeat_seed) if key == "ALIGN_ASSURANCE_SEED" else value)
                                       for key, value in environment)
            checks.append(Check("determinism/seed-" + str(repeat_seed),
                                (*python, "-c", collector.TEST_RUNNER, str(root), "test_plan_assurance.py"),
                                inputs=("tests/test_plan_assurance.py",),
                                environment=repeat_environment, timeout_seconds=180))
    if lane != "control":
        pin = tomllib.loads((root / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
        if not isinstance(pin, str) or not re.fullmatch(r"\d+\.\d+\.\d+", pin):
            raise ValueError("Rust toolchain must be an exact version")
        native_env = (*environment, ("RUSTUP_TOOLCHAIN", pin), ("RUSTUP_AUTO_INSTALL", "0"),
                      ("CARGO_TARGET_DIR", str(output / "cargo-target")),
                      ("CARGO_BUILD_JOBS", "2"), ("CARGO_INCREMENTAL", "0"),
                      ("CARGO_NET_OFFLINE", "true"), ("RUSTDOCFLAGS", "-D warnings"))
        toolchain_code = """import subprocess, sys
for name in ('rustc', 'cargo'):
    value = subprocess.check_output([name, '--version'], text=True).strip()
    print(value)
    if value.split()[1] != sys.argv[1]:
        raise SystemExit('installed native toolchain differs from the exact pin')
"""
        checks.extend([
            Check("native/bootstrap-inventory", (*python, str(root / "scripts/verify.py"), "--check-bootstrap"),
                  inputs=(".github/bootstrap-source.sha256", "src/lib.rs", "Cargo.toml", "Cargo.lock"), environment=environment),
            Check("native/toolchain", (*python, "-c", toolchain_code, pin),
                  inputs=("rust-toolchain.toml",), environment=native_env),
        ])
        for name, args in (
            ("format", ("fmt", "--all", "--check")),
            ("clippy", ("clippy", "--locked", "--offline", "--workspace", "--all-targets", "--all-features", "--", "-D", "warnings")),
            ("bootstrap-test-build", ("test", "--locked", "--offline", "--all-features")),
            ("documentation", ("doc", "--locked", "--offline", "--no-deps")),
        ):
            checks.append(Check("native/" + name, ("cargo", *args),
                                dependencies=("native/bootstrap-inventory", "native/toolchain"),
                                inputs=("Cargo.toml", "Cargo.lock", "src/lib.rs"),
                                environment=native_env, timeout_seconds=600))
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
        checks.append(Check("privacy/source", (privacy_python or "align-unprovisioned-privacy-python", "-I",
                            str(standards / "scripts/privacy_guard.py"), "--root", str(root), "--binary",
                            gitleaks or "align-unprovisioned-gitleaks", "--mode", "full", "--profile", "repository"),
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
           privacy_python: str | None = None, gitleaks: str | None = None) -> tuple[dict, dict]:
    started = datetime.now(timezone.utc).isoformat()
    before = after = None
    records, commands, artifacts = [], [], []
    readiness = {"status": "unknown"}
    standards_revision = None
    try:
        before = collector.source_identity(root)
        collector.write_json(output / "source-inventory.json", source_inventory(collector, root))
        artifacts.append("source-inventory.json")
        records.append({"name": "source/committed-candidate", "result": "fail" if before["dirty"] else "pass",
                        "reason": "uncommitted source requires a new candidate" if before["dirty"] else "clean committed source",
                        "evidence": "manifest.json"})
        lock = read_standards_lock(root)
        standards_revision = lock["revision"]
        for relative, expected in lock["source_files_sha256"].items():
            pinned_file(standards, relative, expected)
        for relative, expected in CANONICAL_FILES.items():
            pinned_file(standards, relative, expected)
        if lane != "control":
            for relative, expected in PRIVACY_FILES.items():
                pinned_file(standards, relative, expected)
        checks = build_plan(collector, root, output, standards, donor, lane, seed, privacy_python, gitleaks)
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
                "a16_readiness": readiness, "native_scope": "unchanged bootstrap only; zero behavior tests are not qualification",
                "donor": {"repository": "edithatogo/digitalequity", "revision": DONOR_REVISION, "sha256": DONOR_SHA256},
                "canonical_source_sha256": {**CANONICAL_FILES, **(PRIVACY_FILES if lane != "control" else {})},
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
    parser.add_argument("--gitleaks", default=os.environ.get("ALIGN_GITLEAKS"))
    parser.add_argument("--require-a16", action="store_true")
    parser.add_argument("--check-bootstrap", action="store_true", help=argparse.SUPPRESS)
    args = parser.parse_args()
    try:
        if args.check_bootstrap:
            check_bootstrap(ROOT)
            print("unchanged empty-Rust bootstrap; native behavior remains unimplemented")
            return 0
        if args.standards_root is None or args.donor_root is None:
            raise ValueError("--standards-root and --donor-root are required")
        if not 0 <= args.seed < 2 ** 32 - 2:
            raise ValueError("seed and its two repeat values must fit an unsigned 32-bit integer")
        standards, donor = args.standards_root.absolute(), args.donor_root.absolute()
        collector = load_collector(donor)
        output = collector.new_output_directory(ROOT, args.output_dir)
        receipt, validation = verify(collector, ROOT, output, standards, donor, args.lane, args.seed,
                                       args.require_a16, args.privacy_python, args.gitleaks)
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        parser.error(str(error))
    print(json.dumps({"result": receipt["result"], "receipt_valid": validation["valid"],
                      "receipt": str(output / "verification.json"), "lane": args.lane,
                      "a16_accepted": False}))
    return 0 if receipt["result"] == "pass" and validation["valid"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
