# Copyright (c) 2026 Kevin J. Rice
"""Check the Python guide against its executable example and public exports."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_diamond as diamond

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Read the nonempty text block immediately after the example marker."""
    marker = f"<!-- expected output of {example} -->"
    assert document.count(marker) == 1, f"expected one marker for {example}"
    match = re.match(r"\s*```text\n([^`]+)```", document.split(marker)[1])
    assert match is not None, f"missing text block for {example}"
    output = match.group(1)
    assert output.strip(), f"empty expected output for {example}"
    return output


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, its output equals both the Python and C guide blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = expected_output(document, "python/examples/example.py")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    assert expected == expected_output(c_document, "capi/examples/example.c")
    completed = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert completed.stdout == expected
    assert not completed.stderr


def test_guide_sections_and_api_cover_all_exports() -> None:
    """Given the guide, every required section and every public export is documented."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    sections = ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example")
    for section in sections:
        assert f"\n## {section}\n" in document
    api = document.split("\n## API\n")[1].split("\n## Threads\n")[0]
    names = {
        name
        for line in api.splitlines()
        if line.startswith("| `")
        for name in re.findall(r"`([^`]+)`", line.split("|")[1])
    }
    exports = set(vars(diamond)["__all__"])
    assert names == exports, f"API table mismatch: {names ^ exports}"
