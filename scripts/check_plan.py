#!/usr/bin/env python3
"""Check Align's plan links and traceability; delegate ownership/DAG to standards."""

from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys


REQUIRED_STANDARDS_SOURCES = frozenset({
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
})


def source_pins(root: Path, lock: dict) -> dict[str, str]:
    """Require every consumed producer source before any provisioning executes."""
    relative = "conductor/standards-source.sha256"
    if not isinstance(lock, dict) or lock.get("source_manifest") != relative:
        raise ValueError("invalid standards source manifest reference")
    path = root / relative
    if path.resolve(strict=True) != path.absolute():
        raise ValueError("linked standards source manifest")
    pins = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  ([A-Za-z0-9_./-]+)", line)
        if not match:
            raise ValueError("invalid standards source manifest record")
        digest, name = match.groups()
        parts = name.split("/")
        if any(part in {"", ".", ".."} for part in parts) or name in pins:
            raise ValueError("invalid or duplicate standards source path")
        pins[name] = digest
    missing = REQUIRED_STANDARDS_SOURCES - pins.keys()
    if missing:
        raise ValueError("required canonical source closure is absent from the manifest: " + ", ".join(sorted(missing)))
    return pins


def check_track_view(root: Path, expected: dict) -> None:
    """Check the existing six-column summary against its authoritative inputs."""
    text = (root / "conductor/tracks.md").read_text(encoding="utf-8")
    header = "| Track | Outcome | Prerequisites | Gate | Tasks | Requirements |"
    lines = text.splitlines()
    if lines.count(header) != 1:
        raise ValueError("missing or duplicate track view header")
    start = lines.index(header) + 1
    if start >= len(lines) or not re.fullmatch(r"\|(?::?-{3,}:?\|){6}", lines[start].replace(" ", "")):
        raise ValueError("malformed track view separator")
    observed = {}
    for line in lines[start + 1:]:
        if not line.startswith("|"):
            break
        cells = [value.strip() for value in line.split("|")[1:-1]] if line.endswith("|") else []
        identity = re.fullmatch(r"\[(A\d{2})\]\((?:tracks|archive)/[^)]+/plan\.md\)", cells[0]) if len(cells) == 6 else None
        if identity is None or identity[1] in observed:
            raise ValueError("malformed or duplicate track view row")
        code = identity[1]
        if code not in expected:
            raise ValueError("unknown track view identity")
        reference = expected[code]
        prerequisites = [] if cells[2] == "None" else cells[2].split(", ")
        requirements = cells[5].split(", ")
        if (cells[0] != reference["link"] or cells[1] != reference["title"] or cells[3] != reference["gate"]
                or cells[4] != str(reference["tasks"])
                or len(prerequisites) != len(set(prerequisites)) or set(prerequisites) != reference["prerequisites"]
                or len(requirements) != len(set(requirements)) or set(requirements) != reference["requirements"]):
            raise ValueError("track view drift: " + code)
        observed[code] = cells
    if observed.keys() != expected.keys():
        raise ValueError("track view inventory differs")
    totals = re.findall(r"^\*\*Total: (\d+) tracks and (\d+) acceptance tasks\.\*\*$", text, re.M)
    correct = (str(len(expected)), str(sum(value["tasks"] for value in expected.values())))
    if totals != [correct]:
        raise ValueError("track view total drift")


