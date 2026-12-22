#!/usr/bin/env python3
"""Offline packaging, feature-matrix, reproducibility, and release-validation helpers.

All subcommands write strictly into a new external --output-dir and never mutate
the checked-out repository. Registry publication is never performed here;
unpublished Git dependencies (evidence-gate) are reported honestly as blocked
for crates.io normalization rather than bypassed.
"""

from __future__ import annotations

import argparse
from datetime import datetime, timezone
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import tarfile
import tomllib


ALLOWED_EXACT_FILES = frozenset({
    "Cargo.toml",
    "Cargo.lock",
    "LICENSE",
    "README.md",
    "CHANGELOG.md",
    "CITATION.cff",
})
CARGO_GENERATED_ENTRIES = frozenset({
    "Cargo.toml.orig",
    ".cargo_vcs_info.json",
})
ALLOWED_PREFIXES = (
    "src/",
    "tests/",
    "examples/",
    "benches/",
    "docs/",
    "third-party/",
)
FORBIDDEN_PREFIXES = (
    ".github/",
    "conductor/",
    "fuzz/",
    "target/",
    ".git/",
)
FEATURE_MATRIX = (
    ("minimal", ("--no-default-features",)),
    ("default", ()),
    ("process-bridge", ("--no-default-features", "--features", "process-bridge")),
    ("semantic", ("--no-default-features", "--features", "semantic")),
    ("all-features", ("--all-features",)),
)


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    return sha256_bytes(path.read_bytes())


def ensure_external_output(repo: Path, output_dir: Path) -> Path:
    repo_r = repo.resolve(strict=True)
    out = output_dir.absolute()
    if out.resolve().is_relative_to(repo_r):
        raise ValueError("output-dir must be outside the repository checkout")
    if out.exists():
        raise FileExistsError(f"output-dir already exists: {out}")
    out.mkdir(parents=True, mode=0o700)
    return out


def validate_manifest(cargo_toml: dict) -> dict:
    pkg = cargo_toml.get("package") or {}
    errors = []
    if pkg.get("name") != "align-frame":
        errors.append(f"unexpected package.name: {pkg.get('name')!r}")
    if pkg.get("license") != "Apache-2.0":
        errors.append(f"unexpected package.license: {pkg.get('license')!r}")
    if pkg.get("publish") is not False:
        errors.append("package.publish must remain false")
    deps = cargo_toml.get("dependencies") or {}
    eg = deps.get("evidence-gate")
    if not isinstance(eg, dict):
        errors.append("evidence-gate dependency missing or malformed")
    else:
        rev = eg.get("rev", "")
        git_url = eg.get("git", "")
        if not git_url.startswith("https://github.com/edithatogo/repository-standards"):
            errors.append(f"unexpected evidence-gate git source: {git_url!r}")
        if not isinstance(rev, str) or not re.fullmatch(r"[0-9a-f]{40}", rev):
            errors.append("evidence-gate must be pinned to an immutable 40-char git rev")
        if "path" in eg:
            errors.append("evidence-gate must not use an unapproved local vendored path")
    if errors:
        raise ValueError("; ".join(errors))
    return {
        "package_name": pkg["name"],
        "version": pkg.get("version"),
        "license": pkg["license"],
        "publish": False,
        "evidence_gate_git": eg["git"],
        "evidence_gate_rev": eg["rev"],
    }


def validate_package_allowlist(entries: list[str]) -> dict:
    cleaned = []
    rejected = []
    for raw in entries:
        entry = raw.strip().replace("\\", "/")
        if not entry:
            continue
        if entry.startswith("./"):
            entry = entry[2:]
        if entry in CARGO_GENERATED_ENTRIES:
            cleaned.append(entry)
            continue
        if (entry.startswith("/") or ".." in entry.split("/")
                or any(entry.startswith(prefix) for prefix in FORBIDDEN_PREFIXES)
                or Path(entry).name.startswith(".env")):
            rejected.append(entry)
            continue
        if entry in ALLOWED_EXACT_FILES or any(entry.startswith(prefix) for prefix in ALLOWED_PREFIXES):
            cleaned.append(entry)
        else:
            rejected.append(entry)
    if rejected:
        raise ValueError("package payload contains disallowed paths: " + ", ".join(sorted(rejected)))
    if not cleaned:
        raise ValueError("package payload list is empty")
    return {"entries": sorted(set(cleaned)), "count": len(set(cleaned))}


