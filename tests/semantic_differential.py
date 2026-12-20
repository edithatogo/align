"""Bounded RDFLib/pySHACL reference for Align's fixed documentary profile.

Output is raw test evidence for the existing collector, not an acceptance receipt.
No native execution is inferred from --python-only or from a synthetic log.
"""

from __future__ import annotations

import argparse
from collections import Counter
from datetime import datetime, timezone
import hashlib
import importlib.util
from importlib.metadata import version
import json
from pathlib import Path
import platform
import sys


MARKER = "ALIGN_SEMANTIC_DIFFERENTIAL_V1="
PINS = {
    "html5rdf": "1.2.1",
    "owlrl": "7.6.2",
    "packaging": "26.4",
    "prettytable": "3.19.0",
    "pyparsing": "3.3.4",
    "pyshacl": "0.40.2",
    "rdflib": "7.6.0",
    "wcwidth": "0.9.6",
}
FIXTURE_DIR = Path("tests/fixtures/interchange/differential")
BINDING_PATHS = {
    "base_fixture_sha256": Path("tests/fixtures/interchange/valid.ttl"),
    "fixture_manifest_sha256": FIXTURE_DIR / "cases.json",
    "shape_fixture_sha256": FIXTURE_DIR / "documentary-shapes.ttl",
    "projection_fixture_sha256": FIXTURE_DIR / "projection.ttl",
    "interchange_source_sha256": Path("src/interchange.rs"),
    "native_test_source_sha256": Path("tests/semantic_validation.rs"),
    "support_source_sha256": Path("tests/support/mod.rs"),
}


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def bindings(repo: Path) -> dict[str, str]:
    return {name: digest((repo / path).read_bytes()) for name, path in BINDING_PATHS.items()}


def load_fixture_inputs(repo: Path) -> tuple[list[dict], str]:
    manifest = json.loads((repo / FIXTURE_DIR / "cases.json").read_text())
    require(set(manifest) == {"fixture_version", "cases"}, "unexpected fixture fields")
    require(manifest["fixture_version"] == 1, "unsupported fixture version")
    cases = manifest["cases"]
    require(len(cases) == 22, "empty or changed fixture inventory")
    require(len({case["id"] for case in cases}) == len(cases), "duplicate fixture identity")
    require(
        Counter(case["expected"] for case in cases)
        == {"conforming": 4, "nonconforming": 17, "parse_error": 1},
        "changed expected-outcome inventory",
    )
    base = (repo / BINDING_PATHS["base_fixture_sha256"]).read_text()
    for case in cases:
        require(
            not set(case) - {"id", "expected", "edits", "input", "required_result"},
            "unexpected case fields",
        )
        require(("input" in case) != ("edits" in case), "ambiguous case input")
        text = case.get("input", base)
        for edit in case.get("edits", []):
            require(set(edit) == {"old", "new"}, "unexpected edit fields")
            require(bool(edit["old"]) and text.count(edit["old"]) == 1, "fixture edit drift")
            text = text.replace(edit["old"], edit["new"], 1)
        require(0 < len(text.encode()) <= 8192, "fixture byte bound")
        case["text"] = text
        case["input_sha256"] = digest(text.encode())
    shapes = (repo / FIXTURE_DIR / "documentary-shapes.ttl").read_text()
    source = (repo / "src/interchange.rs").read_text()
    marker = 'const DOCUMENTARY_SHAPES: &str = r#"'
    require(source.count(marker) == 1, "fixed native shape marker changed")
    literal = source.split(marker, 1)[1].split('"#;', 1)[0]
    require(literal.strip() == shapes.strip(), "fixed native/reference shape drift")
    return cases, shapes


def parse_turtle(text: str):
    from rdflib import Graph

    return Graph().parse(data=text, format="turtle", publicID="urn:align:test:base")


def validate_graph(graph, shapes):
    from pyshacl import validate
    from rdflib import Graph
    from rdflib.namespace import RDF, SH

    conforms, report, report_text = validate(
        graph,
        shacl_graph=shapes,
        inference="none",
        advanced=False,
        js=False,
        do_owl_imports=False,
        iterate_rules=False,
        sparql_mode=False,
        meta_shacl=False,
        inplace=False,
        abort_on_first=False,
        allow_infos=False,
        allow_warnings=False,
        max_validation_depth=15,
        debug=False,
    )
    require(type(conforms) is bool, "non-boolean reference conformance")
    require(isinstance(report, Graph), "reference validation failed without an RDF report")
    roots = list(report.subjects(RDF.type, SH.ValidationReport))
    require(len(roots) == 1, "missing or ambiguous reference report")
    violations = len(list(report.objects(roots[0], SH.result)))
    require(conforms == (violations == 0), "reference report contradicts conformance")
    details = [
        {
            "focus": str(report.value(result, SH.focusNode)),
            "path": str(report.value(result, SH.resultPath)),
            "component": str(report.value(result, SH.sourceConstraintComponent)),
        }
        for result in report.subjects(RDF.type, SH.ValidationResult)
    ]
    return {
        "status": "conforming" if conforms else "nonconforming",
        "violations": violations,
        "details": details,
        "report_text": report_text,
        "report_turtle": report.serialize(format="turtle"),
    }


