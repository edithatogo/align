"""Independent synthetic controls for Align's existing plan-verification surface.

The fixture is authored here: five tracks, five tasks and two requirements. It
contains no RACMA inputs and makes no claim about future mapping correctness.
All pseudo-random transformations use the bounded ALIGN_ASSURANCE_SEED value
(default 20261220). The used seed and transformation-corpus digest are emitted
to the retained test log; each round appears in subtest diagnostics. Order
invariance applies to these inventories only.
"""

from __future__ import annotations

from contextlib import redirect_stderr, redirect_stdout
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import random
import subprocess
import sys
import tempfile
import unittest
from unittest import mock


ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts/check_plan.py"
SPEC = importlib.util.spec_from_file_location("check_plan_assurance_target", SCRIPT)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)

ASSURANCE_SEED = int(os.environ.get("ALIGN_ASSURANCE_SEED", "20261220"))
if not 0 <= ASSURANCE_SEED < 2 ** 32:
    raise ValueError("ALIGN_ASSURANCE_SEED must be an integer from 0 through 4294967295")
EXPECTED = {"tracks": 5, "tasks": 5, "requirements": 2}
TRACKS = ("A00", "A08", "A13", "A14", "A15")
CANONICAL_RESPONSE = {
    "errors": [],
    "authority": {
        "write_authorized": False,
        "scientific_acceptance": False,
        "remote_state_verified": False,
        "status_mutation": False,
    },
}


def permutation_corpus(seed):
    """Produce bounded inventory-order transformations, not generated oracles."""
    generator = random.Random(seed)
    requirements, milestones = [0, 1], list(TRACKS)
    corpus = []
    for _ in range(12):
        generator.shuffle(requirements)
        generator.shuffle(milestones)
        corpus.append({"requirements": list(requirements), "milestones": list(milestones)})
    return corpus


def normalized_corpus(corpus):
    return json.dumps(corpus, sort_keys=True, separators=(",", ":")).encode("utf-8")


class PlanFixture:
    """Author a plan independently of the repository's live plan."""

    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.base = Path(temporary.name)
        self.root = self.base / "align"
        self.conductor = self.root / "conductor"
        self.conductor.mkdir(parents=True)
        (self.root / "README.md").write_text("# Synthetic plan\n", encoding="utf-8")
        (self.root / "AGENTS.md").write_text("# Synthetic contract\n", encoding="utf-8")
        self.requirements = self.conductor / "requirements.md"
        self.requirements.write_text(
            "# Requirements\n\n"
            "| ID | Priority | Requirement | Gate | Tracks |\n"
            "|---|---|---|---|---|\n"
            "| M01 | Must | A coherent plan | Foundation | A00 A08 A13 A14 A15 |\n"
            "| M02 | Must | Deterministic verification | Foundation | A00 |\n",
            encoding="utf-8",
        )
        (self.conductor / "acceptance-recipes.md").write_text(
            "# Recipes\n\n## R00 — Verify synthetic contract\n", encoding="utf-8"
        )
        prerequisites = {"A00": [], "A08": ["A00"], "A13": ["A08"], "A14": [], "A15": ["A13"]}
        self.dag_path = self.conductor / "dependencies.json"
        self.write_dag({
            "schema_version": 1,
            "milestones": [
                {"id": code, "status": "planned", "requires": prerequisites[code]}
                for code in TRACKS
            ],
        })
        for code in TRACKS:
            folder = self.track(code)
            folder.mkdir(parents=True)
            (folder / "index.md").write_text("[Plan](plan.md)\n", encoding="utf-8")
            (folder / "spec.md").write_text("# Synthetic scope\n", encoding="utf-8")
            (folder / "metadata.json").write_text(json.dumps({
                "track_id": folder.name, "status": "new",
            }), encoding="utf-8")
            requirement_ids = "M01, M02" if code == "A00" else "M01"
            (folder / "plan.md").write_text(
                f"# {code} — Synthetic track\n\nGate: Foundation. Requirements: {requirement_ids}.\n\n"
                "## Phase 1: Authored example\n\n"
                f"- [ ] **{code}.01 — Verify one independently specified rule.**\n"
                "  Deliver: A synthetic artifact.\n"
                "  Verify: R00: Reject the explicitly invalid control.\n",
                encoding="utf-8",
            )
        (self.conductor / "tracks.md").write_text(
            "# Synthetic summary\n\n"
            "| Track | Outcome | Prerequisites | Gate | Tasks | Requirements |\n"
            "|---|---|---|---|---:|---|\n"
            + "".join(
                f"| [{code}](tracks/{code}-synthetic/plan.md) | Synthetic track | "
                f"{', '.join(prerequisites[code]) or 'None'} | Foundation | 1 | "
                f"{'M01, M02' if code == 'A00' else 'M01'} |\n"
                for code in TRACKS
            )
            + "\n**Total: 5 tracks and 5 acceptance tasks.**\n",
            encoding="utf-8",
        )

    def track(self, code):
        return self.conductor / "tracks" / f"{code}-synthetic"

    def read_dag(self):
        return json.loads(self.dag_path.read_text(encoding="utf-8"))

    def write_dag(self, data):
        self.dag_path.write_text(json.dumps(data), encoding="utf-8")

    def replace(self, path, before, after):
        text = path.read_text(encoding="utf-8")
        self.assertIn(before, text, "negative-control fixture must actually change")
        path.write_text(text.replace(before, after, 1), encoding="utf-8")

    def assert_invalid(self, reason):
        with self.assertRaisesRegex(ValueError, reason):
            MODULE.check_contracts(self.root)


