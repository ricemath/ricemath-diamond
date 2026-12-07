"""Scenario "README refresh uses ordinary project tasks" (tests/features/project_progress.feature).

Standard-library unittest: no pytest, no network, no logfile or whole-board read.
Run with: python3 -I -m unittest tests/test_bdd_project_progress.py
"""

import pathlib
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
START = "<!-- factory-progress:start -->"
END = "<!-- factory-progress:end -->"


class ProgressBlockInReadme(unittest.TestCase):
    def setUp(self):
        self.text = (ROOT / "README.md").read_text(encoding="utf-8")

    def test_exactly_one_marker_pair(self):
        # Given README.md with one pair of factory-progress markers
        self.assertEqual(self.text.count(START), 1)
        self.assertEqual(self.text.count(END), 1)
        self.assertLess(self.text.index(START), self.text.index(END))

    def test_block_is_the_finished_text(self):
        # When the progress block is refreshed, then it holds the supplied block
        block = self.text[self.text.index(START): self.text.index(END) + len(END)]
        for line in (
            "## Factory progress",
            "Updated: 2026-12-07 19:03:54 UTC",
            "Development branch: `dev-003`",
            "Commits main..dev-003: 2",
            "Commits to the 500 close: 498",
            "| 89 | 7 | 1 | 2 |",
            "Last cycle close: dev-002 → dev-003 at 2026-12-07 18:30:25 UTC",
        ):
            self.assertIn(line, block)
        self.assertNotIn("dev-002`", block)

    def test_heading_stays_before_block(self):
        # The first heading is still the title, so the block is inserted after it only when absent.
        self.assertTrue(self.text.startswith("# ricemath-diamond"))


if __name__ == "__main__":
    unittest.main()
