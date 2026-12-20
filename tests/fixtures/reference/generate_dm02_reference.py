"""Replay the unchanged public Python disposition function on all Boolean inputs.

The complete provider source is retained unchanged for attribution and identity.
Only its dependency-free gate_disposition function is compiled and executed.
This is function-level replay, not qualification of the provider's whole module.
"""

from __future__ import annotations

import argparse
import ast
import hashlib
import json
from pathlib import Path
from typing import Literal


ROOT = Path(__file__).resolve().parent
SOURCE_SHA256 = "0da967a05bb9c00f24beea2b5788dddfdafe72b1c86f3aba8bd61347f1f27118"
LICENSE_SHA256 = "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30"
REVISION = "379669bbe71495bae9542cd4afa04dbd3edf7afc"
BIT_ORDER = (
    "hard_review",
    "source_conflict",
    "privacy_veto",
    "authority_veto",
    "all_required_valid",
    "calibrated",
    "uncertain",
    "eligible_continue",
)


def checked_bytes(name: str, expected: str) -> bytes:
    content = (ROOT / name).read_bytes()
    if hashlib.sha256(content).hexdigest() != expected:
        raise ValueError(f"Reference identity changed: {name}")
    return content


def reference_function():
    """Return only the unchanged, hash-verified original disposition function."""

    source = checked_bytes("rcagent_dm02.py", SOURCE_SHA256)
    checked_bytes("LICENSE-rcagent.txt", LICENSE_SHA256)
    parsed = ast.parse(source, filename="rcagent_dm02.py")
    functions = [
        node
        for node in parsed.body
        if isinstance(node, ast.FunctionDef) and node.name == "gate_disposition"
    ]
    if len(functions) != 1:
        raise ValueError("Expected exactly one original disposition function")
    function = functions[0]
    if tuple(arg.arg for arg in function.args.kwonlyargs) != BIT_ORDER:
        raise ValueError("Reference input contract changed")
    # Retain the original AST without rewriting its logic or defaults. Every
    # caller supplies all flags explicitly, so the original defaults are unused.
    module = ast.Module(body=[function], type_ignores=[])
    namespace = {"Literal": Literal, "bool": bool, "__builtins__": {}}
    exec(compile(module, "rcagent_dm02.py:gate_disposition", "exec"), namespace)
    return namespace["gate_disposition"]


def table() -> dict:
    gate = reference_function()
    cases = []
    for bits in range(256):
        flags = {name: bool(bits & (1 << index)) for index, name in enumerate(BIT_ORDER)}
        cases.append({"bits": bits, "expected": gate(**flags)})
    return {
        "schema_version": 1,
        "scope": "public_original_disposition_function_only",
        "method_revision": REVISION,
        "source_sha256": SOURCE_SHA256,
        "bit_order": list(BIT_ORDER),
        "cases": cases,
    }


def encoded() -> str:
    return json.dumps(table(), indent=2, sort_keys=True, allow_nan=False) + "\n"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="compare the retained truth table")
    args = parser.parse_args()
    expected = encoded()
    if args.check:
        if (ROOT / "dm02_truth_table.json").read_text(encoding="utf-8") != expected:
            raise SystemExit("The retained public reference truth table differs")
        print("Verified unchanged public reference source and all 256 disposition cases")
    else:
        print(expected, end="")


if __name__ == "__main__":
    main()
