"""Independent nonempty-suite and coverage controls for the native adapter."""

from contextlib import redirect_stderr, redirect_stdout
import importlib.util
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch


SPEC = importlib.util.spec_from_file_location("native_assurance", Path(__file__).resolve().parents[1] / "scripts/native_assurance.py")
NATIVE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(NATIVE)
SUITES = (
    "contracts", "bridge_contracts", "evidence_contracts", "disposition_contracts",
    "evidence_retraction", "graph_contracts", "coverage_contracts", "parity", "consumer_contracts",
    "reference_contracts", "ingestion_contracts", "retrieval_contracts", "interchange_contracts",
    "semantic_validation", "evaluation_contracts", "model_contracts", "composition_contracts",
    "formal_contracts", "lineage_contracts", "incremental_parity", "property_contracts",
    "compatibility_contracts", "resource_contracts", "platform_contracts", "recovery_contracts", "logging_contracts",
)
EXPECTED_INVENTORY = {"suites": dict.fromkeys(SUITES, 2), "tests": len(SUITES) * 2, "feature_set": "all",
                      "platform": "linux", "architecture": "x86_64"}
MINIMAL_INVENTORY = {"suites": {name: 0 if name == "bridge_contracts" else 2 for name in SUITES},
                     "tests": len(SUITES) * 2 - 2, "feature_set": "minimal",
                     "platform": "linux", "architecture": "x86_64"}


def inventory(suites=SUITES, count=2, counts=None):
    counts = counts or {}
    return "\n".join(f"Running tests/{name}.rs (target/{name})\n{counts.get(name, count)} tests, 0 benchmarks" for name in suites)


def results(*, empty=None, suffix="", counts=None, target=("linux", "x86_64"), unsupported=False):
    counts = counts or {}
    return "\n".join(
        f"Running tests/{name}.rs (target/{name})\n"
        + (f"ALIGN_EXECUTED_TARGET os={target[0]} arch={target[1]}\n"
           if name == "platform_contracts" and target is not None else "")
        + ("test optional_process_bridge_reports_unsupported_on_non_unix_targets ... ok\n"
           if name == "platform_contracts" and unsupported else "")
        + f"test result: ok. {0 if name == empty else counts.get(name, 2)} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;"
        for name in SUITES
    ) + suffix


