"""Unit tests for scripts/package_assurance.py."""

from __future__ import annotations

import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("align_package_assurance", ROOT / "scripts/package_assurance.py")
MOD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MOD)


class PackageAssuranceTests(unittest.TestCase):
    def test_allowlist_accepts_declared_entries_and_citation(self):
        res = MOD.validate_package_allowlist([
            "Cargo.toml",
            "Cargo.lock",
            "Cargo.toml.orig",
            ".cargo_vcs_info.json",
            "LICENSE",
            "README.md",
            "CHANGELOG.md",
            "CITATION.cff",
            "src/lib.rs",
            "tests/contracts.rs",
            "examples/documentary_map.rs",
            "benches/recompute.rs",
            "docs/compatibility.md",
            "third-party/manifest.json",
        ])
        self.assertEqual(res["count"], 14)

    def test_allowlist_rejects_forbidden_and_undeclared_paths(self):
        for bad in (
            [".github/workflows/ci.yml"],
            ["conductor/requirements.md"],
            ["fuzz/Cargo.toml"],
            ["target/debug/align"],
            ["scripts/verify.py"],
            ["../outside.txt"],
            ["src/.env"],
        ):
            with self.subTest(bad=bad):
                with self.assertRaises(ValueError):
                    MOD.validate_package_allowlist(bad)

    def test_manifest_validation_rejects_publish_true_and_unpinned_evidence_gate(self):
        valid = {
            "package": {"name": "align-frame", "version": "0.1.0", "license": "Apache-2.0", "publish": False},
            "dependencies": {
                "evidence-gate": {
                    "git": "https://github.com/edithatogo/repository-standards.git",
                    "rev": "15ec5996e45710bc0d22649b492fb1f7870cff93",
                }
            },
        }
        info = MOD.validate_manifest(valid)
        self.assertFalse(info["publish"])

        bad_publish = {**valid, "package": {**valid["package"], "publish": True}}
        with self.assertRaises(ValueError):
            MOD.validate_manifest(bad_publish)

        bad_name = {**valid, "package": {**valid["package"], "name": "align"}}
        with self.assertRaises(ValueError):
            MOD.validate_manifest(bad_name)

        bad_rev = {**valid, "dependencies": {"evidence-gate": {"git": "https://github.com/edithatogo/repository-standards.git", "rev": "main"}}}
        with self.assertRaises(ValueError):
            MOD.validate_manifest(bad_rev)

        vendored = {**valid, "dependencies": {"evidence-gate": {**valid["dependencies"]["evidence-gate"], "path": "../vendor/evidence-gate"}}}
        with self.assertRaises(ValueError):
            MOD.validate_manifest(vendored)

    def test_normalized_source_archive_is_deterministic_and_extracts_unchanged(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            repo = base / "repo"
            (repo / "src").mkdir(parents=True)
            (repo / "Cargo.toml").write_text('[package]\nname = "align-frame"\n', encoding="utf-8")
            (repo / "src/lib.rs").write_text("pub fn ok() -> bool { true }\n", encoding="utf-8")
            entries = ["src/lib.rs", "Cargo.toml", "Cargo.toml.orig", ".cargo_vcs_info.json"]
            a1 = MOD.build_normalized_source_archive(repo, entries, base / "a.tar.gz")
            a2 = MOD.build_normalized_source_archive(repo, list(reversed(entries)), base / "b.tar.gz")
            self.assertEqual(a1["sha256"], a2["sha256"])
            self.assertEqual(a1["entry_count"], 2)
            extracted = MOD.extract_archive(base / "a.tar.gz", base / "out")
            self.assertEqual((extracted / "src/lib.rs").read_text(encoding="utf-8"), "pub fn ok() -> bool { true }\n")
            d1 = MOD.tree_digest(extracted)
            d2 = MOD.tree_digest(extracted)
            self.assertEqual(d1, d2)

    def test_external_output_guard_rejects_inside_repo_and_existing_dir(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            repo = base / "repo"
            repo.mkdir()
            with self.assertRaises(ValueError):
                MOD.ensure_external_output(repo, repo / "inside")
            existing = base / "existing"
            existing.mkdir()
            with self.assertRaises(FileExistsError):
                MOD.ensure_external_output(repo, existing)

    def test_run_cmd_retains_partial_output_on_timeout(self):
        with tempfile.TemporaryDirectory() as tmp:
            res = MOD.run_cmd(
                [sys.executable, "-c", "import sys, time; print('partial-out', flush=True); print('partial-err', file=sys.stderr, flush=True); time.sleep(5)"],
                Path(tmp),
                {},
                timeout=1,
            )
            self.assertTrue(res["timed_out"])
            self.assertIsNone(res["exit_code"])
            self.assertIn("partial-out", res["stdout"])
            self.assertIn("partial-err", res["stderr"])

    def test_release_contract_rejects_missing_explicit_artifact(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            out = base / "out"
            args = type("Args", (), {
                "root": ROOT,
                "output_dir": out,
                "builder_id": "test",
                "artifact": [str(base / "does-not-exist.json")],
            })()
            rc = MOD.cmd_release_contract(args)
            self.assertEqual(rc, 1)
            report = json.loads((out / "release-validation.json").read_text(encoding="utf-8"))
            self.assertEqual(report["result"], "fail")
            self.assertEqual(report["missing_artifacts"], [str(base / "does-not-exist.json")])

    def test_release_contract_rejects_dirty_source_checkout(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            repo = base / "repo"
            repo.mkdir()
            (repo / "Cargo.toml").write_text(
                '[package]\nname = "align-frame"\nversion = "0.1.0"\nlicense = "Apache-2.0"\npublish = false\n'
                '[dependencies]\nevidence-gate = { git = "https://github.com/edithatogo/repository-standards.git", rev = "15ec5996e45710bc0d22649b492fb1f7870cff93" }\n',
                encoding="utf-8",
            )
            (repo / "Cargo.lock").write_text("# lock\n", encoding="utf-8")
            (repo / "fuzz").mkdir()
            (repo / "fuzz/Cargo.lock").write_text("# fuzz lock\n", encoding="utf-8")
            (repo / "CHANGELOG.md").write_text("## Unreleased — 0.1.0 engineering candidate\n", encoding="utf-8")
            subprocess.check_call(["git", "init", "-q"], cwd=repo)
            subprocess.check_call(["git", "config", "user.name", "Test"], cwd=repo)
            subprocess.check_call(["git", "config", "user.email", "test@example.invalid"], cwd=repo)
            subprocess.check_call(["git", "add", "."], cwd=repo)
            subprocess.check_call(["git", "commit", "-qm", "init"], cwd=repo)
            (repo / "Cargo.lock").write_text("# dirty lock\n", encoding="utf-8")
            out = base / "out"
            args = type("Args", (), {
                "root": repo,
                "output_dir": out,
                "builder_id": "test",
                "artifact": [],
            })()
            rc = MOD.cmd_release_contract(args)
            self.assertEqual(rc, 1)
            report = json.loads((out / "release-validation.json").read_text(encoding="utf-8"))
            self.assertEqual(report["result"], "fail")
            self.assertFalse(report["source_clean"])


if __name__ == "__main__":
    unittest.main()
