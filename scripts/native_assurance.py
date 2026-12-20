#!/usr/bin/env python3
"""Validate native test and coverage outputs from the existing execution lanes.

Command execution, deadlines, bounded logs, source identities and the canonical
Linux receipt remain with scripts/verify.py and its pinned collector. The native
portability workflow uses the same result readers for its declared targets.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import re
import sys


REQUIRED_SUITES = (
    "contracts", "bridge_contracts", "evidence_contracts", "disposition_contracts",
    "evidence_retraction", "graph_contracts", "coverage_contracts", "parity",
    "consumer_contracts",
    "reference_contracts", "ingestion_contracts", "retrieval_contracts",
    "interchange_contracts", "semantic_validation", "evaluation_contracts", "model_contracts",
    "composition_contracts", "formal_contracts", "lineage_contracts", "incremental_parity",
    "property_contracts", "compatibility_contracts", "resource_contracts",
    "platform_contracts", "recovery_contracts", "logging_contracts",
)
PLATFORMS = ("linux", "macos", "windows")
ARCHITECTURES = ("x86_64", "aarch64")
SUITE_START = re.compile(r"Running tests[/\\]([A-Za-z0-9_-]+)\.rs \(")
UNSUPPORTED_BRIDGE_TEST = "optional_process_bridge_reports_unsupported_on_non_unix_targets"


def native_target(platform: str, architecture: str) -> None:
    if platform not in PLATFORMS or architecture not in ARCHITECTURES:
        raise ValueError("unknown native platform or architecture")


def rust_inventory(text: str, *, minimal: bool = False,
                   platform: str = "linux", architecture: str = "x86_64") -> dict:
    native_target(platform, architecture)
    suites = {}
    current = None
    for line in text.splitlines():
        match = SUITE_START.search(line)
        if match:
            current = match.group(1)
        match = re.fullmatch(r"(\d+) tests?, \d+ benchmarks?", line.strip())
        if match:
            if current is None or current in suites:
                raise ValueError("ambiguous native suite inventory")
            suites[current] = int(match.group(1))
            current = None
    bridge_empty = minimal or platform == "windows"
    permitted_empty = {"bridge_contracts"} if bridge_empty else set()
    if (set(suites) != set(REQUIRED_SUITES)
            or any(count == 0 and name not in permitted_empty for name, count in suites.items())):
        raise ValueError("missing or empty required native suite")
    if bridge_empty and suites["bridge_contracts"] != 0:
        raise ValueError("disabled or unsupported process bridge unexpectedly collected tests")
    return {"suites": suites, "tests": sum(suites.values()),
            "feature_set": "minimal" if minimal else "all",
            "platform": platform, "architecture": architecture}


def rust_results(text: str, inventory: dict, *, minimal: bool = False,
                 platform: str = "linux", architecture: str = "x86_64") -> dict:
    native_target(platform, architecture)
    expected = inventory.get("suites") if isinstance(inventory, dict) else None
    bridge_empty = minimal or platform == "windows"
    permitted_empty = {"bridge_contracts"} if bridge_empty else set()
    if (not isinstance(expected, dict) or set(expected) != set(REQUIRED_SUITES)
            or any(type(count) is not int or count < 0 or (count == 0 and name not in permitted_empty)
                   for name, count in expected.items())
            or type(inventory.get("tests")) is not int
            or inventory["tests"] != sum(expected.values())
            or inventory.get("feature_set") != ("minimal" if minimal else "all")
            or inventory.get("platform") != platform
            or inventory.get("architecture") != architecture
            or (bridge_empty and expected["bridge_contracts"] != 0)):
        raise ValueError("missing or invalid native test inventory")
    expected = dict(expected)
    suites = {}
    current = None
    passed = failed = ignored = filtered = 0
    executed_targets = []
    unsupported_bridge_passed = False
    for line in text.splitlines():
        if "Running " in line or "Doc-tests " in line:
            match = SUITE_START.search(line)
            current = match.group(1) if match else None
        if "ALIGN_EXECUTED_TARGET " in line:
            target = re.search(r"ALIGN_EXECUTED_TARGET os=(\w+) arch=(\w+)(?=\s|$)", line)
            if current != "platform_contracts" or target is None:
                raise ValueError("invalid executed native target evidence")
            executed_targets.append(target.groups())
        if current == "platform_contracts" and line.strip() == f"test {UNSUPPORTED_BRIDGE_TEST} ... ok":
            unsupported_bridge_passed = True
        match = re.search(r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out;", line)
        if match:
            count, errors, skips, excluded = map(int, match.groups()[1:])
            passed += count
            failed += errors
            ignored += skips
            filtered += excluded
            if match.group(1) != "ok" or errors or skips or excluded:
                raise ValueError("native tests failed or did not execute every case")
            if current is not None:
                if current in suites:
                    raise ValueError("duplicate native suite result")
                suites[current] = count
                current = None
    if (not passed or set(REQUIRED_SUITES) != suites.keys()
            or any(count == 0 and name not in permitted_empty for name, count in suites.items())):
        raise ValueError("missing or empty native test result")
    if any(suites[name] != count for name, count in expected.items()):
        raise ValueError("native test results differ from the collected suite inventory")
    if executed_targets != [(platform, architecture)]:
        raise ValueError("executed native target differs from the declared inventory")
    if platform == "windows" and not minimal and not unsupported_bridge_passed:
        raise ValueError("Windows process-bridge unsupported control did not pass")
    return {"suites": suites, "passed": passed, "failed": failed, "ignored": ignored, "filtered": filtered,
            "feature_set": "minimal" if minimal else "all",
            "platform": platform, "architecture": architecture,
            "process_bridge": "disabled" if minimal else "unsupported" if platform == "windows" else "tested"}


def python_results(text: str) -> dict:
    counts = re.findall(r"^Ran (\d+) tests? in ", text, re.M)
    if (not counts or int(counts[-1]) == 0 or "\nFAILED" in text
            or re.search(r"\b(?:skipped|expected failures|unexpected successes)=[1-9]", text)):
        raise ValueError("missing, failed or skipped retained-reference tests")
    return {"tests": int(counts[-1])}


def property_results(text: str, seed: int) -> dict:
    """Validate the completed, bounded generated cases printed by the native suite."""
    expected = {"roundtrip", "hypergraph", "coverage", "replay"}
    records = re.findall(r"ALIGN_PROPERTY_RESULT (\{[^\n]*\})", text)
    rows = [json.loads(record) for record in records]
    if (type(seed) is not int or not 0 < seed <= 2**32 - 1 or len(rows) != len(expected)
            or any(not isinstance(row, dict) or set(row) != {"name", "seed", "cases", "rejected"}
                   or not isinstance(row["name"], str) or row["name"] not in expected
                   or type(row["seed"]) is not int or row["seed"] != seed
                   or type(row["cases"]) is not int or row["cases"] != 128
                   or type(row["rejected"]) is not int or row["rejected"] != 0 for row in rows)
            or {row["name"] for row in rows} != expected):
        raise ValueError("missing or invalid completed property evidence")
    return {"seed": seed, "properties": sorted(rows, key=lambda row: row["name"]),
            "executed_cases": sum(row["cases"] for row in rows), "rejected": 0}


def lcov_inventory(path: Path, root: Path, normalized_path: Path) -> dict:
    """Retain raw measurement and normalize only sources in this checkout."""
    sources: dict[str, dict[int, int]] = {}
    current = None
    source_length = 0
    normalized = []
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith("SF:"):
            source = (root / line[3:]).resolve()
            if not source.is_relative_to(root.resolve()) or not source.is_file():
                raise ValueError("coverage source is not a file in the tested checkout")
            relative = source.relative_to(root.resolve()).as_posix()
            current = sources.setdefault(relative, {}) if relative.startswith("src/") else None
            source_length = len(source.read_text(encoding="utf-8").splitlines())
            line = f"SF:{relative}"
        elif line.startswith("DA:") and current is not None:
            number, hits, *_ = line[3:].split(",")
            number, hits = int(number), int(hits)
            if not 0 < number <= source_length or hits < 0:
                raise ValueError("invalid coverage line or hit count")
            current[number] = max(hits, current.get(number, 0))
        elif line == "end_of_record":
            current = None
        normalized.append(line)
    measured = {name: lines for name, lines in sources.items() if lines}
    found = sum(len(lines) for lines in measured.values())
    covered = sum(sum(hits > 0 for hits in lines.values()) for lines in measured.values())
    if not measured or not found or not covered:
        raise ValueError("coverage has no measured and exercised library lines")
    with normalized_path.open("x", encoding="utf-8") as stream:
        stream.write("\n".join(normalized) + "\n")
    return {"sources": sorted(measured), "lines_found": found, "lines_hit": covered,
            "line_coverage_percent": covered * 100 / found}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("inventory", "rust-tests", "python-tests", "properties", "coverage"))
    parser.add_argument("--input", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument("--normalized", type=Path)
    parser.add_argument("--inventory", type=Path)
    parser.add_argument("--minimal", action="store_true")
    parser.add_argument("--platform", choices=PLATFORMS, default="linux")
    parser.add_argument("--architecture", choices=ARCHITECTURES, default="x86_64")
    parser.add_argument("--seed", type=int)
    args = parser.parse_args()
    try:
        if args.mode == "coverage":
            if args.normalized is None:
                raise ValueError("normalized coverage output is required")
            result = lcov_inventory(args.input, args.root, args.normalized)
        else:
            text = args.input.read_text(encoding="utf-8", errors="replace")
            if args.mode == "inventory":
                result = rust_inventory(text, minimal=args.minimal,
                                        platform=args.platform, architecture=args.architecture)
            elif args.mode == "properties":
                result = property_results(text, args.seed)
            elif args.mode == "rust-tests":
                if args.inventory is None:
                    raise ValueError("native test inventory is required")
                inventory = json.loads(args.inventory.read_text(encoding="utf-8"))
                result = rust_results(text, inventory, minimal=args.minimal,
                                      platform=args.platform, architecture=args.architecture)
            else:
                result = python_results(text)
        with args.output.open("x", encoding="utf-8") as stream:
            json.dump(result, stream, indent=2, sort_keys=True, allow_nan=False)
            stream.write("\n")
    except (OSError, ValueError) as error:
        print(f"Native evidence validation failed: {error}", file=sys.stderr)
        return 1
    print(json.dumps(result, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
