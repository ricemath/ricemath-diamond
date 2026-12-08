# Copyright (c) 2026 Kevin J. Rice
"""Check the documents that the PyPI sidebar links: install guide, wheel notes, Python notes."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
BASE = "https://github.com/ricemath/ricemath-diamond/blob/main/"
KEYS = {"Install": NAMES[0], "Wheels": NAMES[1], "Python notes": NAMES[2]}


def read(name: str) -> str:
    """Return the text of one document in docs/."""
    return (ROOT / "docs" / name).read_text(encoding="utf-8")


def blocks(name: str) -> list[str]:
    """Return the python blocks of a document that must run."""
    found = re.findall(r"(?ms)^```python\n(.*?)^```$", read(name))
    return [code for code in found if code.split("\n", 1)[0] != "# not run"]


@pytest.mark.parametrize("name", NAMES)
def test_document_has_a_title_and_live_links(name: str) -> None:
    """Given a document, when it is read, then it has a title and each relative link exists."""
    text = read(name)
    assert text.startswith("# ")
    links = re.findall(r"\]\(([^)\s]+)\)", text)
    relative = [link.split("#")[0] for link in links if not link.startswith(("https://", "#"))]
    assert [link for link in relative if not (ROOT / "docs" / link).exists()] == []
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in text  # case matters: `UnknownError` holds "ownE"


def test_pyproject_and_readme_link_the_documents() -> None:
    """Given pyproject.toml and the README, then both link the documents with https URLs."""
    text = (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8")
    urls = tomllib.loads(text)["project"]["urls"]
    for key, name in KEYS.items():
        assert urls[key] == f"{BASE}docs/{name}"
    assert (ROOT / "CHANGELOG.md").is_file()
    assert urls["Changelog"] == f"{BASE}CHANGELOG.md"
    readme = (ROOT / "python" / "README.md").read_text(encoding="utf-8")
    for name in NAMES:
        assert f"]({BASE}docs/{name})" in readme


@pytest.mark.parametrize(
    "code",
    [code for name in (NAMES[0], NAMES[2]) for code in blocks(name)],
)
def test_python_block_runs(code: str) -> None:
    """Given a python block of a document, when it runs, then it has no error."""
    completed = subprocess.run(
        [sys.executable, "-"],
        input=code,
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )
    assert completed.returncode == 0, completed.stderr


def test_documents_have_python_blocks() -> None:
    """Given the install guide and the notes, then each has a block that runs."""
    assert blocks(NAMES[0])
    assert blocks(NAMES[2])
