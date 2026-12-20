"""Result-contract tests. Actual tool controls run in the deep verification lane."""

from copy import deepcopy
import importlib.util
from pathlib import Path
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("align_assurance_effectiveness", ROOT / "scripts/assurance_effectiveness.py")
EFFECTIVENESS = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(EFFECTIVENESS)


def phase(name, status):
    return {"phase": name, "duration": 0.25, "process_status": status, "argv": ["cargo", name.lower()]}


def report_for(summaries):
    """Synthetic parser inputs, explicitly not a cargo-mutants measurement."""
    baseline = {"scenario": "Baseline", "summary": "Success",
                "phase_results": [phase("Build", "Success"), phase("Test", "Success")]}
    outcomes = [baseline]
    inventory = []
    statuses = {
        "CaughtMutant": [phase("Build", "Success"), phase("Test", {"Failure": 101})],
        "MissedMutant": [phase("Build", "Success"), phase("Test", "Success")],
        "Unviable": [phase("Build", {"Failure": 101})],
        "Timeout": [phase("Build", "Success"), phase("Test", "Timeout")],
        "Failure": [phase("Build", "Success"), phase("Test", {"Signalled": 9})],
        "Success": [phase("Check", "Success")],
    }
    for index, summary in enumerate(summaries):
        identity = {"name": "synthetic-mutant-" + str(index)}
        inventory.append(identity)
        outcomes.append({"scenario": {"Mutant": identity}, "summary": summary,
                         "phase_results": deepcopy(statuses[summary])})
    report = {"cargo_mutants_version": EFFECTIVENESS.MUTANTS_VERSION,
              "start_time": "2026-12-20T00:00:00Z", "end_time": "2026-12-20T00:00:01Z",
              "outcomes": outcomes, "total_mutants": len(summaries)}
    report.update({key: summaries.count(summary) for key, summary in (
        ("caught", "CaughtMutant"), ("missed", "MissedMutant"), ("timeout", "Timeout"),
        ("unviable", "Unviable"), ("success", "Success"))})
    return report, inventory


class MutationReportContracts(unittest.TestCase):
    def test_true_viable_denominator_excludes_timeout_compiler_failure_and_errors(self):
        report, inventory = report_for(["CaughtMutant", "CaughtMutant", "MissedMutant", "Timeout", "Unviable", "Failure"])
        result = EFFECTIVENESS.mutation_summary(report, inventory)
        self.assertEqual(result["selected"], 6)
        self.assertEqual(result["completed"], 6)
        self.assertEqual(result["killed"], 2)
        self.assertEqual(result["survived"], 1)
        self.assertEqual(result["timed_out"], 1)
        self.assertEqual(result["unviable"], 1)
        self.assertEqual(result["errors"], 1)
        self.assertEqual(result["kill_ratio"], {"numerator": 2, "denominator": 3})
        self.assertIsNone(result["equivalent"])
        self.assertIsNone(result["uncovered"])

    def test_no_viable_tests_produces_no_score(self):
        for summaries in (["Timeout"], ["Unviable"], ["Failure"], ["Success"]):
            with self.subTest(summaries=summaries):
                result = EFFECTIVENESS.mutation_summary(*report_for(summaries))
                self.assertEqual(result["killed"], 0)
                self.assertEqual(result["viable_denominator"], 0)
                self.assertIsNone(result["kill_ratio"])

    def test_empty_incomplete_duplicate_and_mismatched_inventory_fail_closed(self):
        report, inventory = report_for(["CaughtMutant"])
        invalid = []
        value = deepcopy(report)
        value["end_time"] = None
        invalid.append((value, inventory))
        invalid.append((report, []))
        invalid.append((report, inventory * 2))
        invalid.append((report, [{"name": "a-different-selected-mutant"}]))
        value = deepcopy(report)
        value["outcomes"].append(value["outcomes"][-1])
        invalid.append((value, inventory))
        for data, selected in invalid:
            with self.subTest(data=data, selected=selected), self.assertRaises(ValueError):
                EFFECTIVENESS.mutation_summary(data, selected)

    def test_report_totals_and_summary_cannot_override_executed_phases(self):
        report, inventory = report_for(["Timeout"])
        for mutate in (
            lambda value: value.update(total_mutants=10),
            lambda value: value.update(caught=1),
            lambda value: value.update(timeout=True),
            lambda value: value["outcomes"][1].update(summary="CaughtMutant"),
            lambda value: value.update(cargo_mutants_version="unreviewed"),
        ):
            value = deepcopy(report)
            mutate(value)
            with self.assertRaises(ValueError):
                EFFECTIVENESS.mutation_summary(value, inventory)

    def test_baseline_must_execute_and_pass_tests(self):
        report, inventory = report_for(["CaughtMutant"])
        invalid = []
        value = deepcopy(report)
        value["outcomes"].pop(0)
        invalid.append(value)
        value = deepcopy(report)
        value["outcomes"][0]["phase_results"] = [phase("Check", "Success")]
        invalid.append(value)
        value = deepcopy(report)
        value["outcomes"][0]["phase_results"][-1]["process_status"] = {"Failure": 101}
        invalid.append(value)
        value = deepcopy(report)
        value["outcomes"].append(value["outcomes"][0])
        invalid.append(value)
        for value in invalid:
            with self.assertRaises(ValueError):
                EFFECTIVENESS.mutation_summary(value, inventory)

    def test_signal_and_check_only_outcomes_are_errors_not_kills(self):
        result = EFFECTIVENESS.mutation_summary(*report_for(["Failure", "Success"]))
        self.assertEqual(result["errors"], 2)
        self.assertEqual(result["killed"], 0)

    def test_invalid_process_status_and_phase_order_cannot_make_a_kill(self):
        report, inventory = report_for(["CaughtMutant"])
        for status in ({"Failure": 0}, {"Failure": True}, {"Failure": "101"},
                       {"Failure": 101, "Success": True}, {"Signalled": 0}, "unknown"):
            value = deepcopy(report)
            value["outcomes"][1]["phase_results"][-1]["process_status"] = status
            with self.subTest(status=status), self.assertRaises(ValueError):
                EFFECTIVENESS.mutation_summary(value, inventory)
        value = deepcopy(report)
        value["outcomes"][1]["phase_results"].reverse()
        with self.assertRaises(ValueError):
            EFFECTIVENESS.mutation_summary(value, inventory)