class NativeAssuranceTests(unittest.TestCase):
    def test_named_contract_inventory_cannot_shrink_or_become_empty(self):
        self.assertEqual(set(NATIVE.REQUIRED_SUITES), set(SUITES))
        self.assertEqual(NATIVE.rust_inventory(inventory())["tests"], len(SUITES) * 2)
        for content in ("", inventory(SUITES[:-1]), inventory(count=0), inventory() + "\n" + inventory(("parity",))):
            with self.subTest(content=content), self.assertRaises(ValueError):
                NATIVE.rust_inventory(content)

    def test_all_feature_results_require_execution_without_ignores(self):
        empty_unit_and_doc = (
            "\nRunning unittests src/lib.rs (target/align)\n"
            "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n"
            "Doc-tests align\n"
            "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n"
        )
        observed = NATIVE.rust_results(results(suffix=empty_unit_and_doc), EXPECTED_INVENTORY)
        self.assertEqual(observed["passed"], len(SUITES) * 2)
        self.assertEqual(observed["filtered"], 0)
        for content in ("", results(empty="contracts"), results().replace("0 failed", "1 failed", 1),
                        results().replace("0 ignored", "1 ignored", 1),
                        results().replace("0 filtered out", "1 filtered out", 1),
                        results().replace("ok.", "FAILED.", 1)):
            with self.subTest(content=content), self.assertRaises(ValueError):
                NATIVE.rust_results(content, EXPECTED_INVENTORY)

    def test_minimal_build_allows_only_the_disabled_process_bridge(self):
        self.assertEqual(NATIVE.rust_results(results(empty="bridge_contracts"), MINIMAL_INVENTORY, minimal=True)["passed"], len(SUITES) * 2 - 2)
        with self.assertRaises(ValueError):
            NATIVE.rust_results(results(empty="bridge_contracts"), EXPECTED_INVENTORY)
        with self.assertRaises(ValueError):
            NATIVE.rust_results(results(empty="parity"), MINIMAL_INVENTORY, minimal=True)
        with self.assertRaises(ValueError):
            NATIVE.rust_results(results(empty="bridge_contracts").replace("0 filtered out", "1 filtered out", 1),
                                MINIMAL_INVENTORY, minimal=True)
        with self.assertRaisesRegex(ValueError, "differ from"):
            NATIVE.rust_results(results(), MINIMAL_INVENTORY, minimal=True)

    def test_duplicate_completed_suite_cannot_inflate_accepted_results(self):
        baseline = results()
        self.assertEqual(NATIVE.rust_results(baseline, EXPECTED_INVENTORY)["passed"],
                         EXPECTED_INVENTORY["tests"])
        repeated = (
            "\nRunning tests/parity.rs (target/parity)\n"
            "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n"
        )
        with self.assertRaisesRegex(ValueError, "duplicate native suite result"):
            NATIVE.rust_results(baseline + repeated, EXPECTED_INVENTORY)

    def test_result_counts_bind_each_suite_to_the_collected_inventory(self):
        for minimal in (False, True):
            # Both changes keep the overall count unchanged; suite identity
            # still binds every executed case to its own collected inventory.
            content = results(empty="bridge_contracts" if minimal else None,
                              counts={"contracts": 1, "parity": 3})
            with self.subTest(minimal=minimal), self.assertRaisesRegex(ValueError, "differ from"):
                NATIVE.rust_results(content, MINIMAL_INVENTORY if minimal else EXPECTED_INVENTORY, minimal=minimal)
        for expected in (None, {}, {"suites": EXPECTED_INVENTORY["suites"], "tests": 17}):
            with self.subTest(expected=expected), self.assertRaisesRegex(ValueError, "invalid native test inventory"):
                NATIVE.rust_results(results(), expected)

    def test_feature_specific_collection_preserves_different_optional_counts(self):
        counts = {"bridge_contracts": 0, "semantic_validation": 3}
        observed = NATIVE.rust_inventory(inventory(counts=counts), minimal=True)
        self.assertEqual(observed["tests"], len(SUITES) * 2 - 1)
        self.assertEqual(NATIVE.rust_results(results(counts=counts), observed, minimal=True)["passed"], observed["tests"])
        with self.assertRaisesRegex(ValueError, "invalid native test inventory"):
            NATIVE.rust_results(results(counts=counts), EXPECTED_INVENTORY, minimal=True)
        with self.assertRaises(ValueError):
            NATIVE.rust_inventory(inventory(counts={"bridge_contracts": 0, "semantic_validation": 0}), minimal=True)

    def test_inventory_and_execution_are_bound_to_the_same_native_target(self):
        mac = NATIVE.rust_inventory(inventory(), platform="macos", architecture="aarch64")
        self.assertEqual((mac["platform"], mac["architecture"]), ("macos", "aarch64"))
        observed = NATIVE.rust_results(results(target=("macos", "aarch64")), mac,
                                       platform="macos", architecture="aarch64")
        self.assertEqual(observed["process_bridge"], "tested")
        for wrong in (EXPECTED_INVENTORY, dict(mac, platform="windows"),
                      dict(mac, architecture="x86_64"), {key: value for key, value in mac.items() if key != "platform"}):
            with self.subTest(inventory=wrong), self.assertRaisesRegex(ValueError, "invalid native test inventory"):
                NATIVE.rust_results(results(target=("macos", "aarch64")), wrong,
                                    platform="macos", architecture="aarch64")
        for platform, architecture in (("other", "x86_64"), ("linux", "wasm32")):
            with self.subTest(platform=platform, architecture=architecture), self.assertRaises(ValueError):
                NATIVE.rust_inventory(inventory(), platform=platform, architecture=architecture)

    def test_windows_requires_the_unsupported_control_without_weakening_other_suites(self):
        windows_list = inventory(counts={"bridge_contracts": 0}).replace("tests/", "tests\\")
        windows_log = results(empty="bridge_contracts", target=("windows", "x86_64"), unsupported=True).replace("tests/", "tests\\")
        collected = NATIVE.rust_inventory(windows_list, platform="windows")
        observed = NATIVE.rust_results(windows_log, collected, platform="windows")
        self.assertEqual(observed["process_bridge"], "unsupported")
        self.assertEqual(observed["suites"]["bridge_contracts"], 0)
        self.assertGreater(observed["suites"]["platform_contracts"], 0)
        for content in (inventory(), inventory(counts={"bridge_contracts": 0, "platform_contracts": 0}),
                        inventory(counts={"bridge_contracts": 0, "semantic_validation": 0})):
            with self.subTest(content=content), self.assertRaises(ValueError):
                NATIVE.rust_inventory(content, platform="windows")
        for content in (results(empty="bridge_contracts", target=("windows", "x86_64")),
                        windows_log.replace("unsupported_on_non_unix_targets ... ok", "unsupported_on_non_unix_targets ... ignored")):
            with self.subTest(content=content), self.assertRaisesRegex(ValueError, "unsupported control"):
                NATIVE.rust_results(content, collected, platform="windows")
        minimal = NATIVE.rust_inventory(windows_list, minimal=True, platform="windows")
        observed = NATIVE.rust_results(results(empty="bridge_contracts", target=("windows", "x86_64")),
                                       minimal, minimal=True, platform="windows")
        self.assertEqual(observed["process_bridge"], "disabled")
        with self.assertRaisesRegex(ValueError, "invalid native test inventory"):
            NATIVE.rust_results(windows_log, minimal, platform="windows")

    def test_executed_target_marker_must_be_unique_and_from_the_platform_suite(self):
        marker = "ALIGN_EXECUTED_TARGET os=linux arch=x86_64\n"
        outside_suite = results(target=None).replace("Running tests/contracts.rs (target/contracts)\n",
                                                    "Running tests/contracts.rs (target/contracts)\n" + marker)
        invalid = (results(target=None), results(target=("windows", "x86_64")),
                   results(target=("linux", "aarch64")), results().replace(marker, marker + marker),
                   results().replace(marker, "ALIGN_EXECUTED_TARGET malformed\n"), outside_suite)
        for content in invalid:
            with self.subTest(content=content), self.assertRaisesRegex(ValueError, "native target"):
                NATIVE.rust_results(content, EXPECTED_INVENTORY)

    def test_cli_preserves_the_explicit_target_and_refuses_a_different_inventory(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            raw, collected, observed = root / "raw.log", root / "inventory.json", root / "results.json"
            target = ["--platform", "macos", "--architecture", "aarch64"]
            raw.write_text(inventory(), encoding="utf-8")
            argv = ["native_assurance.py", "inventory", "--input", str(raw), "--output", str(collected), *target]
            with patch.object(sys, "argv", argv), redirect_stdout(io.StringIO()):
                self.assertEqual(NATIVE.main(), 0)
            raw.write_text(results(target=("macos", "aarch64")), encoding="utf-8")
            argv = ["native_assurance.py", "rust-tests", "--input", str(raw), "--inventory", str(collected), "--output", str(observed)]
            with patch.object(sys, "argv", argv), redirect_stderr(io.StringIO()):
                self.assertEqual(NATIVE.main(), 1)
            self.assertFalse(observed.exists())
            with patch.object(sys, "argv", argv + target), redirect_stdout(io.StringIO()):
                self.assertEqual(NATIVE.main(), 0)
            result = json.loads(observed.read_text(encoding="utf-8"))
            self.assertEqual((result["platform"], result["architecture"]), ("macos", "aarch64"))

    def test_python_reference_summary_requires_real_success(self):
        self.assertEqual(NATIVE.python_results("Ran 7 tests in 0.1s\nOK\n"), {"tests": 7})
        for text in ("", "Ran 0 tests in 0.1s\nOK", "Ran 1 test in 0.1s\nFAILED (failures=1)",
                     "Ran 2 tests in 0.1s\nOK (skipped=1)", "Ran 2 tests in 0.1s\nOK (expected failures=1)"):
            with self.subTest(text=text), self.assertRaises(ValueError):
                NATIVE.python_results(text)

    def test_property_records_require_every_actual_seeded_case(self):
        rows = [{"name": name, "seed": 20261220, "cases": 128, "rejected": 0}
                for name in ("roundtrip", "hypergraph", "coverage", "replay")]
        render = lambda records: "\n".join("ALIGN_PROPERTY_RESULT " + json.dumps(row) for row in records)
        self.assertEqual(NATIVE.property_results(render(rows), 20261220)["executed_cases"], 512)
        invalid = [rows[:-1], rows + [rows[0]], [dict(row, cases=0) for row in rows],
                   [dict(row, seed=20261221) for row in rows], [dict(row, rejected=1) for row in rows],
                   [dict(row, cases=True) for row in rows], [dict(row, name="unknown") for row in rows],
                   [dict(row, name=[]) for row in rows], [dict(row, name={}) for row in rows]]
        for records in invalid:
            with self.subTest(records=records), self.assertRaises(ValueError):
                NATIVE.property_results(render(records), 20261220)

    def test_coverage_requires_exercised_library_lines_in_the_tested_checkout(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "src").mkdir()
            (root / "src/lib.rs").write_text("pub fn value() -> u8 {\n    1 }\n")
            path, normalized = root / "raw.info", root / "lcov.info"
            for content in ("", "SF:src/lib.rs\nend_of_record\n", "SF:src/lib.rs\nDA:1,0\nend_of_record\n",
                            "SF:src/lib.rs\nDA:99,1\nend_of_record\n", "SF:src/absent.rs\nDA:1,1\nend_of_record\n",
                            "SF:../outside.rs\nDA:1,1\nend_of_record\n"):
                path.write_text(content)
                with self.subTest(content=content), self.assertRaises(ValueError):
                    NATIVE.lcov_inventory(path, root, normalized)
                self.assertFalse(normalized.exists())
            path.write_text(f"SF:{root / 'src/lib.rs'}\nDA:1,2\nDA:2,0\nend_of_record\n")
            measured = NATIVE.lcov_inventory(path, root, normalized)
            self.assertEqual(measured["lines_found"], 2)
            self.assertEqual(measured["lines_hit"], 1)
            self.assertEqual(measured["line_coverage_percent"], 50)
            self.assertTrue(normalized.read_text().startswith("SF:src/lib.rs\n"))
            with self.assertRaises(FileExistsError):
                NATIVE.lcov_inventory(path, root, normalized)


if __name__ == "__main__":
    unittest.main()