def reference_case(case: dict, shapes) -> dict:
    from rdflib.exceptions import ParserError

    try:
        graph = parse_turtle(case["text"])
    except (SyntaxError, ParserError) as error:
        outcome = {"status": "parse_error", "error_type": type(error).__name__}
    else:
        outcome = validate_graph(graph, shapes)
        outcome["data_triples"] = len(graph)
    require(outcome["status"] == case["expected"], f"reference expectation: {case['id']}")
    if "required_result" in case:
        require(
            case["required_result"] in outcome.get("details", []),
            f"missing independent path/component/focus: {case['id']}",
        )
    return {"id": case["id"], "input_sha256": case["input_sha256"], "outcome": outcome}


def load_native_reader(repo: Path):
    path = repo / "scripts/native_assurance.py"
    spec = importlib.util.spec_from_file_location("align_native_assurance", path)
    require(spec is not None and spec.loader is not None, "native evidence reader unavailable")
    reader = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(reader)
    return reader


def read_native_observation(log: bytes, repo: Path) -> dict:
    require(len(log) <= 16 * 1024 * 1024, "native log byte bound")
    text = log.decode("utf-8")
    require(text.count(MARKER) == 1, "missing or duplicate native observation")
    reader = load_native_reader(repo)
    current = None
    observation = None
    for line in text.splitlines():
        if "Running " in line or "Doc-tests " in line:
            match = reader.SUITE_START.search(line)
            current = match.group(1) if match else None
        if MARKER in line:
            require(current == "semantic_validation", "semantic observation outside its native suite")
            observation = json.loads(line.split(MARKER, 1)[1])
        if line.strip().startswith("test result:"):
            current = None
    require(observation is not None, "missing native semantic observation")
    return observation


def verify_native_execution(repo: Path, log: bytes, inventory: dict) -> dict:
    """Reuse the collector's complete all-feature inventory/result reader."""
    return load_native_reader(repo).rust_results(log.decode("utf-8"), inventory)


def expected_projection(repo: Path, document_sha256: str, review_state: str):
    require(review_state in {"proposed", "documentary_reviewed"}, "unexpected review state")
    require(
        len(document_sha256) == 64 and all(c in "0123456789abcdef" for c in document_sha256),
        "invalid document digest",
    )
    template = (repo / FIXTURE_DIR / "projection.ttl").read_text()
    values = {
        "DOCUMENT_SHA256": document_sha256,
        "CONFIGURATION_SHA256": digest(b"synthetic-config-v1"),
        "REVIEW_STATE": review_state,
    }
    for name, value in values.items():
        require(template.count(name) == 1, "projection template drift")
        template = template.replace(name, value, 1)
    return parse_turtle(template)