class FuzzReportContracts(unittest.TestCase):
    def test_completed_runs_come_from_both_terminal_engine_records(self):
        result = EFFECTIVENESS.fuzz_summary("#127\tDONE   cov: 17 ft: 19 corp: 3/19b\nDone 127 runs in 30 second(s)\n")
        self.assertEqual(result["executed_runs"], 127)
        self.assertEqual(result["configured_max_runs"], 5000)
        self.assertEqual(result["max_input_bytes"], 4096)

    def test_missing_duplicate_inconsistent_and_zero_run_records_fail(self):
        for log in (
            "", "Done 5000 runs in 1 second(s)\n", "#5000 DONE cov: 1\n",
            "#9 DONE cov: 1\nDone 10 runs in 1 second(s)\n",
            "#0 DONE cov: 1\nDone 0 runs in 1 second(s)\n",
            "#5001 DONE cov: 1\nDone 5001 runs in 1 second(s)\n",
            "#9 DONE cov: 1\nDone 9 runs in 1 second(s)\nDone 9 runs in 1 second(s)\n",
        ):
            with self.subTest(log=log), self.assertRaises(ValueError):
                EFFECTIVENESS.fuzz_summary(log)

    def test_a_failure_marker_cannot_be_hidden_by_a_successful_terminal_record(self):
        for failure in ("ERROR: libFuzzer: deadly signal", "SUMMARY: AddressSanitizer", "thread main panicked at",
                        "LeakSanitizer has encountered a fatal error"):
            with self.subTest(failure=failure), self.assertRaises(ValueError):
                EFFECTIVENESS.fuzz_summary(failure + "\n#2 DONE cov: 1\nDone 2 runs in 1 second(s)\n")


class FixedCommandContracts(unittest.TestCase):
    def test_product_mutation_scope_and_execution_bounds_are_explicit(self):
        command = EFFECTIVENESS.mutation_command(Path("/source"), Path("/evidence"))
        for required in ("--baseline=run", "--no-config", "--no-shuffle", "--jobs=1", "--jobserver-tasks=2",
                         "--cargo-arg=--locked", "--cargo-arg=--offline", "--no-default-features",
                         "--timeout=60", "--build-timeout=180", "--copy-target=false"):
            self.assertIn(required, command)
        self.assertNotIn("--in-place", command)
        self.assertNotIn("--check", command)
        self.assertNotIn("--iterate", command)
        self.assertEqual(command[-1], EFFECTIVENESS.MUTATION_FILTER)
        self.assertNotIn("hash", command[-1])
        self.assertNotIn("digest", command[-1])

    def test_control_fixtures_have_distinct_declared_outcomes(self):
        with tempfile.TemporaryDirectory() as temp:
            for kind in ("killed", "survived", "unviable", "timeout"):
                crate = Path(temp) / kind
                EFFECTIVENESS.control_crate(crate, kind)
                source = (crate / "src/lib.rs").read_text()
                manifest = (crate / "Cargo.toml").read_text()
                self.assertIn("publish=false", manifest)
                self.assertIn("#[test]", source)
                command = EFFECTIVENESS.mutation_command(crate, Path(temp) / "output", control=kind)
                self.assertIn("--file=src/lib.rs", command)
                if kind == "timeout":
                    self.assertIn("--timeout=2", command)
                    self.assertIn("if !observed()", source)
                elif kind == "unviable":
                    self.assertIn("const _: [(); observed()] = [(); 1];", source)
                elif kind == "survived":
                    self.assertIn("let _ = observed();", source)
                else:
                    self.assertIn("assert!(observed());", source)


if __name__ == "__main__":
    unittest.main()