class SyntheticPlan(PlanFixture, unittest.TestCase):
    """Negative and metamorphic controls over the independent fixture."""

    def test_authored_fixture_has_exact_inventory(self):
        self.assertEqual(MODULE.check_contracts(self.root), EXPECTED)

    def test_duplicate_requirement_is_rejected(self):
        self.replace(self.requirements, "| M02 |", "| M01 |")
        self.assert_invalid("duplicate requirement")

    def test_empty_requirement_inventory_is_rejected(self):
        self.requirements.write_text("# No requirements\n", encoding="utf-8")
        self.assert_invalid("missing or duplicate requirement")

    def test_unknown_requirement_owner_is_rejected(self):
        self.replace(self.requirements, "| A00 |", "| A99 |")
        self.assert_invalid("invalid requirement owners")

    def test_required_owner_cannot_disappear(self):
        self.replace(self.requirements, "| A00 |", "| None |")
        self.assert_invalid("invalid requirement owners")

    def test_duplicate_milestone_is_rejected(self):
        dag = self.read_dag()
        dag["milestones"].append(dict(dag["milestones"][0]))
        self.write_dag(dag)
        self.assert_invalid("duplicate milestone")

    def test_missing_track_context_is_rejected(self):
        (self.track("A00") / "metadata.json").unlink()
        self.assert_invalid("missing track context")

    def test_metadata_cannot_name_another_track(self):
        self.replace(self.track("A00") / "metadata.json", "A00-synthetic", "A08-synthetic")
        self.assert_invalid("metadata identity mismatch")

    def test_metadata_cannot_claim_completion(self):
        self.replace(self.track("A00") / "metadata.json", '"new"', '"completed"')
        self.assert_invalid("metadata view drift")

    def test_task_cannot_belong_to_another_track(self):
        self.replace(self.track("A00") / "plan.md", "A00.01", "A99.01")
        self.assert_invalid("invalid task ID")

    def test_missing_recipe_reference_is_rejected(self):
        self.replace(self.track("A00") / "plan.md", "R00:", "Run checks:")
        self.assert_invalid("unknown acceptance recipe")

    def test_unparseable_task_cannot_reduce_denominator(self):
        self.replace(self.track("A00") / "plan.md", "  Verify:", "  Observe:")
        self.assert_invalid("malformed executable task")

    def test_dag_cannot_silently_drop_a_track(self):
        dag = self.read_dag()
        dag["milestones"].append({"id": "A01", "status": "planned", "requires": []})
        self.write_dag(dag)
        self.assert_invalid("DAG and track inventory differ")

    def test_transitive_optional_dependency_is_rejected(self):
        dag = self.read_dag()
        next(item for item in dag["milestones"] if item["id"] == "A00")["requires"] = ["A14"]
        self.write_dag(dag)
        self.assert_invalid("optional research blocks core")

    def test_link_cannot_escape_repository(self):
        (self.base / "outside.md").write_text("# Existing external file\n", encoding="utf-8")
        (self.root / "README.md").write_text("[Outside](../outside.md)\n", encoding="utf-8")
        self.assert_invalid("broken local link")

    def test_symlink_cannot_make_external_link_acceptable(self):
        outside = self.base / "outside.md"
        outside.write_text("# Existing external file\n", encoding="utf-8")
        (self.root / "alias.md").symlink_to(outside)
        (self.root / "README.md").write_text("[Outside](alias.md)\n", encoding="utf-8")
        self.assert_invalid("broken local link")

    def test_documented_link_kinds_remain_valid(self):
        (self.root / "README.md").write_text(
            "[Local](conductor/requirements.md#requirements)\n"
            "[Anchor](#synthetic-plan)\n[External](https://example.invalid/example)\n"
            "[Contact](mailto:example@example.invalid)\n",
            encoding="utf-8",
        )
        self.assertEqual(MODULE.check_contracts(self.root), EXPECTED)

    def test_bounded_inventory_permutations_preserve_semantics(self):
        initial_requirements = self.requirements.read_text(encoding="utf-8").splitlines()
        header = [line for line in initial_requirements if not line.startswith("| M")]
        rows = [line for line in initial_requirements if line.startswith("| M")]
        dag = self.read_dag()
        milestones = {item["id"]: item for item in dag["milestones"]}
        corpus = permutation_corpus(ASSURANCE_SEED)
        print(json.dumps({
            "scope": "synthetic-plan-inventory-order",
            "assurance_seed": ASSURANCE_SEED,
            "transformations": len(corpus),
            "transformation_corpus_sha256": hashlib.sha256(normalized_corpus(corpus)).hexdigest(),
        }, sort_keys=True), flush=True)
        for round_number, transformation in enumerate(corpus):
            with self.subTest(seed=ASSURANCE_SEED, round=round_number):
                ordered_rows = [rows[index] for index in transformation["requirements"]]
                dag["milestones"] = [milestones[code] for code in transformation["milestones"]]
                self.requirements.write_text("\n".join(header + ordered_rows) + "\n", encoding="utf-8")
                self.write_dag(dag)
                self.assertEqual(MODULE.check_contracts(self.root), EXPECTED)
        # This transformation changes semantics, unlike row ordering above.
        self.replace(self.requirements, "| A00 |", "| None |")
        self.assert_invalid("invalid requirement owners")

    def test_seed_controls_change_actual_corpus_and_replay_exactly(self):
        # These are the three configured deep-lane controls. The assertion is
        # deliberately not a claim that every possible pair of seeds differs.
        encodings = []
        for seed in (20261220, 20261221, 20261222):
            with self.subTest(seed=seed):
                corpus = permutation_corpus(seed)
                self.assertEqual(normalized_corpus(corpus), normalized_corpus(permutation_corpus(seed)))
                self.assertEqual(len(corpus), 12)
                for transformation in corpus:
                    self.assertEqual(sorted(transformation["requirements"]), [0, 1])
                    self.assertEqual(sorted(transformation["milestones"]), list(TRACKS))
                encodings.append(normalized_corpus(corpus))
        self.assertEqual(len(set(encodings)), 3, "configured seeds must exercise distinct orderings")

    def test_python_hash_seed_does_not_change_inventory(self):
        code = (
            "import importlib.util,json,sys;from pathlib import Path;"
            "s=importlib.util.spec_from_file_location('subject',sys.argv[1]);"
            "m=importlib.util.module_from_spec(s);s.loader.exec_module(m);"
            "print(json.dumps(m.check_contracts(Path(sys.argv[2])),sort_keys=True))"
        )
        for seed in ("0", "17", str(ASSURANCE_SEED)):
            with self.subTest(python_hash_seed=seed):
                # -I ignores PYTHONHASHSEED, so use -s with a clean environment.
                result = subprocess.run(
                    [sys.executable, "-s", "-B", "-c", code, str(SCRIPT), str(self.root)],
                    cwd=self.base,
                    env={"PYTHONHASHSEED": seed, "LANG": "C.UTF-8"},
                    check=True, capture_output=True, text=True, timeout=15,
                )
                self.assertEqual(json.loads(result.stdout), EXPECTED)


