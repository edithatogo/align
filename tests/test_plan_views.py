"""Independent controls for the derived Conductor track summary."""

from __future__ import annotations

import unittest

from test_plan_assurance import EXPECTED, MODULE, PlanFixture


class TrackViewTests(PlanFixture, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.view = self.conductor / "tracks.md"

    def change_cell(self, code, column, value):
        lines = self.view.read_text().splitlines()
        prefix = f"| [{code}]"
        selected = [index for index, line in enumerate(lines) if line.startswith(prefix)]
        self.assertEqual(len(selected), 1)
        index = selected[0]
        cells = [cell.strip() for cell in lines[index].split("|")[1:-1]]
        self.assertNotEqual(cells[column], value)
        cells[column] = value
        lines[index] = "| " + " | ".join(cells) + " |"
        self.view.write_text("\n".join(lines) + "\n")

    def test_independent_summary_matches_all_five_tracks(self):
        self.assertEqual(MODULE.check_contracts(self.root), EXPECTED)

    def test_wrong_task_denominator_is_rejected(self):
        self.change_cell("A00", 4, "999")
        self.assert_invalid("track view drift")

    def test_wrong_prerequisites_are_rejected(self):
        self.change_cell("A08", 2, "None")
        self.assert_invalid("track view drift")

    def test_duplicate_prerequisite_cannot_hide_in_a_set(self):
        self.change_cell("A08", 2, "A00, A00")
        self.assert_invalid("track view drift")

    def test_wrong_requirement_owners_are_rejected(self):
        self.change_cell("A00", 5, "M01")
        self.assert_invalid("track view drift")

    def test_duplicate_requirement_cannot_hide_in_a_set(self):
        self.change_cell("A00", 5, "M01, M02, M02")
        self.assert_invalid("track view drift")

    def test_wrong_plan_link_is_rejected(self):
        self.change_cell("A00", 0, "[A00](tracks/A08-synthetic/plan.md)")
        self.assert_invalid("track view drift")

    def test_outcome_and_gate_must_match_the_plan(self):
        original = self.view.read_text()
        for column, wrong in ((1, "An unimplemented outcome"), (3, "Mature release")):
            with self.subTest(column=column):
                self.view.write_text(original)
                self.change_cell("A00", column, wrong)
                self.assert_invalid("track view drift")

    def test_unknown_identity_is_rejected(self):
        self.change_cell("A14", 0, "[A99](tracks/A14-synthetic/plan.md)")
        self.assert_invalid("unknown track view identity")

    def test_missing_track_row_cannot_reduce_the_view(self):
        lines = [line for line in self.view.read_text().splitlines() if not line.startswith("| [A14]")]
        self.view.write_text("\n".join(lines) + "\n")
        self.assert_invalid("track view inventory")

    def test_duplicate_track_row_is_rejected(self):
        row = next(line for line in self.view.read_text().splitlines() if line.startswith("| [A00]"))
        self.replace(self.view, row, row + "\n" + row)
        self.assert_invalid("duplicate track view row")

    def test_missing_and_extra_columns_are_rejected(self):
        original = self.view.read_text()
        row = next(line for line in original.splitlines() if line.startswith("| [A00]"))
        for wrong in (row.rsplit("|", 2)[0] + " |", row + " unexpected |"):
            with self.subTest(row=wrong):
                self.view.write_text(original.replace(row, wrong, 1))
                self.assert_invalid("malformed or duplicate track view row")

    def test_wrong_totals_are_rejected(self):
        original = self.view.read_text()
        for wrong in ("4 tracks and 5", "5 tracks and 999"):
            with self.subTest(total=wrong):
                self.view.write_text(original.replace("5 tracks and 5", wrong, 1))
                self.assert_invalid("track view total drift")

    def test_missing_view_and_duplicate_header_are_rejected(self):
        original = self.view.read_text()
        header = "| Track | Outcome | Prerequisites | Gate | Tasks | Requirements |"
        for wrong in ("# Summary absent\n", original + "\n" + header + "\n"):
            with self.subTest(view=wrong):
                self.view.write_text(wrong)
                self.assert_invalid("track view header")

    def test_row_and_requirement_order_preserve_semantics(self):
        self.change_cell("A00", 5, "M02, M01")
        lines = self.view.read_text().splitlines()
        indices = [index for index, line in enumerate(lines) if line.startswith("| [A")]
        rows = [lines[index] for index in reversed(indices)]
        for index, row in zip(indices, rows):
            lines[index] = row
        self.view.write_text("\n".join(lines) + "\n")
        self.assertEqual(MODULE.check_contracts(self.root), EXPECTED)


if __name__ == "__main__":
    unittest.main()
