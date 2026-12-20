"""Reader controls with explicitly synthetic observations, not native evidence."""

from __future__ import annotations

from copy import deepcopy
import importlib.util
import json
from pathlib import Path
import unittest


REPO = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location(
    "semantic_differential", REPO / "tests/semantic_differential.py"
)
assert SPEC is not None and SPEC.loader is not None
reference = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(reference)


class ObservationReaderControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cases, shape_text = reference.load_fixture_inputs(REPO)
        cls.shapes = reference.parse_turtle(shape_text)
        cls.outcomes = [reference.reference_case(case, cls.shapes) for case in cases]
        # A handwritten canonical stub is sufficient for the reader control.
        # This object is never saved or represented as observed PurRDF output.
        canonical = json.dumps({"synthetic_reader_control": True})
        document_digest = reference.digest(canonical.encode())
        projections = []
        for state in ["proposed", "documentary_reviewed"]:
            graph = reference.expected_projection(REPO, document_digest, state)
            turtle = graph.serialize(format="turtle")
            projections.append(
                {
                    "review_state": state,
                    "canonical_json": canonical,
                    "document_sha256": document_digest,
                    "rdf_turtle": turtle,
                    "rdf_sha256": reference.digest(turtle.encode()),
                }
            )
        observations = []
        for item in cls.outcomes:
            status = item["outcome"]["status"]
            outcome = (
                {"status": status, "error_code": "invalid_rdf"}
                if status == "parse_error"
                else {"status": status, "violations": item["outcome"]["violations"]}
            )
            observations.append(
                {"id": item["id"], "input_sha256": item["input_sha256"], "outcome": outcome}
            )
        cls.control_payload = {
            "profile": "shacl-rec-2017-07-20",
            "backend_revision": "purrdf.5.1.2",
            "bindings": reference.bindings(REPO),
            "cases": observations,
            "projections": projections,
        }

    def compare(self, payload):
        return reference.compare_native(REPO, payload, self.outcomes, self.shapes)

    def test_handwritten_reader_control_is_accepted(self):
        result = self.compare(deepcopy(self.control_payload))
        self.assertEqual(result["matched_cases"], 22)
        self.assertEqual(len(result["projections"]), 2)

    def test_empty_or_duplicate_log_is_rejected(self):
        marker = (reference.MARKER + json.dumps(self.control_payload) + "\n").encode()
        for log in [b"", b"test result: ok. 0 passed\n", marker + marker]:
            with self.subTest(length=len(log)), self.assertRaises(ValueError):
                reference.read_native_observation(log, REPO)

    def test_native_marker_requires_semantic_suite_context(self):
        header = b"Running tests/semantic_validation.rs (/tmp/semantic_validation-test)\n"
        marker = (reference.MARKER + json.dumps(self.control_payload) + "\n").encode()
        summary = b"test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n"
        self.assertEqual(
            reference.read_native_observation(header + marker + summary, REPO),
            self.control_payload,
        )
        for log in [
            marker + header + summary,
            header + summary + marker,
            header.replace(b"semantic_validation.rs", b"interchange_contracts.rs") + marker,
            header + b"Doc-tests align\n" + marker,
        ]:
            with self.subTest(log_prefix=log[:80]), self.assertRaisesRegex(ValueError, "outside"):
                reference.read_native_observation(log, REPO)

    def test_payload_cannot_replace_actual_native_suite_inventory(self):
        marker = (reference.MARKER + json.dumps(self.control_payload) + "\n").encode()
        with self.assertRaises(ValueError):
            reference.verify_native_execution(REPO, marker, {"suites": {}})

    def test_wrong_source_backend_or_inventory_is_rejected(self):
        mutations = [
            lambda p: p["bindings"].update(interchange_source_sha256="0" * 64),
            lambda p: p.update(backend_revision="unqualified"),
            lambda p: p.update(profile="different-profile"),
            lambda p: p["cases"].pop(),
            lambda p: p["cases"].__setitem__(1, deepcopy(p["cases"][0])),
        ]
        for mutate in mutations:
            payload = deepcopy(self.control_payload)
            mutate(payload)
            with self.subTest(mutation=mutate), self.assertRaises(ValueError):
                self.compare(payload)

    def test_changed_input_or_bypassed_validation_is_rejected(self):
        payload = deepcopy(self.control_payload)
        payload["cases"][0]["input_sha256"] = "0" * 64
        with self.assertRaises(ValueError):
            self.compare(payload)
        # A backend that only parses and labels every well-formed graph as
        # conforming must fail on the independently specified missing method.
        payload = deepcopy(self.control_payload)
        negative = next(case for case in payload["cases"] if case["id"] == "missing_method")
        negative["outcome"] = {"status": "conforming", "violations": 0}
        with self.assertRaisesRegex(ValueError, "disagreement"):
            self.compare(payload)

    def test_shape_conformance_does_not_hide_lost_provenance_or_direction(self):
        from rdflib import URIRef

        subject = URIRef("urn:align:assertion:map-a-b")
        source = URIRef("urn:align:v1:source")
        target = URIRef("urn:align:v1:target")
        provenance = URIRef("http://www.w3.org/ns/prov#wasDerivedFrom")
        for mutation in ["provenance_removed", "direction_reversed"]:
            payload = deepcopy(self.control_payload)
            projection = payload["projections"][0]
            graph = reference.parse_turtle(projection["rdf_turtle"])
            if mutation == "provenance_removed":
                graph.remove((subject, provenance, None))
            else:
                left = graph.value(subject, source)
                right = graph.value(subject, target)
                graph.set((subject, source, right))
                graph.set((subject, target, left))
            self.assertEqual(reference.validate_graph(graph, self.shapes)["status"], "conforming")
            projection["rdf_turtle"] = graph.serialize(format="turtle")
            projection["rdf_sha256"] = reference.digest(projection["rdf_turtle"].encode())
            with self.subTest(mutation=mutation), self.assertRaisesRegex(ValueError, "RDF direction"):
                self.compare(payload)

    def test_inconsistent_native_violation_count_is_rejected(self):
        for invalid in [True, -1, 1]:
            payload = deepcopy(self.control_payload)
            payload["cases"][0]["outcome"]["violations"] = invalid
            with self.subTest(count=invalid), self.assertRaises(ValueError):
                self.compare(payload)


if __name__ == "__main__":
    unittest.main()