class ProducerAndInvocation(PlanFixture, unittest.TestCase):
    """CLI failure paths use a synthetic producer; they attest no real execution."""

    # This independently authored inventory must not shrink automatically if a
    # required input is accidentally removed from the production guard.
    PRODUCER_PATHS = (
        "privacy/build-requirements.lock",
        "privacy/gitleaks.toml",
        "privacy/install.sh",
        "privacy/licenses/presidio-MIT.txt",
        "privacy/requirements.lock",
        "privacy/reviewed-findings.json",
        "privacy/reviewed-privacy-findings.json",
        "schemas/conductor-cycle-config-v1.schema.json",
        "schemas/verification-receipt.schema.json",
        "schemas/research-evidence-run.schema.json",
        "schemas/work-package-v1.schema.json",
        "scripts/build_privacy_guard_wheels.py",
        "scripts/conductor_cycle.py",
        "scripts/conductor_cycle_runtime.py",
        "scripts/conductor_runtime.py",
        "scripts/coverage_report.py",
        "scripts/cargo_lock_sbom.py",
        "scripts/research_evidence.py",
        "scripts/install_gitleaks.py",
        "scripts/privacy_guard.py",
        "scripts/privacy_scan.py",
        "scripts/secrets_scan.py",
        "scripts/verify_receipt.py",
        "scripts/work_packages.py",
        "tooling/coverage-requirements.txt",
        "tooling/estate-evidence-requirements.txt",
    )

    def setUp(self):
        super().setUp()
        self.standards = self.base / "standards"
        self.producer = self.standards / "scripts/work_packages.py"
        producer_bytes = b"# Synthetic identity fixture, never executed.\n"
        for relative in self.PRODUCER_PATHS:
            path = self.standards / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(producer_bytes)
        self.source_digest = hashlib.sha256(producer_bytes).hexdigest()
        self.source_manifest = self.conductor / "standards-source.sha256"
        self.source_manifest.write_text(
            "".join(f"{self.source_digest}  {relative}\n" for relative in self.PRODUCER_PATHS),
            encoding="utf-8",
        )
        (self.conductor / "standards-lock.json").write_text(json.dumps({
            "revision": "0123456789abcdef0123456789abcdef01234567",
            "source_manifest": "conductor/standards-source.sha256",
        }), encoding="utf-8")

    def invoke(self, stdout=None, side_effect=None):
        output, errors = io.StringIO(), io.StringIO()
        if stdout is None:
            stdout = json.dumps(CANONICAL_RESPONSE)
        completed = subprocess.CompletedProcess(args=[], returncode=0, stdout=stdout, stderr="")
        with (
            mock.patch.object(MODULE, "__file__", str(self.root / "scripts/check_plan.py")),
            mock.patch.object(sys, "argv", [str(SCRIPT), "--standards-root", str(self.standards)]),
            mock.patch.object(MODULE.subprocess, "run", return_value=completed, side_effect=side_effect) as run,
            redirect_stdout(output), redirect_stderr(errors),
        ):
            exit_code = MODULE.main()
        return exit_code, output.getvalue(), errors.getvalue(), run.call_count

    def test_pinned_producer_with_valid_response_passes(self):
        code, stdout, stderr, calls = self.invoke()
        self.assertEqual(code, 0, stderr)
        self.assertEqual(calls, 1)
        report = json.loads(stdout)
        self.assertEqual({name: report[name] for name in EXPECTED}, EXPECTED)
        self.assertIs(report["remote_state_verified"], False)

    def test_changed_producer_fails_before_execution(self):
        self.producer.write_bytes(b"# Changed producer.\n")
        code, stdout, stderr, calls = self.invoke()
        self.assertEqual(code, 1)
        self.assertEqual(calls, 0)
        self.assertEqual(stdout, "")
        self.assertIn("identity mismatch", stderr)

    def test_absent_producer_fails_before_execution(self):
        self.producer.unlink()
        code, stdout, _, calls = self.invoke()
        self.assertEqual((code, stdout, calls), (1, "", 0))

    def test_symlink_producer_fails_even_with_matching_bytes(self):
        same_bytes = self.base / "same-producer.py"
        self.producer.rename(same_bytes)
        self.producer.symlink_to(same_bytes)
        code, stdout, _, calls = self.invoke()
        self.assertEqual((code, stdout, calls), (1, "", 0))

    def test_symlink_parent_fails_even_with_matching_producer(self):
        outside = self.base / "outside-scripts"
        self.producer.parent.rename(outside)
        self.producer.parent.symlink_to(outside, target_is_directory=True)
        code, stdout, _, calls = self.invoke()
        self.assertEqual((code, stdout, calls), (1, "", 0))

    def test_validator_without_identity_pin_is_not_executed(self):
        (self.producer.parent / "other.py").write_bytes(self.producer.read_bytes())
        self.replace(self.source_manifest, "scripts/work_packages.py", "scripts/other.py")
        code, stdout, _, calls = self.invoke()
        self.assertEqual((code, stdout, calls), (1, "", 0))

    def test_empty_source_manifest_is_not_accepted(self):
        self.source_manifest.write_text("", encoding="utf-8")
        code, stdout, _, calls = self.invoke()
        self.assertEqual((code, stdout, calls), (1, "", 0))

    def test_missing_source_manifest_is_not_accepted(self):
        self.source_manifest.unlink()
        code, stdout, _, calls = self.invoke()
        self.assertEqual((code, stdout, calls), (1, "", 0))

    def test_manifest_path_cannot_be_replaced(self):
        lock_path = self.conductor / "standards-lock.json"
        lock = json.loads(lock_path.read_text(encoding="utf-8"))
        for name in ("../outside.sha256", str(self.base / "outside.sha256"), "conductor/other.sha256"):
            with self.subTest(name=name):
                lock["source_manifest"] = name
                lock_path.write_text(json.dumps(lock), encoding="utf-8")
                code, stdout, _, calls = self.invoke()
                self.assertEqual((code, stdout, calls), (1, "", 0))

    def test_every_required_source_omission_stops_before_subprocess(self):
        complete = self.source_manifest.read_text(encoding="utf-8")
        for relative in self.PRODUCER_PATHS:
            with self.subTest(missing_source=relative):
                line = f"{self.source_digest}  {relative}\n"
                self.assertEqual(complete.count(line), 1)
                self.source_manifest.write_text(complete.replace(line, ""), encoding="utf-8")
                code, stdout, stderr, calls = self.invoke()
                self.assertEqual((code, stdout, calls), (1, "", 0))
                self.assertIn("required canonical source closure", stderr)
                self.assertIn(relative, stderr)

    def test_source_manifest_requires_full_lowercase_digest_and_two_spaces(self):
        complete = self.source_manifest.read_text(encoding="utf-8")
        valid_line = f"{self.source_digest}  scripts/work_packages.py\n"
        for line in (
            "invalid manifest line",
            f"{self.source_digest[:-1]}  scripts/work_packages.py",
            f"{self.source_digest.upper()}  scripts/work_packages.py",
            f"{self.source_digest} scripts/work_packages.py",
            f"{'g' * 64}  scripts/work_packages.py",
        ):
            with self.subTest(line=line):
                self.source_manifest.write_text(complete.replace(valid_line, line + "\n"), encoding="utf-8")
                code, stdout, _, calls = self.invoke()
                self.assertEqual((code, stdout, calls), (1, "", 0))

    def test_duplicate_source_pins_are_rejected(self):
        line = self.source_manifest.read_text(encoding="utf-8")
        self.source_manifest.write_text(line + line, encoding="utf-8")
        code, stdout, _, calls = self.invoke()
        self.assertEqual((code, stdout, calls), (1, "", 0))

    def test_source_pin_paths_must_be_plain_relative_paths(self):
        valid = self.source_manifest.read_text(encoding="utf-8")
        for relative in (
            "/scripts/other.py", "../scripts/other.py", "scripts/../other.py",
            "scripts/./other.py", "scripts//other.py", "scripts\\other.py",
        ):
            with self.subTest(relative=relative):
                self.source_manifest.write_text(
                    valid + f"{self.source_digest}  {relative}\n", encoding="utf-8"
                )
                code, stdout, _, calls = self.invoke()
                self.assertEqual((code, stdout, calls), (1, "", 0))

    def test_source_manifest_symlink_is_rejected(self):
        outside = self.base / "outside.sha256"
        self.source_manifest.rename(outside)
        self.source_manifest.symlink_to(outside)
        code, stdout, _, calls = self.invoke()
        self.assertEqual((code, stdout, calls), (1, "", 0))

    def test_canonical_failure_is_not_accepted(self):
        error = subprocess.CalledProcessError(7, ["synthetic-validator"], stderr="invalid package")
        code, stdout, _, calls = self.invoke(side_effect=error)
        self.assertEqual((code, stdout, calls), (1, "", 1))

    def test_canonical_timeout_is_not_accepted(self):
        error = subprocess.TimeoutExpired(["synthetic-validator"], timeout=90)
        code, stdout, _, calls = self.invoke(side_effect=error)
        self.assertEqual((code, stdout, calls), (1, "", 1))

    def test_missing_validator_executable_is_not_accepted(self):
        code, stdout, _, calls = self.invoke(side_effect=FileNotFoundError("synthetic missing tool"))
        self.assertEqual((code, stdout, calls), (1, "", 1))

    def test_invalid_json_is_not_accepted(self):
        code, stdout, _, calls = self.invoke(stdout="not-json")
        self.assertEqual((code, stdout, calls), (1, "", 1))

    def test_reported_canonical_errors_are_not_accepted(self):
        code, stdout, _, calls = self.invoke(stdout='{"errors": ["invalid work package"]}')
        self.assertEqual((code, stdout, calls), (1, "", 1))

    def test_missing_canonical_result_contract_is_not_accepted(self):
        code, stdout, _, calls = self.invoke(stdout="{}")
        self.assertEqual((code, stdout, calls), (1, "", 1))

    def test_non_list_canonical_errors_are_not_accepted(self):
        for errors in (False, None, {}, ""):
            with self.subTest(errors=errors):
                response = {**CANONICAL_RESPONSE, "errors": errors}
                code, stdout, _, calls = self.invoke(stdout=json.dumps(response))
                self.assertEqual((code, stdout, calls), (1, "", 1))

    def test_missing_authority_is_not_accepted(self):
        code, stdout, _, calls = self.invoke(stdout='{"errors": []}')
        self.assertEqual((code, stdout, calls), (1, "", 1))

    def test_authority_must_be_an_object(self):
        for authority in (None, [], False, "false"):
            with self.subTest(authority=authority):
                response = {**CANONICAL_RESPONSE, "authority": authority}
                code, stdout, _, calls = self.invoke(stdout=json.dumps(response))
                self.assertEqual((code, stdout, calls), (1, "", 1))

    def test_authority_cannot_be_granted(self):
        for flag in CANONICAL_RESPONSE["authority"]:
            with self.subTest(flag=flag):
                authority = {**CANONICAL_RESPONSE["authority"], flag: True}
                response = {**CANONICAL_RESPONSE, "authority": authority}
                code, stdout, _, calls = self.invoke(stdout=json.dumps(response))
                self.assertEqual((code, stdout, calls), (1, "", 1))

    def test_authority_requires_exact_boolean_values(self):
        for flag in CANONICAL_RESPONSE["authority"]:
            for value in (0, None, "false"):
                with self.subTest(flag=flag, value=value):
                    authority = {**CANONICAL_RESPONSE["authority"], flag: value}
                    response = {**CANONICAL_RESPONSE, "authority": authority}
                    code, stdout, _, calls = self.invoke(stdout=json.dumps(response))
                    self.assertEqual((code, stdout, calls), (1, "", 1))

    def test_authority_field_inventory_cannot_drift(self):
        missing = dict(CANONICAL_RESPONSE["authority"])
        del missing["scientific_acceptance"]
        extra = {**CANONICAL_RESPONSE["authority"], "publication_authorized": False}
        for authority in (missing, extra):
            with self.subTest(fields=sorted(authority)):
                response = {**CANONICAL_RESPONSE, "authority": authority}
                code, stdout, _, calls = self.invoke(stdout=json.dumps(response))
                self.assertEqual((code, stdout, calls), (1, "", 1))

    def test_json_values_without_report_fields_fail_visibly(self):
        for value in ("null", "[]", "false", '"unexpected"'):
            with self.subTest(value=value):
                code, stdout, _, calls = self.invoke(stdout=value)
                self.assertEqual((code, stdout, calls), (1, "", 1))


if __name__ == "__main__":
    unittest.main()
