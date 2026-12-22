"""Negative controls for the local traceability check, not the central resolver."""

import importlib.util
import json
from pathlib import Path
import shutil
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("check_plan", ROOT / "scripts/check_plan.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class PlanContract(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        shutil.copytree(ROOT / "conductor", self.root / "conductor")
        for name in ("docs", "examples", "src"):
            if (ROOT / name).is_dir():
                shutil.copytree(ROOT / name, self.root / name)
        for name in ("README.md", "AGENTS.md", "LICENSE", "CITATION.cff"):
            shutil.copyfile(ROOT / name, self.root / name)
        self.track = self.root / "conductor/archive/A00-bootstrap-and-estate-admission"

    def test_current_contract(self):
        self.assertGreater(MODULE.check_contracts(self.root)["tasks"], 0)

    def test_non_complete_track_rejected_in_archive(self):
        src = self.root / "conductor/tracks/A08-production-engineering-and-release"
        dst = self.root / "conductor/archive/A08-production-engineering-and-release"
        shutil.move(str(src), str(dst))
        with self.assertRaisesRegex(ValueError, "non-complete track in archive"):
            MODULE.check_contracts(self.root)

    def test_duplicate_track_across_tracks_and_archive_rejected(self):
        dst = self.root / "conductor/tracks/A00-bootstrap-and-estate-admission"
        shutil.copytree(self.track, dst)
        with self.assertRaisesRegex(ValueError, "invalid track"):
            MODULE.check_contracts(self.root)

    def test_missing_track_context(self):
        (self.track / "spec.md").unlink()
        with self.assertRaisesRegex(ValueError, "missing track context"):
            MODULE.check_contracts(self.root)

    def test_unknown_recipe(self):
        plan = self.track / "plan.md"
        plan.write_text(plan.read_text().replace("Verify: R00", "Verify: R99", 1))
        with self.assertRaisesRegex(ValueError, "unknown acceptance recipe"):
            MODULE.check_contracts(self.root)

    def test_duplicate_task(self):
        plan = self.track / "plan.md"
        plan.write_text(plan.read_text().replace("A00.02", "A00.01", 1))
        with self.assertRaisesRegex(ValueError, "invalid task ID"):
            MODULE.check_contracts(self.root)

    def test_malformed_task_cannot_disappear(self):
        plan = self.track / "plan.md"
        plan.write_text(plan.read_text().replace("  Deliver:", "  Output:", 1))
        with self.assertRaisesRegex(ValueError, "malformed executable task"):
            MODULE.check_contracts(self.root)

    def test_requirement_ownership_is_bidirectional(self):
        plan = self.track / "plan.md"
        plan.write_text(plan.read_text().replace("M01, ", "", 1))
        with self.assertRaisesRegex(ValueError, "requirement ownership drift"):
            MODULE.check_contracts(self.root)

    def test_broken_user_link(self):
        readme = self.root / "README.md"
        readme.write_text(readme.read_text() + "\n[Missing](conductor/absent.md)\n")
        with self.assertRaisesRegex(ValueError, "broken local link"):
            MODULE.check_contracts(self.root)

    def test_optional_research_cannot_block_core(self):
        path = self.root / "conductor/dependencies.json"
        data = json.loads(path.read_text())
        next(m for m in data["milestones"] if m["id"] == "A08")["requires"].append("A14")
        path.write_text(json.dumps(data))
        with self.assertRaisesRegex(ValueError, "optional research blocks core"):
            MODULE.check_contracts(self.root)


if __name__ == "__main__":
    unittest.main()