def build_normalized_source_archive(repo: Path, entries: list[str], destination: Path) -> dict:
    """Create a deterministic tar.gz of the exact allowlisted package files."""
    repo_r = repo.resolve(strict=True)
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w", format=tarfile.USTAR_FORMAT) as tf:
        for rel in sorted(set(entries)):
            if rel in CARGO_GENERATED_ENTRIES:
                continue
            src = repo_r / rel
            if not src.is_file() or src.is_symlink():
                raise ValueError(f"archive entry missing or symlink: {rel}")
            data = src.read_bytes()
            info = tarfile.TarInfo(name=f"align-frame/{rel}")
            info.size = len(data)
            info.mode = 0o644
            info.uid = 0
            info.gid = 0
            info.uname = ""
            info.gname = ""
            info.mtime = 0
            tf.addfile(info, io.BytesIO(data))
    compressed = gzip.compress(buf.getvalue(), compresslevel=6, mtime=0)
    destination.write_bytes(compressed)
    return {
        "path": str(destination),
        "bytes": len(compressed),
        "sha256": sha256_bytes(compressed),
        "entry_count": len([e for e in set(entries) if e not in CARGO_GENERATED_ENTRIES]),
    }


def extract_archive(archive: Path, destination: Path) -> Path:
    destination.mkdir(parents=True, exist_ok=True)
    dest_r = destination.resolve(strict=True)
    with tarfile.open(archive, mode="r:gz") as tf:
        for member in tf.getmembers():
            target = (dest_r / member.name).resolve()
            if not target.is_relative_to(dest_r) or member.issym() or member.islnk():
                raise ValueError(f"unsafe archive member: {member.name}")
            if member.isfile():
                target.parent.mkdir(parents=True, exist_ok=True)
                extracted = tf.extractfile(member)
                if extracted is None:
                    raise ValueError(f"unreadable archive member: {member.name}")
                target.write_bytes(extracted.read())
    return dest_r / "align-frame"


def tree_digest(root: Path) -> str:
    h = hashlib.sha256()
    for path in sorted(p for p in root.rglob("*") if p.is_file()):
        rel = path.relative_to(root).as_posix()
        h.update(rel.encode("utf-8"))
        h.update(b"\0")
        h.update(sha256_file(path).encode("ascii"))
        h.update(b"\n")
    return h.hexdigest()


def _decode_partial(value: str | bytes | None) -> str:
    if value is None:
        return ""
    if isinstance(value, bytes):
        return value.decode("utf-8", errors="replace")
    return value


