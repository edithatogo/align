#!/usr/bin/env python3
"""Exercise Align's synthetic inputs through the pinned canonical research verifier.

This is a consumer fixture, not a replacement receipt schema or experiment runner.
The normal mode writes only a temporary external bundle and prints test outcomes.
"""
from __future__ import annotations

import argparse
import copy
from datetime import datetime, timezone
import hashlib
import importlib.util
import json
from pathlib import Path
import platform
import subprocess
import tempfile

STANDARDS_REVISION = "d88303bf133e887c68a05602c462b5f8fd3f894e"
FIXTURES = Path(__file__).resolve().parent


def load_shared(root: Path):
    root = root.resolve()
    revision = subprocess.check_output(
        ["git", "-C", str(root), "rev-parse", "HEAD"], text=True
    ).strip()
    if revision != STANDARDS_REVISION:
        raise ValueError("unreviewed research evidence producer")
    for relative in (
        "scripts/research_evidence.py",
        "schemas/research-evidence-run.schema.json",
    ):
        committed = subprocess.check_output(
            ["git", "-C", str(root), "show", f"{STANDARDS_REVISION}:{relative}"]
        )
        if (root / relative).read_bytes() != committed:
            raise ValueError("changed research evidence producer")
    spec = importlib.util.spec_from_file_location(
        "align_pinned_research_evidence", root / "scripts/research_evidence.py"
    )
    if spec is None or spec.loader is None:
        raise ValueError("research evidence producer unavailable")
    shared = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(shared)
    return shared


def run_checks(shared, source_revision: str):
    with tempfile.TemporaryDirectory(prefix="align-research-contract-") as temporary:
        root = Path(temporary)
        for name in (
            "engineering_cases.json",
            "model_negatives.json",
            "research_definition.json",
            "research_pipeline.json",
        ):
            (root / name).write_bytes((FIXTURES / name).read_bytes())
        (root / "environment.json").write_text(
            json.dumps({
                "scope": "synthetic canonical consumer contract",
                "python": platform.python_version(),
                "standards_revision": STANDARDS_REVISION,
            }, sort_keys=True) + "\n",
            encoding="utf-8",
        )
        graph = shared.load_json(root / "research_pipeline.json")
        rendered = shared.render_pipeline(graph)
        if rendered != shared.render_pipeline(graph):
            raise AssertionError("nondeterministic shared renderer")
        for name, content in zip(
            ("pipeline.bpmn", "pipeline.mmd", "lineage.mmd"), rendered, strict=True
        ):
            (root / name).write_text(content, encoding="utf-8")

        def reference(role, name):
            return {
                "role": role,
                "locator": name,
                "revision": "align-engineering-fixture-v1",
                "sha256": hashlib.sha256((root / name).read_bytes()).hexdigest(),
                "retention": "ephemeral",
            }

        definition = {
            "repository": "edithatogo/align",
            "source_revision": source_revision,
            "protocol": reference("protocol", "research_definition.json"),
            "inputs": [
                reference("documentary-cases", "engineering_cases.json"),
                reference("model-negatives", "model_negatives.json"),
            ],
            "pipeline": reference("pipeline", "research_pipeline.json"),
            "environment": reference("environment", "environment.json"),
            "parameters": reference("parameters", "research_definition.json"),
        }
        unavailable = {
            "role": "scientific-execution",
            "retention": "not_applicable",
            "reason": "Synthetic envelope fixture; no model or scientific experiment was run.",
        }
        record = {
            "schema_version": 1,
            "experiment_id": "align-engineering-contract-fixture",
            "record_mode": "retrospective",
            "definition": definition,
            "run_id": shared.definition_id(definition),
            "attempt": {
                "id": "fixture-attempt-1",
                "observed_at": datetime.now(timezone.utc).isoformat(),
                "execution_status": "not_run",
                "scientific_status": "not_assessed",
                "publication_status": "not_published",
                "evidence": [unavailable],
                "outputs": [{
                    **unavailable,
                    "role": "scientific-results",
                }],
                "limitations": [
                    "Authored synthetic consumer-contract test, not independent scientific evidence.",
                    "Source revision is caller-supplied and must be independently bound by the verification harness.",
                    "Temporary artifacts are not durable preservation or an archival transfer.",
                ],
            },
            "diagrams": {
                "bpmn": reference("bpmn", "pipeline.bpmn"),
                "mermaid": reference("mermaid", "pipeline.mmd"),
                "erd": reference("erd", "lineage.mmd"),
            },
        }
        shared.validate(record)
        verified = shared.verify_artifacts(record, root)
        if not verified["definition_identity_verified"] or not verified["local_artifacts"]:
            raise AssertionError("canonical local artifact check did not execute")
        if verified["producer_authentication_verified"] or verified["scientific_status_verified"]:
            raise AssertionError("fixture acquired unsupported authority")

        second = copy.deepcopy(record)
        second["attempt"]["id"] = "fixture-attempt-2"
        shared.validate(second)
        again = shared.verify_artifacts(second, root)
        if second["run_id"] != record["run_id"] or again["envelope_sha256"] == verified["envelope_sha256"]:
            raise AssertionError("run and attempt identity were conflated")

        changed = copy.deepcopy(record)
        changed["definition"]["parameters"]["sha256"] = hashlib.sha256(
            b"a different predeclared configuration"
        ).hexdigest()
        try:
            shared.validate(changed)
        except ValueError:
            pass
        else:
            raise AssertionError("definition changed under an old run identity")
        changed["run_id"] = shared.definition_id(changed["definition"])
        shared.validate(changed)
        if changed["run_id"] == record["run_id"]:
            raise AssertionError("new definition retained the old identity")
        try:
            shared.verify_artifacts(changed, root)
        except ValueError:
            pass
        else:
            raise AssertionError("declared identity substituted for actual artifact bytes")

        withheld = copy.deepcopy(record)
        withheld["definition"]["inputs"] = [{
            "role": "restricted-input",
            "retention": "withheld",
            "reason": "No restricted asset is included in this public fixture.",
        }]
        withheld["run_id"] = shared.definition_id(withheld["definition"])
        shared.validate(withheld)
        withheld["definition"]["inputs"][0]["sha256"] = "a" * 64
        withheld["run_id"] = shared.definition_id(withheld["definition"])
        try:
            shared.validate(withheld)
        except ValueError:
            pass
        else:
            raise AssertionError("withheld reference disclosed an identity")
        return record


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--standards-root", type=Path, required=True)
    parser.add_argument("--source-revision", required=True)
    args = parser.parse_args()
    try:
        shared = load_shared(args.standards_root)
        run_checks(shared, args.source_revision)
    except (AssertionError, ImportError, OSError, ValueError, subprocess.CalledProcessError):
        print("Canonical research consumer fixture failed.")
        return 1
    print("Canonical research consumer fixture passed; no scientific execution or admission.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
