"""Independent controls for the reused collector and Align's bounded plan."""

from __future__ import annotations

from dataclasses import replace
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch


ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("align_verifier", ROOT / "scripts/verify.py")
VERIFY = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(VERIFY)


class VerificationHarnessTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        # This is an explicit provisioning prerequisite, never a skipped suite.
        cls.donor_root = Path(os.environ["ALIGN_DONOR_ROOT"])
        cls.collector = VERIFY.load_collector(cls.donor_root)

    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="align-assurance-test-")
        self.addCleanup(self.temporary.cleanup)
        self.base = Path(self.temporary.name)
        self.root = self.base / "source"
        self.root.mkdir()
        self.output = self.base / "evidence"
        self.output.mkdir()

    def command(self, code, **kwargs):
        return self.collector.Check("example", (sys.executable, "-I", "-B", "-c", code), **kwargs)

    def run_check(self, check):
        return self.collector.run_command(check, self.root, self.output / "command.log")

    def git(self, *args):
        return subprocess.check_output(("git", *args), cwd=self.root, stderr=subprocess.PIPE).decode().strip()

    def init_git(self):
        self.git("init", "-q")
        self.git("config", "user.email", "assurance@example.invalid")
        self.git("config", "user.name", "Assurance fixture")
        (self.root / "sample.txt").write_text("independent fixture\n")
        self.git("add", "sample.txt")
        self.git("commit", "-qm", "Fixture")

    def test_pinned_collector_loads_the_reviewed_source(self):
        self.assertEqual(self.collector.digest(self.donor_root / "tools/verify.py"), VERIFY.DONOR_SHA256)

    def test_changed_producer_is_rejected_before_import(self):
        (self.root / "tools").mkdir()
        shutil.copyfile(self.donor_root / "tools/verify.py", self.root / "tools/verify.py")
        with (self.root / "tools/verify.py").open("a") as stream:
            stream.write("\nraise RuntimeError('must never execute')\n")
        with self.assertRaisesRegex(ValueError, "identity mismatch"):
            VERIFY.load_collector(self.root)

    def test_producer_parent_symlink_is_rejected(self):
        (self.root / "tools").symlink_to(self.donor_root / "tools", target_is_directory=True)
        with self.assertRaisesRegex(ValueError, "symlink"):
            VERIFY.load_collector(self.root)

    def test_empty_plan_is_not_success(self):
        with self.assertRaisesRegex(ValueError, "empty"):
            self.collector.run_checks(self.root, self.output, [])

    def test_dependency_order_must_be_valid(self):
        check = self.command("pass", dependencies=("missing",))
        with self.assertRaises(ValueError):
            self.collector.validate_plan([check])

    def test_nonzero_exit_and_actual_diagnostic_are_retained(self):
        result = self.run_check(self.command("print('independent failure control'); raise SystemExit(7)"))
        self.assertEqual(result["exit_code"], 7)
        self.assertGreaterEqual(result["duration_seconds"], 0)
        self.assertIn("independent failure control", (self.output / "command.log").read_text())

    def test_missing_executable_is_an_explicit_failure(self):
        result = self.run_check(self.collector.Check("absent", (str(self.root / "missing-executable"),)))
        self.assertEqual(result["exit_code"], 127)
        self.assertIn("could not start", result["reason"])

    def test_timeout_is_not_pass_or_retry(self):
        # This child contains only a timing control, not measured Align code.
        # Isolate instrumentation startup and allow a bounded process start.
        with VERIFY.limited_environment():
            result = self.run_check(self.command("import time; print('started', flush=True); time.sleep(10)", timeout_seconds=1))
        self.assertNotEqual(result["exit_code"], 0)
        self.assertIn("time limit", result["reason"])
        self.assertLess(result["duration_seconds"], 3)
        self.assertEqual((self.output / "command.log").read_text().count("started"), 1)

    def test_command_output_is_bounded(self):
        result = self.run_check(self.command("print('z' * 300000)"))
        self.assertEqual(result["exit_code"], 0)
        self.assertTrue(result["log_truncated"])
        self.assertEqual((self.output / "command.log").stat().st_size, self.collector.MAX_LOG_BYTES)

    def test_failed_dependency_prevents_the_dependent_command(self):
        marker = self.root / "must-not-exist"
        checks = [self.command("raise SystemExit(4)"),
                  self.collector.Check("dependent", (sys.executable, "-c", "open('must-not-exist','w').close()"),
                                       dependencies=("example",))]
        records, commands, _ = self.collector.run_checks(self.root, self.output, checks)
        self.assertEqual([row["result"] for row in records], ["fail", "skip"])
        self.assertIsNone(commands[1]["exit_code"])
        self.assertFalse(marker.exists())

    def test_zero_exit_without_required_output_is_failure(self):
        records, _, _ = self.collector.run_checks(self.root, self.output, [self.command("pass", outputs=("absent.json",))])
        self.assertEqual(records[0]["result"], "fail")
        self.assertIn("evidence is missing", records[0]["reason"])

    def test_required_missing_input_is_not_executed(self):
        records, commands, _ = self.collector.run_checks(self.root, self.output, [self.command("raise SystemExit(9)", inputs=("absent",))])
        self.assertEqual(records[0]["result"], "fail")
        self.assertIsNone(commands[0]["exit_code"])

    def test_evidence_inside_checkout_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "outside"):
            self.collector.new_output_directory(self.root, self.root / "evidence")

    def test_existing_evidence_directory_is_not_overwritten(self):
        with self.assertRaises(FileExistsError):
            self.collector.new_output_directory(self.root, self.output)

    def test_evidence_symlink_is_rejected(self):
        link = self.base / "link"
        link.symlink_to(self.output, target_is_directory=True)
        with self.assertRaisesRegex(ValueError, "symlink"):
            self.collector.new_output_directory(self.root, link / "new")

    def run_test_fixture(self, body):
        (self.root / "tests").mkdir()
        (self.root / "tests/test_control.py").write_text(body)
        return self.run_check(self.collector.Check("fixture", (sys.executable, "-I", "-B", "-c", self.collector.TEST_RUNNER,
                                                               str(self.root), "test_control.py")))

    def test_zero_collected_cases_cannot_pass(self):
        result = self.run_test_fixture("# no tests\n")
        self.assertNotEqual(result["exit_code"], 0)
        self.assertIn("contains no checks", (self.output / "command.log").read_text())

    def test_skipped_case_cannot_qualify_a_required_suite(self):
        result = self.run_test_fixture("import unittest\nclass Fixture(unittest.TestCase):\n @unittest.skip('control')\n def test_case(self): pass\n")
        self.assertNotEqual(result["exit_code"], 0)
        self.assertIn("1 skipped", (self.output / "command.log").read_text())

    def test_expected_failure_cannot_qualify_a_required_suite(self):
        result = self.run_test_fixture("import unittest\nclass Fixture(unittest.TestCase):\n @unittest.expectedFailure\n def test_case(self): self.fail('control')\n")
        self.assertNotEqual(result["exit_code"], 0)
        self.assertIn("1 expected failures", (self.output / "command.log").read_text())

    def test_real_positive_suite_is_collected(self):
        result = self.run_test_fixture("import unittest\nclass Fixture(unittest.TestCase):\n def test_case(self): self.assertEqual(3 * 7, 21)\n")
        self.assertEqual(result["exit_code"], 0)
        self.assertIn("Ran 1 test", (self.output / "command.log").read_text())

    def test_source_digest_changes_for_tracked_and_untracked_content(self):
        self.init_git()
        first = self.collector.source_identity(self.root)
        self.assertFalse(first["dirty"])
        (self.root / "sample.txt").write_text("changed\n")
        second = self.collector.source_identity(self.root)
        self.assertTrue(second["dirty"])
        self.assertNotEqual(first["working_files_sha256"], second["working_files_sha256"])
        (self.root / "new.txt").write_text("new input\n")
        third = self.collector.source_identity(self.root)
        self.assertEqual(third["untracked_paths"], 1)
        self.assertNotEqual(second["working_files_sha256"], third["working_files_sha256"])
        self.assertEqual(first["revision"], third["revision"])

    def test_child_does_not_inherit_credential_variables(self):
        with patch.dict(os.environ, {"ALIGN_TEST_SECRET": "synthetic-sensitive-value"}):
            with VERIFY.limited_environment():
                result = self.run_check(self.command("import os; assert 'ALIGN_TEST_SECRET' not in os.environ"))
            self.assertEqual(os.environ["ALIGN_TEST_SECRET"], "synthetic-sensitive-value")
        self.assertEqual(result["exit_code"], 0)

    def test_native_plan_has_required_inventory_and_no_bootstrap_exemption(self):
        self.init_git()
        (self.root / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "1.100.1"\n')
        checks = VERIFY.build_plan(self.collector, self.root, self.output, self.base / "standards",
                                   self.donor_root, "pr", VERIFY.SEED, None, None)
        self.collector.validate_plan(checks)
        by_name = {check.name: check for check in checks}
        self.assertFalse(any("bootstrap" in name for name in by_name))
        self.assertEqual(set(by_name["native/suite-list-all"].inputs),
                         {"tests/" + name + ".rs" for name in VERIFY.NATIVE_EVIDENCE.REQUIRED_SUITES})
        self.assertIn("coverage/normalize", by_name)
        self.assertIn("--no-default-features", by_name["native/tests-minimal"].command)
        self.assertNotIn("LD_LIBRARY_PATH", dict(by_name["privacy/source"].environment))
        self.assertEqual(by_name["python/toolchain"].command[-1], "3.15.3")
        fuzz_policy = by_name["dependency/fuzz-policy"].command
        self.assertLess(fuzz_policy.index("--config"), fuzz_policy.index("check"))
        self.assertIn("--all-features", fuzz_policy)
        self.assertIn("--locked", fuzz_policy)
        self.assertNotIn("--exclude-unpublished", fuzz_policy)
        self.assertIn("supply-chain/fuzz-lock-inventory", by_name)
        # The report readers bind the exact bounded log produced by this pin.
        for producer, reader in (("native/suite-list-all", "native/suite-inventory-all"),
                                 ("native/suite-list-minimal", "native/suite-inventory-minimal"),
                                 ("native/tests-all", "native/results-all"),
                                 ("native/tests-minimal", "native/results-minimal"),
                                 ("reference/bridge", "reference/bridge-results"),
                                 ("coverage/rust", "coverage/rust-tests")):
            index = next(index for index, check in enumerate(checks) if check.name == producer)
            expected = str(self.output / (f"{index:02d}-" + producer.replace("/", "-") + ".log"))
            self.assertIn(expected, by_name[reader].command)
            if reader in ("native/results-all", "native/results-minimal", "coverage/rust-tests"):
                feature = "minimal" if reader.endswith("minimal") else "all"
                self.assertEqual(by_name[reader].dependencies, (producer, "native/suite-inventory-" + feature))
                command = by_name[reader].command
                self.assertEqual(command[command.index("--inventory") + 1],
                                 str(self.output / f"native-suite-inventory-{feature}.json"))
            else:
                self.assertEqual(by_name[reader].dependencies, (producer,))

    def test_isolated_python_drops_foreign_runtime_library(self):
        with patch.dict(os.environ, {"LD_LIBRARY_PATH": "/different-python/lib"}):
            with VERIFY.limited_environment():
                self.assertNotIn("LD_LIBRARY_PATH", os.environ)
                result = self.run_check(self.command(
                    "import _posixsubprocess, os, sqlite3, ssl, subprocess, sys; "
                    "assert 'LD_LIBRARY_PATH' not in os.environ; print(sys.version)"))
        self.assertEqual(result["exit_code"], 0)

    def test_deep_semantic_comparison_binds_native_log_and_qualified_controls(self):
        self.init_git()
        (self.root / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "1.100.1"\n')
        interpreter = str(self.base / "semantic-python/bin/python")
        checks = VERIFY.build_plan(self.collector, self.root, self.output, self.base / "standards",
                                   self.donor_root, "deep", VERIFY.SEED, None, None,
                                   semantic_python=interpreter)
        self.collector.validate_plan(checks)
        by_name = {check.name: check for check in checks}
        toolchain = by_name["semantic/toolchain"]
        controls = by_name["semantic/reference-controls"]
        validation = by_name["semantic/reference-controls-results"]
        comparison = by_name["semantic/differential"]
        self.assertEqual(toolchain.command[:3], (interpreter, "-I", "-B"))
        self.assertEqual(toolchain.command[-1], "3.15.1")
        self.assertEqual(controls.command[:3], (interpreter, "-I", "-B"))
        self.assertIn(self.collector.TEST_RUNNER, controls.command)
        self.assertEqual(controls.command[-1], "semantic_reference_controls.py")
        self.assertEqual(controls.dependencies, ("semantic/toolchain",))
        self.assertEqual(validation.dependencies, ("semantic/reference-controls",))
        self.assertIn("python-tests", validation.command)
        self.assertEqual(comparison.command[:3], (interpreter, "-I", "-B"))
        self.assertEqual(comparison.dependencies,
                         ("native/results-all", "semantic/reference-controls-results"))
        self.assertNotIn("--python-only", comparison.command)
        self.assertEqual(comparison.outputs, ("semantic-differential.json",))
        self.assertEqual(validation.outputs, ("semantic-reference-controls-results.json",))
        for producer, consumer, option in (
            ("native/tests-all", comparison, "--native-log"),
            ("semantic/reference-controls", validation, "--input"),
        ):
            index = next(i for i, check in enumerate(checks) if check.name == producer)
            expected = str(self.output / (f"{index:02d}-" + producer.replace("/", "-") + ".log"))
            self.assertEqual(consumer.command[consumer.command.index(option) + 1], expected)
        self.assertEqual(
            comparison.command[comparison.command.index("--native-inventory") + 1],
            str(self.output / "native-suite-inventory-all.json"),
        )
        required_inputs = {
            "tests/semantic_differential.py", "tests/semantic_reference_controls.py",
            "tests/requirements-semantic-reference.lock", "scripts/native_assurance.py",
            "tests/semantic_validation.rs", "tests/support/mod.rs", "src/interchange.rs",
            "tests/fixtures/interchange/valid.ttl",
            "tests/fixtures/interchange/differential/cases.json",
            "tests/fixtures/interchange/differential/documentary-shapes.ttl",
            "tests/fixtures/interchange/differential/projection.ttl",
        }
        for check in (controls, comparison):
            self.assertEqual(set(check.inputs), required_inputs)
            self.assertNotIn("LD_LIBRARY_PATH", dict(check.environment))
        self.assertEqual(sum(check.name == "native/tests-all" for check in checks), 1)
        self.assertFalse(any(check.command[0] == "cargo" for check in checks
                             if check.name.startswith("semantic/")))

    def test_missing_semantic_runtime_and_fixture_are_required_failures(self):
        self.init_git()
        (self.root / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "1.100.1"\n')
        # Existing callers need not pass the new argument; deep still requires it.
        checks = VERIFY.build_plan(self.collector, self.root, self.output, self.base / "standards",
                                   self.donor_root, "deep", VERIFY.SEED, None, None)
        by_name = {check.name: check for check in checks}
        runtime = by_name["semantic/toolchain"]
        self.assertEqual(runtime.command[0], "align-unprovisioned-semantic-python")
        result = self.run_check(runtime)
        self.assertEqual(result["exit_code"], 127)
        self.assertIn("command could not start", result["reason"])

        controls = by_name["semantic/reference-controls"]
        missing = "tests/fixtures/interchange/differential/cases.json"
        for relative in controls.inputs:
            if relative != missing:
                destination = self.root / relative
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / relative, destination)
        # Isolate the actual declared-input gate; no toolchain or Rust command runs.
        runner = Mock(side_effect=AssertionError("missing fixture must prevent execution"))
        records, commands, _ = self.collector.run_checks(
            self.root, self.output, [replace(controls, dependencies=())], runner=runner)
        runner.assert_not_called()
        self.assertEqual(records[0]["result"], "fail")
        self.assertIn("required source file is missing", records[0]["reason"])
        self.assertIsNone(commands[0]["exit_code"])

    def test_source_inventory_retains_exact_names_and_content_digests(self):
        self.init_git()
        inventory = VERIFY.source_inventory(self.collector, self.root)
        self.assertEqual(inventory, [{"path": "sample.txt", "kind": "file",
                                     "sha256": self.collector.digest(self.root / "sample.txt")}])

    def test_full_selection_keeps_minimum_suites_even_when_missing(self):
        checks = VERIFY.build_plan(self.collector, self.root, self.output, self.base / "standards",
                                   self.donor_root, "control", VERIFY.SEED, None, None)
        names = {row.name for row in checks}
        self.assertTrue({"python/" + Path(name).stem for name in VERIFY.MINIMUM_SUITES} <= names)
        self.assertTrue(all(row.environment for row in checks))

    def test_new_suite_is_included_without_selection_rules(self):
        (self.root / "tests").mkdir()
        (self.root / "tests/test_new_surface.py").write_text("# discovery only\n")
        checks = VERIFY.build_plan(self.collector, self.root, self.output, self.base / "standards",
                                   self.donor_root, "control", VERIFY.SEED, None, None)
        self.assertIn("python/test_new_surface", {row.name for row in checks})

    def test_current_readiness_does_not_treat_harness_as_domain_acceptance(self):
        conductor = self.root / "conductor"
        track = conductor / "tracks/A16-deterministic-assurance"
        track.mkdir(parents=True)
        (conductor / "dependencies.json").write_text(json.dumps({"milestones": [
            {"id": "A02", "status": "planned", "requires": []},
            {"id": "A03", "status": "planned", "requires": ["A02"]},
            {"id": "A16", "status": "in_progress", "requires": ["A02", "A03"]},
        ]}))
        (track / "plan.md").write_text("- [ ] **A16.02 — Domain fixtures.**\n")
        report = VERIFY.track_readiness(self.root)
        self.assertEqual(report["status"], "blocked")
        self.assertIn("A02", report["unreceived_prerequisites"])
        self.assertIn("A03", report["unreceived_prerequisites"])

    def test_archived_complete_a16_reports_recorded_complete(self):
        conductor = self.root / "conductor"
        track = conductor / "archive/A16-deterministic-assurance"
        track.mkdir(parents=True)
        (conductor / "dependencies.json").write_text(json.dumps({"milestones": [
            {"id": "A02", "status": "complete", "requires": []},
            {"id": "A03", "status": "complete", "requires": ["A02"]},
            {"id": "A16", "status": "complete", "requires": ["A02", "A03"]},
        ]}))
        (track / "plan.md").write_text("- [x] **A16.09 — Receive and reconcile the owned scope.**\n")
        report = VERIFY.track_readiness(self.root)
        self.assertEqual(report["status"], "recorded_complete")
        self.assertEqual(report["unreceived_prerequisites"], [])
        self.assertEqual(report["unfulfilled_tasks"], [])

    def test_malformed_readiness_shapes_are_explicit_validation_failures(self):
        conductor = self.root / "conductor"
        conductor.mkdir()
        for value in ([], None, {}, {"milestones": []}, {"milestones": [None]},
                      {"milestones": [{"id": "A16", "status": "planned", "requires": None}]}):
            with self.subTest(value=value):
                (conductor / "dependencies.json").write_text(json.dumps(value))
                with self.assertRaises(ValueError):
                    VERIFY.track_readiness(self.root)

    def test_missing_lock_preserves_a_failed_receipt_and_source_identity(self):
        self.init_git()
        receipt, validation = VERIFY.verify(self.collector, self.root, self.output,
                                             self.base / "missing-standards", self.donor_root,
                                             "control", VERIFY.SEED)
        self.assertEqual(receipt["result"], "fail")
        self.assertEqual(receipt["revision"], self.git("rev-parse", "HEAD"))
        self.assertFalse(validation["valid"])
        self.assertEqual(json.loads((self.output / "verification.json").read_text()), receipt)
        self.assertTrue((self.output / "source-inventory.json").is_file())
        self.assertTrue((self.output / "receipt-validation.json").is_file())
        self.assertIn("harness/prerequisite", {row["name"] for row in receipt["checks"]})

    def test_malformed_lock_preserves_failure_instead_of_raising_again(self):
        self.init_git()
        (self.root / "conductor").mkdir()
        (self.root / "conductor/standards-lock.json").write_text("not JSON")
        self.git("add", "conductor/standards-lock.json")
        self.git("commit", "-qm", "Invalid-lock fixture")
        receipt, validation = VERIFY.verify(self.collector, self.root, self.output,
                                             self.base / "missing-standards", self.donor_root,
                                             "control", VERIFY.SEED)
        self.assertEqual(receipt["result"], "fail")
        self.assertFalse(validation["valid"])
        manifest = json.loads((self.output / "manifest.json").read_text())
        self.assertIsNone(manifest["standards_revision"])
        self.assertEqual(manifest["commands"], [])

    def test_wrong_json_shapes_preserve_failure_receipts(self):
        self.init_git()
        (self.root / "conductor").mkdir()
        valid = {"schema_version": 1, "repository": "edithatogo/repository-standards",
                 "revision": "1" * 40, "source_manifest": "conductor/standards-source.sha256"}
        cases = [[], None, True, 4, "text", {},
                 {**valid, "source_manifest": []}, {**valid, "source_manifest": {}},
                 {**valid, "revision": None}, {**valid, "schema_version": True},
                 {**valid, "source_manifest": False},
                 {**valid, "source_manifest": "../outside.sha256"}]
        for index, value in enumerate(cases):
            with self.subTest(value=value):
                (self.root / "conductor/standards-lock.json").write_text(json.dumps(value))
                self.git("add", "conductor/standards-lock.json")
                self.git("commit", "-qm", "Wrong-shape fixture " + str(index))
                output = self.output / str(index)
                output.mkdir()
                receipt, validation = VERIFY.verify(self.collector, self.root, output,
                                                     self.base / "missing-standards", self.donor_root,
                                                     "control", VERIFY.SEED)
                self.assertEqual(receipt["result"], "fail")
                self.assertFalse(validation["valid"])
                self.assertTrue((output / "manifest.json").is_file())
                self.assertEqual(json.loads((output / "verification.json").read_text()), receipt)

    def test_real_collector_and_canonical_validator_preserve_all_outcomes(self):
        """Only command selection is a fixture; execution and validation are real."""
        standards = Path(os.environ["ALIGN_STANDARDS_ROOT"])
        self.init_git()
        track = self.root / "conductor/tracks/A16-deterministic-assurance"
        track.mkdir(parents=True)
        actual_lock = VERIFY.read_standards_lock(ROOT)
        (self.root / "conductor/standards-lock.json").write_text(json.dumps({
            "schema_version": 1, "repository": "edithatogo/repository-standards",
            "revision": actual_lock["revision"],
            "source_manifest": "conductor/standards-source.sha256",
        }))
        actual_pins = VERIFY.PLAN_CONTRACTS.source_pins(ROOT, actual_lock)
        (self.root / "conductor/standards-source.sha256").write_text(
            "".join(digest + "  " + name + "\n" for name, digest in sorted(actual_pins.items())))
        (self.root / "conductor/dependencies.json").write_text(json.dumps({"milestones": [
            {"id": "A02", "status": "planned", "requires": []},
            {"id": "A16", "status": "in_progress", "requires": ["A02"]},
        ]}))
        (track / "plan.md").write_text("- [ ] **A16.02 — Domain fixtures.**\n")
        self.git("add", "conductor")
        self.git("commit", "-qm", "Collector control inputs")
        for name, exit_code, require_a16 in (("pass", 0, False), ("fail", 7, False), ("partial", 0, True)):
            with self.subTest(outcome=name):
                output = self.output / name
                output.mkdir()
                check = self.command("print('bounded public control'); raise SystemExit(" + str(exit_code) + ")")
                with patch.object(VERIFY, "build_plan", return_value=[check]):
                    receipt, validation = VERIFY.verify(self.collector, self.root, output, standards,
                                                         self.donor_root, "control", VERIFY.SEED, require_a16)
                self.assertEqual(receipt["result"], name)
                self.assertTrue(validation["valid"], validation)
                self.assertEqual(validation["observed"]["result"], name)
                manifest = json.loads((output / "manifest.json").read_text())
                self.assertEqual(manifest["commands"][0]["exit_code"], exit_code)
                self.assertEqual(manifest["source_before"], manifest["source_after"])
                for artifact in receipt["artifacts"]:
                    self.assertEqual(artifact["sha256"], self.collector.digest(output / artifact["path"]))
        required_privacy = (
            "scripts/privacy_guard.py", "scripts/privacy_scan.py", "scripts/secrets_scan.py",
            "privacy/gitleaks.toml", "privacy/reviewed-findings.json", "privacy/reviewed-privacy-findings.json",
        )
        for index, missing in enumerate(required_privacy):
            with self.subTest(missing_privacy_pin=missing):
                incomplete = {name: digest for name, digest in actual_pins.items() if name != missing}
                (self.root / "conductor/standards-source.sha256").write_text(
                    "".join(digest + "  " + name + "\n" for name, digest in sorted(incomplete.items())))
                self.git("add", "conductor/standards-source.sha256")
                self.git("commit", "-qm", "Missing privacy producer pin fixture " + str(index))
                output = self.output / ("missing-privacy-" + str(index))
                output.mkdir()
                with patch.object(VERIFY, "build_plan") as selected:
                    receipt, validation = VERIFY.verify(self.collector, self.root, output, standards,
                                                         self.donor_root, "pr", VERIFY.SEED)
                    selected.assert_not_called()
                self.assertEqual(receipt["result"], "fail")
                self.assertTrue(validation["valid"])
                self.assertTrue(any("required canonical source closure" in row.get("reason", "")
                                    for row in receipt["checks"]))


if __name__ == "__main__":
    unittest.main()
