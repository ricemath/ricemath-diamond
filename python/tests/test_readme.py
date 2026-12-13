# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI page: its sections, every example, its links and the package metadata."""

import importlib.util
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
STUBS = (PACKAGE / "pyrmathdiamond" / "__init__.pyi").read_text(encoding="utf-8")
SECTIONS = [
    "# pyrmathdiamond",
    "## Install",
    "## Quick start",
    "## Functions",
    "## Errors",
    "## Number types",
    "## Accuracy",
    "## Release notes",
    "## Help",
]
BLOCK = re.compile(r"(?ms)^```python\n(.*?)^```\n(?:\s*Output:\s*\n)?(?:\s*^```text\n(.*?)^```$)?")
FIELDS = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")


def public_functions() -> list[str]:
    """Return the public function names of the type stubs, without the `_f32` forms."""
    names = re.findall(r"(?m)^def (\w+)\(", STUBS)
    return [n for n in names if n != "check" and not n.endswith("_f32")]


def test_sections_are_in_the_new_order() -> None:
    """Given the README, when its headings are read, then they follow the new order."""
    heads = [h for h in re.findall(r"(?m)^(#{1,2} .*)$", README) if h in SECTIONS]
    assert heads == SECTIONS


def test_every_function_has_a_complete_section() -> None:
    """Given the type stubs, when the README is read, then each function has all its fields."""
    for name in public_functions():
        match = re.search(rf"(?ms)^### `{name}`\n(.*?)(?=^### |^## |\Z)", README)
        assert match is not None, name
        body = match.group(1)
        for field in FIELDS:
            assert f"**{field}:**" in body, (name, field)
        assert f"`{name}_f32`" in body, name
        assert f"](#{name})" in README, name


def run_example(code: str) -> str:
    """Run one example in a new interpreter and return its output."""
    env = dict(os.environ)
    if importlib.util.find_spec("pyrmathdiamond") is None:  # a checkout: use its package
        env["PYTHONPATH"] = os.pathsep.join([str(PACKAGE), env.get("PYTHONPATH", "")])
    completed = subprocess.run(
        [sys.executable, "-"],
        input=code,
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
        env=env,
    )
    return completed.stdout


def test_every_example_prints_its_output_block() -> None:
    """Given the README, when each python block runs, then it prints the text block after it."""
    count = 0
    for match in BLOCK.finditer(README):
        code, expected = match.groups()
        output = run_example(code)
        count += 1
        if expected is not None:
            assert expected.strip()
            assert output == expected, code
    assert count >= len(public_functions()) + 2


def test_pyproject_names_the_readme_and_urls() -> None:
    """Given pyproject.toml, when it is read, then it names the README, URLs, keywords."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    assert '\nreadme = "README.md"\n' in text
    project = tomllib.loads(text)["project"]
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert not [c for c in project["classifiers"] if c.startswith("License ::")]
    wanted = {"Homepage", "Documentation", "Repository", "Issues", "Changelog"}
    assert wanted <= set(project["urls"])


def test_readme_text_is_fit_for_pypi() -> None:
    """Given the README, when it is read, then its links are absolute and it has no work text."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    links += re.findall(r"(?m)^\[[^\]]+\]:\s*(\S+)", README)
    assert links
    absolute = [link for link in links if link.startswith("https://")]
    inside = [link for link in links if link.startswith("#")]
    assert sorted(links) == sorted(absolute + inside)
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in README  # case matters: `UnknownError` holds "ownE"
    assert README.rstrip().endswith("<!-- user-page -->")
