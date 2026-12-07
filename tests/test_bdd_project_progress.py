"""Scenario "README refresh uses ordinary project tasks" (tests/features/project_progress.feature).

Standard library only: no pytest, no network, no logfile or whole-board read.
Run with: python3 -I tests/test_bdd_project_progress.py
"""

import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
START = "<!-- factory-progress:start -->"
END = "<!-- factory-progress:end -->"


def read_readme() -> str:
    """Return the text of README.md."""
    return (ROOT / "README.md").read_text(encoding="utf-8")


def test_exactly_one_marker_pair() -> None:
    """Given README.md with one pair of factory-progress markers."""
    text = read_readme()
    assert text.count(START) == 1
    assert text.count(END) == 1
    assert text.index(START) < text.index(END)


def test_block_is_the_finished_text() -> None:
    """When the progress block is refreshed, then it holds the supplied block."""
    text = read_readme()
    block = text[text.index(START): text.index(END) + len(END)]
    for line in (
        "## Factory progress",
        "Updated: 2026-12-07 19:03:54 UTC",
        "Development branch: `dev-003`",
        "Commits main..dev-003: 2",
        "Commits to the 500 close: 498",
        "| 89 | 7 | 1 | 2 |",
        "Last cycle close: dev-002 → dev-003 at 2026-12-07 18:30:25 UTC",
    ):
        assert line in block
    assert "dev-002`" not in block


def test_heading_stays_first() -> None:
    """The title heading stays first, so the block sits after it."""
    assert read_readme().startswith("# ricemath-diamond")


if __name__ == "__main__":
    test_exactly_one_marker_pair()
    test_block_is_the_finished_text()
    test_heading_stays_first()
    print("test_bdd_project_progress: 3 passed")