def run_cmd(argv: list[str], cwd: Path, env: dict[str, str], timeout: int = 600) -> dict:
    started = datetime.now(timezone.utc).isoformat()
    kwargs: dict = {"cwd": cwd, "env": env, "text": True, "stdout": subprocess.PIPE, "stderr": subprocess.PIPE}
    if os.name == "posix":
        kwargs["start_new_session"] = True
    proc = subprocess.Popen(argv, **kwargs)
    try:
        stdout, stderr = proc.communicate(timeout=timeout)
        return {
            "argv": argv,
            "cwd": str(cwd),
            "exit_code": proc.returncode,
            "timed_out": False,
            "started_at": started,
            "stdout": stdout or "",
            "stderr": stderr or "",
        }
    except subprocess.TimeoutExpired:
        if os.name == "posix":
            try:
                os.killpg(proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        else:
            proc.kill()
        stdout, stderr = proc.communicate()
        return {
            "argv": argv,
            "cwd": str(cwd),
            "exit_code": None,
            "timed_out": True,
            "timeout_seconds": timeout,
            "started_at": started,
            "stdout": _decode_partial(stdout),
            "stderr": _decode_partial(stderr),
        }


def write_json(path: Path, data: dict) -> None:
    path.write_text(json.dumps(data, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def cargo_env(target_dir: Path) -> dict[str, str]:
    env = dict(os.environ)
    env["CARGO_TARGET_DIR"] = str(target_dir)
    env["CARGO_NET_OFFLINE"] = "true"
    env["CARGO_INCREMENTAL"] = "0"
    env["CARGO_BUILD_JOBS"] = "2"
    env["CARGO_TERM_COLOR"] = "never"
    return env


def collect_allowlist_entries(repo: Path) -> list[str]:
    """Use cargo package --list when git ref backend allows; otherwise fall back to Cargo.toml include rules."""
    manifest = tomllib.loads((repo / "Cargo.toml").read_text(encoding="utf-8"))
    validate_manifest(manifest)
    proc = subprocess.run(
        ["cargo", "package", "--locked", "--allow-dirty", "--list"],
        cwd=repo, text=True, capture_output=True, timeout=60,
    )
    if proc.returncode == 0:
        return [line.strip() for line in proc.stdout.splitlines() if line.strip()]
    raise RuntimeError(f"cargo package --list failed (exit {proc.returncode}): {proc.stderr.strip()}")


def cmd_feature_matrix(args) -> int:
    repo = args.root.resolve(strict=True)
    out = ensure_external_output(repo, args.output_dir)
    target = Path(os.environ.get("CARGO_TARGET_DIR", str(out / "cargo-target")))
    env = cargo_env(target)
    results = []
    ok = True
    for label, flags in FEATURE_MATRIX:
        argv = ["cargo", "test", "--locked", "--offline", *flags]
        res = run_cmd(argv, repo, env)
        results.append({
            "combination": label,
            "exit_code": res["exit_code"],
            "timed_out": res.get("timed_out", False),
            "argv": argv,
        })
        (out / f"feature-{label}.log").write_text(res["stdout"] + res["stderr"], encoding="utf-8")
        if res["exit_code"] != 0 or res.get("timed_out", False):
            ok = False
    example = run_cmd(["cargo", "run", "--locked", "--offline", "--example", "documentary_map"], repo, env)
    (out / "example-documentary_map.log").write_text(example["stdout"] + example["stderr"], encoding="utf-8")
    if example["exit_code"] != 0 or example.get("timed_out", False):
        ok = False
    invalid = run_cmd(["cargo", "check", "--locked", "--offline", "--features", "nonexistent-feature"], repo, env)
    (out / "negative-invalid-feature.log").write_text(invalid["stdout"] + invalid["stderr"], encoding="utf-8")
    negative_ok = (not invalid.get("timed_out", False)) and invalid["exit_code"] not in (None, 0)
    if not negative_ok:
        ok = False
    report = {
        "schema_version": 1,
        "kind": "feature_matrix",
        "result": "pass" if ok else "fail",
        "combinations": results,
        "example_documentary_map_exit": example["exit_code"],
        "example_documentary_map_timed_out": example.get("timed_out", False),
        "invalid_feature_rejected": negative_ok,
        "invalid_feature_exit": invalid["exit_code"],
        "invalid_feature_timed_out": invalid.get("timed_out", False),
    }
    write_json(out / "feature-matrix.json", report)
    print(json.dumps({"result": report["result"], "output": str(out / "feature-matrix.json")}))
    return 0 if ok else 1


def cmd_inspect_package(args) -> int:
    repo = args.root.resolve(strict=True)
    out = ensure_external_output(repo, args.output_dir)
    manifest = tomllib.loads((repo / "Cargo.toml").read_text(encoding="utf-8"))
    manifest_info = validate_manifest(manifest)
    list_res = run_cmd(["cargo", "package", "--locked", "--list"], repo, cargo_env(out / "cargo-target"), timeout=120)
    (out / "package-list.log").write_text(list_res["stdout"] + list_res["stderr"], encoding="utf-8")
    allowlist_info = None
    if list_res["exit_code"] == 0:
        entries = [line.strip() for line in list_res["stdout"].splitlines() if line.strip()]
        allowlist_info = validate_package_allowlist(entries)
    pkg_res = run_cmd(["cargo", "package", "--locked"], repo, cargo_env(out / "cargo-target"), timeout=180)
    (out / "package-build.log").write_text(pkg_res["stdout"] + pkg_res["stderr"], encoding="utf-8")
    registry_status = (
        "timeout" if pkg_res.get("timed_out", False)
        else "packaged" if pkg_res["exit_code"] == 0
        else "registry_package_blocked" if pkg_res["exit_code"] == 101 and "evidence-gate" in (pkg_res["stderr"] + pkg_res["stdout"])
        else "failed"
    )
    report = {
        "schema_version": 1,
        "kind": "inspect_package",
        "manifest": manifest_info,
        "package_list_exit": list_res["exit_code"],
        "package_list_timed_out": list_res.get("timed_out", False),
        "allowlist": allowlist_info,
        "cargo_package_exit": pkg_res["exit_code"],
        "cargo_package_timed_out": pkg_res.get("timed_out", False),
        "registry_package_status": registry_status,
        "publish_authorized": False,
        "result": "pass" if (not list_res.get("timed_out", False)) and list_res["exit_code"] == 0 and allowlist_info is not None and registry_status not in ("failed", "timeout") else "fail",
    }
    write_json(out / "inspect-package.json", report)
    print(json.dumps({"result": report["result"], "registry_package_status": registry_status, "output": str(out / "inspect-package.json")}))
    return 0 if report["result"] == "pass" else 1


def create_consumer_project(consumer_dir: Path, dep_path: Path) -> None:
    (consumer_dir / "src").mkdir(parents=True, exist_ok=True)
    (consumer_dir / "Cargo.toml").write_text(
        '[package]\n'
        'name = "align-clean-consumer"\n'
        'version = "0.0.0"\n'
        'edition = "2024"\n'
        'publish = false\n'
        '[workspace]\n'
        '[dependencies]\n'
        f'align = {{ package = "align-frame", path = {json.dumps(str(dep_path))} }}\n',
        encoding="utf-8",
    )
    (consumer_dir / "src/main.rs").write_text(
        'use align::contracts::AlignmentDocument;\n'
        'fn main() {\n'
        '    let raw = r#"{"schema_version":1,"frameworks":[],"editions":[],"sources":[],"requirements":[],"evidence":[],"assertions":[]}"#;\n'
        '    let doc = AlignmentDocument::from_json(raw).expect("valid empty v1 document");\n'
        '    println!("{}", doc.digest().expect("digest"));\n'
        '}\n',
        encoding="utf-8",
    )


def cmd_reproducibility_and_rollback(args) -> int:
    repo = args.root.resolve(strict=True)
    out = ensure_external_output(repo, args.output_dir)
    entries = collect_allowlist_entries(repo)
    allowlist_info = validate_package_allowlist(entries)
    a1 = build_normalized_source_archive(repo, allowlist_info["entries"], out / "source-a.tar.gz")
    a2 = build_normalized_source_archive(repo, allowlist_info["entries"], out / "source-b.tar.gz")
    archive_identical = a1["sha256"] == a2["sha256"]

    extracted = extract_archive(out / "source-a.tar.gz", out / "extracted-a")
    before_digest = tree_digest(extracted)

    target_base = Path(os.environ.get("CARGO_TARGET_DIR", str(out / "cargo-target")))
    baseline_consumer = out / "consumer-baseline"
    create_consumer_project(baseline_consumer, extracted)
    lock_src = repo / "Cargo.lock"
    if lock_src.is_file():
        (baseline_consumer / "Cargo.lock").write_text(lock_src.read_text(encoding="utf-8"), encoding="utf-8")

    run1 = run_cmd(["cargo", "run", "--offline", "--quiet"], baseline_consumer, cargo_env(target_base / "build-1"))
    (out / "consumer-build-1.log").write_text(run1["stdout"] + run1["stderr"], encoding="utf-8")
    run2 = run_cmd(["cargo", "run", "--offline", "--quiet"], baseline_consumer, cargo_env(target_base / "build-2"))
    (out / "consumer-build-2.log").write_text(run2["stdout"] + run2["stderr"], encoding="utf-8")
    after_digest = tree_digest(extracted)
    source_unchanged = before_digest == after_digest

    bin1 = target_base / "build-1/debug/align-clean-consumer"
    bin2 = target_base / "build-2/debug/align-clean-consumer"
    bin1_sha = sha256_file(bin1) if bin1.is_file() else None
    bin2_sha = sha256_file(bin2) if bin2.is_file() else None
    builds_bit_identical = bin1_sha is not None and bin1_sha == bin2_sha

    # Rollback requires a distinct previously accepted archive; never claim
    # genuine rollback from reinstalling identical bytes under another path.
    baseline_archive_arg = getattr(args, "baseline_archive", None)
    rollback_status = "deferred_no_prior_release"
    reinstall_ok = (
        run1["exit_code"] == 0
        and run2["exit_code"] == 0
        and not run1.get("timed_out", False)
        and not run2.get("timed_out", False)
        and run1["stdout"].strip() == run2["stdout"].strip()
        and len(run1["stdout"].strip()) == 64
    )
    cand_run = {"exit_code": None, "timed_out": False, "stdout": ""}
    restored_run = {"exit_code": None, "timed_out": False, "stdout": ""}
    rollback_ok = False
    if baseline_archive_arg is not None:
        baseline_archive = Path(baseline_archive_arg)
        if not baseline_archive.is_file():
            raise ValueError(f"baseline archive not found: {baseline_archive}")
        baseline_sha = sha256_file(baseline_archive)
        if baseline_sha == a1["sha256"]:
            rollback_status = "same_source_archive_not_distinct_rollback"
        else:
            extracted_prior = extract_archive(baseline_archive, out / "extracted-prior")
            create_consumer_project(baseline_consumer, extracted_prior)
            restored_run = run_cmd(["cargo", "run", "--offline", "--quiet"], baseline_consumer, cargo_env(target_base / "build-restored"))
            (out / "consumer-restored.log").write_text(restored_run["stdout"] + restored_run["stderr"], encoding="utf-8")
            create_consumer_project(baseline_consumer, extracted)
            cand_run = run_cmd(["cargo", "run", "--offline", "--quiet"], baseline_consumer, cargo_env(target_base / "build-candidate"))
            (out / "consumer-candidate.log").write_text(cand_run["stdout"] + cand_run["stderr"], encoding="utf-8")
            rollback_ok = (
                restored_run["exit_code"] == 0
                and cand_run["exit_code"] == 0
                and not restored_run.get("timed_out", False)
                and not cand_run.get("timed_out", False)
            )
            rollback_status = "distinct_artifact_rollback_passed" if rollback_ok else "distinct_artifact_rollback_failed"
    ok = archive_identical and source_unchanged and reinstall_ok and (
        rollback_status == "deferred_no_prior_release" or rollback_ok
    )
    report = {
        "schema_version": 1,
        "kind": "reproducibility_and_rollback",
        "result": "pass" if ok else "fail",
        "source_archive": a1,
        "source_archive_repeat_sha256": a2["sha256"],
        "source_archive_identical": archive_identical,
        "extracted_source_unchanged": source_unchanged,
        "consumer_builds_bit_identical": builds_bit_identical,
        "consumer_binary_sha256": {"build_1": bin1_sha, "build_2": bin2_sha},
        "declared_nondeterminism": [
            "Absolute build/source paths and linker metadata may differ between separate target directories.",
            "Bit-identical binary output is not claimed unless consumer_builds_bit_identical is true.",
        ],
        "clean_consumer_repeat_ok": reinstall_ok,
        "rollback_exercise": {
            "status": rollback_status,
            "baseline_exit": run1["exit_code"],
            "candidate_exit": cand_run["exit_code"],
            "restored_exit": restored_run["exit_code"],
            "distinct_artifact_verified": rollback_ok,
        },
    }
    write_json(out / "reproducibility-and-rollback.json", report)
    print(json.dumps({"result": report["result"], "source_archive_identical": archive_identical, "rollback_status": rollback_status}))
    return 0 if ok else 1


def cmd_release_contract(args) -> int:
    repo = args.root.resolve(strict=True)
    out = ensure_external_output(repo, args.output_dir)
    manifest = tomllib.loads((repo / "Cargo.toml").read_text(encoding="utf-8"))
    manifest_info = validate_manifest(manifest)
    changelog = (repo / "CHANGELOG.md").read_text(encoding="utf-8")
    version = manifest_info["version"]
    version_in_changelog = f"{version} engineering candidate" in changelog or f"## {version}" in changelog
    git_sha = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repo, text=True).strip()
    git_tree = subprocess.check_output(["git", "rev-parse", "HEAD^{tree}"], cwd=repo, text=True).strip()
    git_status = subprocess.check_output(["git", "status", "--porcelain=v1", "--untracked-files=all"], cwd=repo, text=True)
    source_clean = git_status.strip() == ""
    rustc_ver = subprocess.check_output(["rustc", "--version"], cwd=repo, text=True).strip()
    artifact_hashes = {}
    missing_artifacts = []
    for p in args.artifact or []:
        path = Path(p)
        if not path.is_file():
            missing_artifacts.append(str(p))
        else:
            artifact_hashes[path.name] = sha256_file(path)
    ok = version_in_changelog and not missing_artifacts and source_clean
    report = {
        "schema_version": 1,
        "kind": "release_validation_contract",
        "result": "pass" if ok else "fail",
        "repository": "edithatogo/align",
        "source_commit": git_sha,
        "source_tree": git_tree,
        "source_clean": source_clean,
        "manifest": manifest_info,
        "version_in_changelog": version_in_changelog,
        "missing_artifacts": missing_artifacts,
        "cargo_lock_sha256": sha256_file(repo / "Cargo.lock"),
        "fuzz_cargo_lock_sha256": sha256_file(repo / "fuzz/Cargo.lock"),
        "toolchain": rustc_ver,
        "builder": args.builder_id,
        "artifacts": artifact_hashes,
        "hosted_attestation_verified": False,
        "slsa_level_claimed": None,
        "publish_authorized": False,
    }
    write_json(out / "release-validation.json", report)
    print(json.dumps({"result": report["result"], "source_clean": source_clean, "missing_artifacts": missing_artifacts, "output": str(out / "release-validation.json")}))
    return 0 if ok else 1


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    for name in ("feature-matrix", "inspect-package", "reproducibility-and-rollback"):
        p = sub.add_parser(name)
        p.add_argument("--root", type=Path, required=True)
        p.add_argument("--output-dir", type=Path, required=True)
        if name == "reproducibility-and-rollback":
            p.add_argument("--baseline-archive", type=Path, default=None)
    rc = sub.add_parser("release-contract")
    rc.add_argument("--root", type=Path, required=True)
    rc.add_argument("--output-dir", type=Path, required=True)
    rc.add_argument("--builder-id", default="local")
    rc.add_argument("--artifact", action="append", default=[])
    args = parser.parse_args()
    dispatch = {
        "feature-matrix": cmd_feature_matrix,
        "inspect-package": cmd_inspect_package,
        "reproducibility-and-rollback": cmd_reproducibility_and_rollback,
        "release-contract": cmd_release_contract,
    }
    return dispatch[args.command](args)


if __name__ == "__main__":
    raise SystemExit(main())
