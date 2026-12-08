# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI page: the README example, its links and the package metadata."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")


def test_readme_example_prints_its_output_block() -> None:
    """Given the README, when its first python block runs, then it prints the next text block."""
    match = re.search(r"(?ms)^```python\n(.*?)^```$.*?^```text\n(.*?)^```$", README)
    assert match is not None
    code, expected = match.groups()
    completed = subprocess.run(
        [sys.executable, "-"],
        input=code,
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    )
    assert expected.strip()
    assert completed.stdout == expected


def test_pyproject_names_the_readme_and_urls() -> None:
    """Given pyproject.toml, when it is read, then it names the README file and the four URLs."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    assert '\nreadme = "README.md"\n' in text
    project = tomllib.loads(text)["project"]
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])


def test_readme_text_is_fit_for_pypi() -> None:
    """Given the README, when it is read, then its links are absolute and it has no work text."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    links += re.findall(r"(?m)^\[[^\]]+\]:\s*(\S+)", README)
    assert links
    assert [link for link in links if not link.startswith("https://")] == []
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in README  # case matters: `UnknownError` holds "ownE"
