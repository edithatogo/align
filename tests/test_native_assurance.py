"""Independent nonempty-suite and coverage controls for the native adapter."""

import importlib.util
from pathlib import Path
import tempfile
import unittest


SPEC = importlib.util.spec_from_file_location("native_assurance", Path(__file__).resolve().parents[1] / "scripts/native_assurance.py")
NATIVE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(NATIVE)
SUITES = (
    "contracts", "bridge_contracts", "evidence_contracts", "disposition_contracts",
    "evidence_retraction", "graph_contracts", "coverage_contracts", "parity", "consumer_contracts",
)
EXPECTED_INVENTORY = {"suites": dict.fromkeys(SUITES, 2), "tests": 18}


def inventory(suites=SUITES, count=2):
    return "\n".join(f"Running tests/{name}.rs (target/{name})\n{count} tests, 0 benchmarks" for name in suites)


def results(*, empty=None, suffix="", counts=None):
    counts = counts or {}
    return "\n".join(
        f"Running tests/{name}.rs (target/{name})\n"
        f"test result: ok. {0 if name == empty else counts.get(name, 2)} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;"
        for name in SUITES
    ) + suffix


class NativeAssuranceTests(unittest.TestCase):
    def test_named_contract_inventory_cannot_shrink_or_become_empty(self):
        self.assertEqual(set(NATIVE.REQUIRED_SUITES), set(SUITES))
        self.assertEqual(NATIVE.rust_inventory(inventory())["tests"], 18)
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
        self.assertEqual(observed["passed"], 18)
        self.assertEqual(observed["filtered"], 0)
        for content in ("", results(empty="contracts"), results().replace("0 failed", "1 failed", 1),
                        results().replace("0 ignored", "1 ignored", 1),
                        results().replace("0 filtered out", "1 filtered out", 1),
                        results().replace("ok.", "FAILED.", 1)):
            with self.subTest(content=content), self.assertRaises(ValueError):
                NATIVE.rust_results(content, EXPECTED_INVENTORY)

    def test_minimal_build_allows_only_the_disabled_process_bridge(self):
        self.assertEqual(NATIVE.rust_results(results(empty="bridge_contracts"), EXPECTED_INVENTORY, minimal=True)["passed"], 16)
        with self.assertRaises(ValueError):
            NATIVE.rust_results(results(empty="bridge_contracts"), EXPECTED_INVENTORY)
        with self.assertRaises(ValueError):
            NATIVE.rust_results(results(empty="parity"), EXPECTED_INVENTORY, minimal=True)
        with self.assertRaises(ValueError):
            NATIVE.rust_results(results(empty="bridge_contracts").replace("0 filtered out", "1 filtered out", 1),
                                EXPECTED_INVENTORY, minimal=True)
        with self.assertRaisesRegex(ValueError, "differ from"):
            NATIVE.rust_results(results(), EXPECTED_INVENTORY, minimal=True)

    def test_result_counts_bind_each_suite_to_the_collected_inventory(self):
        for minimal in (False, True):
            # Both changes keep the overall count unchanged; suite identity
            # still binds every executed case to its own collected inventory.
            content = results(empty="bridge_contracts" if minimal else None,
                              counts={"contracts": 1, "parity": 3})
            with self.subTest(minimal=minimal), self.assertRaisesRegex(ValueError, "differ from"):
                NATIVE.rust_results(content, EXPECTED_INVENTORY, minimal=minimal)
        for expected in (None, {}, {"suites": EXPECTED_INVENTORY["suites"], "tests": 17}):
            with self.subTest(expected=expected), self.assertRaisesRegex(ValueError, "invalid native test inventory"):
                NATIVE.rust_results(results(), expected)

    def test_python_reference_summary_requires_real_success(self):
        self.assertEqual(NATIVE.python_results("Ran 7 tests in 0.1s\nOK\n"), {"tests": 7})
        for text in ("", "Ran 0 tests in 0.1s\nOK", "Ran 1 test in 0.1s\nFAILED (failures=1)",
                     "Ran 2 tests in 0.1s\nOK (skipped=1)", "Ran 2 tests in 0.1s\nOK (expected failures=1)"):
            with self.subTest(text=text), self.assertRaises(ValueError):
                NATIVE.python_results(text)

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
