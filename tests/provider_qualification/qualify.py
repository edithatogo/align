#!/usr/bin/env python3
"""Prepare or execute only the pinned CiteWeft receiving experiment.

Dependency provisioning is a separate operator command. Execution reuses the
existing pinned collector and never fetches sources or installs dependencies.
"""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import shutil
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[2]
PROVIDER = "dfd4ab466ae21f8d6a5091487823737fe1f1aac5"
FIXTURE = ROOT / "tests/fixtures/ingestion/citeweft"
DRIVER = ROOT / "tests/provider_qualification/citeweft.rs"
CASES = {
    "native_reference_spans_validate_as_partial_align_sidecar",
    "utf8_and_crlf_offsets_remain_bound_to_original_bytes",
    "partial_loss_and_source_rights_are_not_hidden",
    "unsupported_format_and_bounded_input_fail_visibly",
    "native_abstention_and_diagnostics_remain_supplier_claims",
}
ARTIFACTS = (
    "provider-report.json", "align-sidecar.json", "source-registration.json",
    "unknown-callout-report.json", "malformed-callout-report.json",
)


def git_blob(data: bytes) -> str:
    return hashlib.sha1(b"blob " + str(len(data)).encode() + b"\0" + data,
                        usedforsecurity=False).hexdigest()


def harness_manifest() -> str:
    package = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["name"]
    return (
        '[package]\nname = "align-citeweft-qualification"\nversion = "0.0.0"\n'
        'edition = "2024"\npublish = false\n\n[workspace]\n\n[lib]\npath = '
        + json.dumps(str(DRIVER))
        + '\n\n[dependencies]\nalign = { package = ' + json.dumps(package)
        + ', path = ' + json.dumps(str(ROOT)) + ', default-features = false }\n'
        + 'citeweft = { git = "https://github.com/edithatogo/citeweft.git", rev = "'
        + PROVIDER + '" }\nserde = "=1.0.230"\nserde_json = "=1.0.157"\n'
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("prepare", "execute"))
    parser.add_argument("--donor-root", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path)
    args = parser.parse_args()
    spec = importlib.util.spec_from_file_location("align_provider_plan", ROOT / "scripts/verify.py")
    adapter = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(adapter)
    collector = adapter.load_collector(args.donor_root.absolute())
    provenance = json.loads((FIXTURE / "provenance.json").read_text())
    if provenance["supplier"]["revision"] != PROVIDER:
        raise ValueError("provider identity differs from the qualified callable")
    for name, expected in (
        ("basic.txt", provenance["fixture"]["git_blob"]),
        ("LICENSE-MIT.txt", provenance["fixture"]["license_blob"]),
    ):
        if git_blob((FIXTURE / name).read_bytes()) != expected:
            raise ValueError("fixture or licence bytes differ from the observed upstream blob")
    identity = collector.source_identity(ROOT)
    manifest = harness_manifest()
    if args.mode == "prepare":
        output = collector.new_output_directory(ROOT, args.output)
        (output / "Cargo.toml").write_text(manifest)
        shutil.copyfile(ROOT / "Cargo.lock", output / "Cargo.lock")
        collector.write_json(output / "preparation.json", {
            "source": identity, "supplier": provenance["supplier"],
            "fixture": provenance["fixture"], "manifest_sha256": collector.digest(output / "Cargo.toml"),
            "network_provisioning_performed": False,
        })
        print(json.dumps({"prepared": str(output), "execution": "not_run"}))
        return 0
    output = collector.no_symlink_components(args.output.absolute())
    if output.is_relative_to(ROOT) or not output.is_dir():
        raise ValueError("prepared evidence must remain outside the source checkout")
    prepared = json.loads((output / "preparation.json").read_text())
    if prepared["source"] != identity or (output / "Cargo.toml").read_text() != manifest:
        raise ValueError("source or harness changed after preparation")
    if not args.target_dir:
        raise ValueError("an explicit external Cargo target directory is required")
    target = collector.no_symlink_components(args.target_dir.absolute())
    if target.is_relative_to(ROOT):
        raise ValueError("Cargo output must remain outside the source checkout")
    execution = collector.new_output_directory(ROOT, output / "execution")
    command = (
        "cargo", "test", "--manifest-path", str(output / "Cargo.toml"),
        "--locked", "--offline", "--lib", "--", "--test-threads=1", "--nocapture",
    )
    environment = (
        ("RUSTUP_TOOLCHAIN", "1.100.1"), ("CARGO_TARGET_DIR", str(target)),
        ("CARGO_BUILD_JOBS", "1"), ("CARGO_PROFILE_DEV_DEBUG", "0"),
        ("CARGO_PROFILE_TEST_DEBUG", "0"), ("CARGO_INCREMENTAL", "0"),
        ("CARGO_NET_OFFLINE", "true"), ("ALIGN_PROVIDER_OUTPUT", str(execution)),
    )
    check = collector.Check(
        "citeweft-reference-contract", command,
        dependencies=("provider-cargo",),
        inputs=("tests/provider_qualification/citeweft.rs",
                "tests/fixtures/ingestion/citeweft/basic.txt"),
        outputs=ARTIFACTS, environment=environment, timeout_seconds=300,
    )
    with adapter.limited_environment():
        records, commands, artifacts = collector.run_checks(ROOT, execution, [
            collector.Check("provider-rustc", ("rustc", "--version", "--verbose"),
                            environment=environment, timeout_seconds=15),
            collector.Check("provider-cargo", ("cargo", "--version"),
                            dependencies=("provider-rustc",), environment=environment,
                            timeout_seconds=15),
            check,
        ])
    compiler = (execution / "00-provider-rustc.log").read_text(errors="replace")
    log = execution / "02-citeweft-reference-contract.log"
    text = log.read_text(errors="replace") if log.is_file() else ""
    observed = re.findall(r"^test ([a-z0-9_]+) \.\.\. ok$", text, re.MULTILINE)
    summary = "test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;"
    passed = (all(item["result"] == "pass" for item in records)
              and compiler.startswith("rustc 1.100.1 ")
              and len(observed) == 5 and set(observed) == CASES and summary in text
              and not any(item.get("log_truncated") for item in commands))
    collector.write_json(execution / "qualification.json", {
        "schema_version": "align.provider-qualification-result.v1",
        "source": identity, "supplier": provenance["supplier"], "fixture": provenance["fixture"],
        "status": "passed" if passed else "failed", "executed_cases": observed,
        "manifest_sha256": collector.digest(output / "Cargo.toml"),
        "lock_sha256": collector.digest(output / "Cargo.lock"),
        "collector_revision": adapter.DONOR_REVISION, "collector_sha256": adapter.DONOR_SHA256,
        "python": sys.version, "commands": commands, "checks": records,
        "artifact_sha256": {name: collector.digest(execution / name) for name in artifacts},
        "scope": "synthetic native callable and exact-byte sidecar compatibility only",
        "supported_feature_admission": False, "scientific_acceptance": False,
        "source_rights_approval": False,
    })
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