def check_contracts(root: Path) -> dict:
    conductor = root / "conductor"
    requirements = (conductor / "requirements.md").read_text()
    rows = re.findall(r"^\| ([MSCW]\d{2}) \| ([^|]+) \| (.+)$", requirements, re.M)
    ids = [row[0] for row in rows]
    if not ids or len(ids) != len(set(ids)):
        raise ValueError("missing or duplicate requirement IDs")
    dag = json.loads((conductor / "dependencies.json").read_text())
    milestones = {m["id"]: m for m in dag["milestones"]}
    if len(milestones) != len(dag["milestones"]):
        raise ValueError("duplicate milestone")
    owners_by_track = {code: set() for code in milestones}
    for identifier, _, row in rows:
        owners = set(re.findall(r"\bA\d{2}\b", row))
        if not owners <= milestones.keys() or (identifier[0] != "W" and not owners):
            raise ValueError(f"invalid requirement owners: {identifier}")
        for code in owners:
            owners_by_track[code].add(identifier)
    recipes = set(re.findall(r"^## (R\d{2})", (conductor / "acceptance-recipes.md").read_text(), re.M))
    task_ids, track_ids, track_views = set(), set(), {}
    track_dirs = [
        (section, folder)
        for section in ("tracks", "archive")
        if (conductor / section).is_dir()
        for folder in sorted((conductor / section).iterdir())
        if folder.is_dir()
    ]
    for section, folder in track_dirs:
        code = folder.name.split("-", 1)[0]
        if code in track_ids or code not in milestones:
            raise ValueError(f"invalid track: {folder.name}")
        if section == "archive" and milestones[code]["status"] != "complete":
            raise ValueError(f"non-complete track in archive: {folder.name}")
        track_ids.add(code)
        for name in ("index.md", "spec.md", "plan.md", "metadata.json"):
            if not (folder / name).is_file():
                raise ValueError(f"missing track context: {folder.name}/{name}")
        metadata = json.loads((folder / "metadata.json").read_text())
        if metadata.get("track_id") != folder.name:
            raise ValueError(f"metadata identity mismatch: {folder.name}")
        expected = {"planned": "new", "pending": "new", "in_progress": "in_progress", "complete": "completed", "blocked": "blocked"}
        if metadata.get("status") != expected.get(milestones[code]["status"]):
            raise ValueError(f"metadata view drift: {folder.name}")
        text = (folder / "plan.md").read_text()
        task_rows = re.findall(r"^- \[[ x!~-]\] \*\*(A\d{2}\.\d{2}) — .*\n  Deliver: (.+)\n  Verify: (.+)$", text, re.M)
        markers = re.findall(r"^\s*[-*+] \[[^\]]\] .*$", text, re.M)
        if not task_rows or len(task_rows) != len(markers):
            raise ValueError(f"missing or malformed executable task: {folder.name}")
        for identifier, _, verify in task_rows:
            if not identifier.startswith(code + ".") or identifier in task_ids:
                raise ValueError(f"invalid task ID: {identifier}")
            task_ids.add(identifier)
            used = set(re.findall(r"\bR\d{2}\b", verify))
            if not used or not used <= recipes:
                raise ValueError(f"unknown acceptance recipe: {identifier}")
        declared = set(re.findall(r"\b[MSC]\d{2}\b", text.split("## Phase", 1)[0]))
        if not declared or declared != owners_by_track[code]:
            raise ValueError(f"requirement ownership drift: {folder.name}")
        title = re.match(rf"# {code} — (.+)\n", text)
        gate = re.search(r"^Gate: ([^.]+)\.", text, re.M)
        if title is None or gate is None:
            raise ValueError(f"missing track title or gate: {folder.name}")
        track_views[code] = {"link": f"[{code}]({section}/{folder.name}/plan.md)",
                             "title": title[1], "gate": gate[1], "tasks": len(task_rows),
                             "prerequisites": set(milestones[code]["requires"]),
                             "requirements": owners_by_track[code]}
    if track_ids != milestones.keys():
        raise ValueError("DAG and track inventory differ")
    # Core delivery must not accidentally depend on whole optional research tracks.
    optional = {"A05", "A06", "A09", "A10", "A11", "A12", "A14"}
    for release in ("A08", "A13", "A15"):
        pending, seen = [release], set()
        while pending:
            node = pending.pop()
            if node in seen:
                continue
            if node not in milestones:
                raise ValueError(f"unknown prerequisite: {node}")
            seen.add(node)
            pending.extend(milestones[node]["requires"])
        if seen & optional:
            raise ValueError(f"optional research blocks core: {release}")
    check_track_view(root, track_views)
    for path in [root / "README.md", root / "AGENTS.md", *conductor.rglob("*.md")]:
        for target in re.findall(r"\[[^\]]*\]\(([^)]+)\)", path.read_text()):
            if "://" in target or target.startswith(("#", "mailto:")):
                continue
            relative = target.split("#", 1)[0]
            resolved = (path.parent / relative).resolve()
            if not resolved.is_relative_to(root.resolve()) or not resolved.is_file():
                raise ValueError(f"broken local link: {path.relative_to(root)} -> {target}")
    return {"tracks": len(track_ids), "tasks": len(task_ids), "requirements": len(ids)}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--standards-root", required=True, type=Path)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    try:
        lock = json.loads((root / "conductor/standards-lock.json").read_text())
        standards_root = args.standards_root.absolute()
        if standards_root.resolve(strict=True) != standards_root:
            raise ValueError("linked standards source directory")
        for relative, expected in source_pins(root, lock).items():
            path = standards_root / relative
            if (not path.resolve(strict=True).is_relative_to(standards_root)
                    or path.resolve(strict=True) != path
                    or hashlib.sha256(path.read_bytes()).hexdigest() != expected):
                raise ValueError(f"standards source identity mismatch: {relative}")
        counts = check_contracts(root)
        command = [sys.executable, "-I", "-B", str(standards_root / "scripts/work_packages.py"), "--root", str(root), "--manifest", "conductor/work-packages.json", "--dag", "conductor/dependencies.json", "validate"]
        result = subprocess.run(command, check=True, capture_output=True, text=True, timeout=90)
        report = json.loads(result.stdout)
        authority = {"write_authorized": False, "scientific_acceptance": False,
                     "remote_state_verified": False, "status_mutation": False}
        if (not isinstance(report, dict)
                or set(report) != {"errors", "authority"}
                or not isinstance(report["errors"], list)
                or any(not isinstance(item, str) for item in report["errors"])
                or not isinstance(report["authority"], dict)
                or set(report["authority"]) != set(authority)
                or any(report["authority"][key] is not False for key in authority)):
            raise ValueError("invalid canonical work-package validation response")
        if report["errors"]:
            raise ValueError("canonical work-package validation failed")
        print(json.dumps({"result": "pass", **counts, "standards_revision": lock["revision"], "runtime": sys.version.split()[0], "scope": "source-contract-only", "remote_state_verified": False}))
        return 0
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        print(f"Plan verification failed: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