def compare_native(repo: Path, payload: dict, reference: list[dict], shapes) -> dict:
    from rdflib.compare import isomorphic

    require(payload["profile"] == "shacl-rec-2017-07-20", "native profile mismatch")
    require(payload["backend_revision"] == "purrdf.5.1.2", "native backend mismatch")
    require(payload["bindings"] == bindings(repo), "native source or fixture mismatch")
    observed = payload["cases"]
    require(len(observed) == len(reference), "native case inventory mismatch")
    require(len({case["id"] for case in observed}) == len(observed), "duplicate native case")
    observed = {case["id"]: case for case in observed}
    require(set(observed) == {case["id"] for case in reference}, "native case identity mismatch")
    for case in reference:
        native = observed[case["id"]]
        require(native["input_sha256"] == case["input_sha256"], "native input digest mismatch")
        outcome = native["outcome"]
        require(
            outcome["status"] == case["outcome"]["status"],
            f"native/reference disagreement: {case['id']}",
        )
        if outcome["status"] == "parse_error":
            require(outcome.get("error_code") == "invalid_rdf", "native parse-error mismatch")
        else:
            count = outcome.get("violations")
            require(type(count) is int and count >= 0, "invalid native violation count")
            require((count == 0) == (outcome["status"] == "conforming"), "native report mismatch")

    projections = payload["projections"]
    require(
        len(projections) == 2
        and {item["review_state"] for item in projections}
        == {"proposed", "documentary_reviewed"},
        "projection inventory mismatch",
    )
    require(
        len({item["canonical_json"] for item in projections}) == 1,
        "review projection changed canonical data",
    )
    projection_results = []
    for item in projections:
        canonical = item["canonical_json"]
        json.loads(canonical)
        require(digest(canonical.encode()) == item["document_sha256"], "canonical digest mismatch")
        turtle = item["rdf_turtle"]
        require(digest(turtle.encode()) == item["rdf_sha256"], "projection digest mismatch")
        actual = parse_turtle(turtle)
        expected = expected_projection(repo, item["document_sha256"], item["review_state"])
        require(isomorphic(actual, expected), "RDF direction, provenance or field mismatch")
        require(validate_graph(actual, shapes)["status"] == "conforming", "invalid exported RDF")
        require(
            isomorphic(actual, parse_turtle(actual.serialize(format="turtle"))),
            "RDFLib Turtle round-trip mismatch",
        )
        projection_results.append(
            {
                "review_state": item["review_state"],
                "triples": len(actual),
                "rdf_sha256": item["rdf_sha256"],
                "graph_equal_to_independent_fixture": True,
                "reference_conforming": True,
            }
        )
    return {"status": "differential_pass", "matched_cases": len(reference), "projections": projection_results}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument("--output", type=Path, required=True)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--python-only", action="store_true")
    mode.add_argument("--native-log", type=Path)
    parser.add_argument("--native-inventory", type=Path)
    args = parser.parse_args(argv)
    repo = args.repo.resolve()
    output = args.output.resolve()
    require(not output.is_relative_to(repo), "evidence must be outside the source checkout")
    require(not output.exists(), "refusing to overwrite evidence")
    require(
        bool(args.native_log) == bool(args.native_inventory),
        "comparison requires both the native all-feature log and its collected inventory",
    )
    record = {
        "scope": "synthetic fixed-profile test evidence; not an acceptance receipt",
        "mode": "python_only" if args.python_only else "compare_native_log",
        "started_at": datetime.now(timezone.utc).isoformat(),
        "python": platform.python_version(),
        "argv": sys.argv if argv is None else argv,
        "status": "failed",
        "native_comparison": {"status": "not_observed"},
        "cases": [],
    }
    code = 1
    try:
        require(platform.python_version() == "3.15.1", "unqualified Python reference runtime")
        actual_versions = {name: version(name) for name in PINS}
        record["packages"] = actual_versions
        require(actual_versions == PINS, "unqualified reference dependency versions")
        before = bindings(repo)
        record["bindings"] = before
        record["driver_sha256"] = digest(Path(__file__).read_bytes())
        record["requirements_sha256"] = digest(
            (repo / "tests/requirements-semantic-reference.lock").read_bytes()
        )
        cases, shape_text = load_fixture_inputs(repo)
        shapes = parse_turtle(shape_text)
        for case in cases:
            record["cases"].append(reference_case(case, shapes))
        # Check the separately authored projection oracle itself in reference-only mode.
        for state in ["proposed", "documentary_reviewed"]:
            graph = expected_projection(repo, "a" * 64, state)
            require(validate_graph(graph, shapes)["status"] == "conforming", "invalid projection oracle")
        if args.native_log:
            raw = args.native_log.read_bytes()
            inventory_raw = args.native_inventory.read_bytes()
            record["native_log_sha256"] = digest(raw)
            record["native_inventory_sha256"] = digest(inventory_raw)
            record["native_reader_sha256"] = digest(
                (repo / "scripts/native_assurance.py").read_bytes()
            )
            record["native_execution"] = verify_native_execution(
                repo, raw, json.loads(inventory_raw)
            )
            record["native_comparison"] = compare_native(
                repo, read_native_observation(raw, repo), record["cases"], shapes
            )
            record["status"] = "differential_pass"
        else:
            record["status"] = "python_reference_pass"
        require(bindings(repo) == before, "source or fixture changed during observation")
        code = 0
    except Exception as error:
        record["status"] = "failed"
        record["error"] = {"type": type(error).__name__, "message": str(error)}
    record["finished_at"] = datetime.now(timezone.utc).isoformat()
    output.parent.mkdir(parents=True, exist_ok=True)
    with output.open("x", encoding="utf-8") as stream:
        json.dump(record, stream, indent=2)
        stream.write("\n")
    print(json.dumps({"status": record["status"], "cases": len(record["cases"]), "output": str(output)}))
    return code


if __name__ == "__main__":
    raise SystemExit(main())
