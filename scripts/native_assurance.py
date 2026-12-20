#!/usr/bin/env python3
"""Validate native test and coverage outputs collected by the shared harness.

Command execution, deadlines, bounded logs, source identities and the canonical
receipt remain with scripts/verify.py and its pinned collector.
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
)


def rust_inventory(text: str) -> dict:
    suites = {}
    current = None
    for line in text.splitlines():
        match = re.search(r"Running tests/([A-Za-z0-9_-]+)\.rs \(", line)
        if match:
            current = match.group(1)
        match = re.fullmatch(r"(\d+) tests?, \d+ benchmarks?", line.strip())
        if match:
            if current is None or current in suites:
                raise ValueError("ambiguous native suite inventory")
            suites[current] = int(match.group(1))
            current = None
    if set(suites) != set(REQUIRED_SUITES) or not all(suites.values()):
        raise ValueError("missing or empty required native suite")
    return {"suites": suites, "tests": sum(suites.values())}


def rust_results(text: str, inventory: dict, *, minimal: bool = False) -> dict:
    expected = inventory.get("suites") if isinstance(inventory, dict) else None
    if (not isinstance(expected, dict) or set(expected) != set(REQUIRED_SUITES)
            or any(type(count) is not int or count <= 0 for count in expected.values())
            or type(inventory.get("tests")) is not int
            or inventory["tests"] != sum(expected.values())):
        raise ValueError("missing or invalid native test inventory")
    expected = dict(expected)
    if minimal:
        expected["bridge_contracts"] = 0
    suites = {}
    current = None
    passed = failed = ignored = filtered = 0
    for line in text.splitlines():
        if "Running " in line or "Doc-tests " in line:
            match = re.search(r"Running tests/([A-Za-z0-9_-]+)\.rs \(", line)
            current = match.group(1) if match else None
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
    permitted_empty = {"bridge_contracts"} if minimal else set()
    if (not passed or not set(REQUIRED_SUITES) <= suites.keys()
            or any(count == 0 and name not in permitted_empty for name, count in suites.items())):
        raise ValueError("missing or empty native test result")
    if any(suites[name] != count for name, count in expected.items()):
        raise ValueError("native test results differ from the collected suite inventory")
    return {"suites": suites, "passed": passed, "failed": failed, "ignored": ignored, "filtered": filtered,
            "feature_set": "minimal" if minimal else "all"}


def python_results(text: str) -> dict:
    counts = re.findall(r"^Ran (\d+) tests? in ", text, re.M)
    if (not counts or int(counts[-1]) == 0 or "\nFAILED" in text
            or re.search(r"\b(?:skipped|expected failures|unexpected successes)=[1-9]", text)):
        raise ValueError("missing, failed or skipped retained-reference tests")
    return {"tests": int(counts[-1])}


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
    parser.add_argument("mode", choices=("inventory", "rust-tests", "python-tests", "coverage"))
    parser.add_argument("--input", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument("--normalized", type=Path)
    parser.add_argument("--inventory", type=Path)
    parser.add_argument("--minimal", action="store_true")
    args = parser.parse_args()
    try:
        if args.mode == "coverage":
            if args.normalized is None:
                raise ValueError("normalized coverage output is required")
            result = lcov_inventory(args.input, args.root, args.normalized)
        else:
            text = args.input.read_text(encoding="utf-8", errors="replace")
            if args.mode == "inventory":
                result = rust_inventory(text)
            elif args.mode == "rust-tests":
                if args.inventory is None:
                    raise ValueError("native test inventory is required")
                inventory = json.loads(args.inventory.read_text(encoding="utf-8"))
                result = rust_results(text, inventory, minimal=args.minimal)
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
