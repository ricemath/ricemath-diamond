# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI page: section order, examples, links and the package metadata."""

import ast
import os
import re
import subprocess
import sys
import textwrap
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
SECTIONS = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
]
FIELDS = ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"]


def _run(code: str) -> str:
    env = {**os.environ, "PYTHONPATH": str(PACKAGE)}
    done = subprocess.run(
        [sys.executable, "-"],
        input=code,
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
        env=env,
        cwd=PACKAGE,
    )
    return done.stdout


def _examples() -> list[tuple[str, str | None]]:
    """Return each python block with the text block after it, or None."""
    pattern = re.compile(
        r"(?ms)^[ ]*```python\n(.*?)^[ ]*```\n(?:\s*Output:\n\s*^[ ]*```text\n(.*?)^[ ]*```)?"
    )
    found = []
    for match in pattern.finditer(README):
        code, out = match.groups()
        found.append((textwrap.dedent(code), None if out is None else textwrap.dedent(out)))
    return found


def test_sections_are_in_the_new_order() -> None:
    """Given the README, when its headings are read, then they follow the required order."""
    assert README.startswith("# pyrmathdiamond\n\n**Languages:**")
    headings = re.findall(r"(?m)^## (.+)$", README)
    assert headings == SECTIONS


def test_every_public_function_has_a_full_section() -> None:
    """Given the type stubs, when compared with the page, then each function has all its fields."""
    stub = ast.parse((PACKAGE / "pyrmathdiamond/__init__.pyi").read_text(encoding="utf-8"))
    names = [
        n.name
        for n in stub.body
        if isinstance(n, ast.FunctionDef) and n.name != "check" and not n.name.endswith("_f32")
    ]
    assert len(names) == 37
    functions = README.split("\n## Functions\n", 1)[1].split("\n## Errors\n", 1)[0]
    for name in names:
        match = re.search(rf"(?ms)^### `{name}`\n(.*?)(?=^### |\Z)", functions)
        assert match is not None, name
        section = match.group(1)
        positions = [section.find(f"- **{field}:**") for field in FIELDS]
        assert all(p >= 0 for p in positions), (name, positions)
        assert positions == sorted(positions), name
        assert f"`{name}_f32`" in section
        assert f"[`{name}`](#{name})" in functions


def test_every_example_prints_its_output_block() -> None:
    """Given the README, when each python block runs, then it prints the text block after it."""
    examples = _examples()
    assert len(examples) >= 40
    for code, expected in examples:
        printed = _run(code)
        if expected is not None:
            assert printed == expected, code


def test_pyproject_names_the_readme_and_urls() -> None:
    """Given pyproject.toml, when it is read, then it names the README, the URLs and keywords."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    assert '\nreadme = "README.md"\n' in text
    project = tomllib.loads(text)["project"]
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert project["license"] == "MIT OR Apache-2.0"
    assert not [c for c in project["classifiers"] if c.startswith("License ::")]
    base = "https://github.com/ricemath/ricemath-diamond"
    urls = project["urls"]
    assert urls["Homepage"] == base
    assert urls["Repository"] == base
    assert urls["Issues"] == base + "/issues"
    assert urls["Changelog"] == base + "/blob/main/CHANGELOG.md"
    assert urls["Documentation"].startswith(base + "/blob/main/")


def test_readme_text_is_fit_for_pypi() -> None:
    """Given the README, when it is read, then links are absolute or in-page, with no work text."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    links += re.findall(r"(?m)^\[[^\]]+\]:\s*(\S+)", README)
    assert links
    assert [x for x in links if not (x.startswith("https://") or x.startswith("#"))] == []
    anchors = set(re.findall(r"(?m)^### `(\w+)`$", README))
    assert [x for x in links if x.startswith("#") and x[1:] not in anchors] == []
    assert README.rstrip().endswith("<!-- user-page -->")
    for word in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        assert word not in README  # case matters: `UnknownError` holds "ownE"
