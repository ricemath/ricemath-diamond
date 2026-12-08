# Copyright (c) 2026 Kevin J. Rice
"""Scenario of features/pyo3_import.feature: `import pyrmathdiamond` selects pyo3, else ctypes."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from typing import TYPE_CHECKING

import pyo3_build
from pyrmathdiamond import _native

if TYPE_CHECKING:
    from pathlib import Path

# The package copy in tmp_path has no _lib/ and no target/ beside it, so the ctypes layer is
# given the C library of the checkout.
LIBRARY = pyo3_build.ROOT / "target" / "release" / vars(_native)["_FILE"]
# The folder goes into the script text, so the argument list of the subprocess call is literal
# (ruff S603), as in pyo3_build.
PROBE = (
    "import sys; sys.path.insert(0, FOLDER); import pyrmathdiamond as p; "
    "missing = [n for n in p.__all__ if not hasattr(p, n)]; "
    "print(p._impl.__name__, len(p.FUNCTIONS), missing, p.DiamondError.__module__)"
)


def probe(folder: Path) -> list[str]:
    """Import the package from `folder` in a new interpreter; return what it printed."""
    result = subprocess.run(
        [sys.executable, "-I", "-"],
        input=PROBE.replace("FOLDER", repr(str(folder))),
        capture_output=True,
        text=True,
        check=False,
        timeout=60,
        env=os.environ | {_native.ENV_NAME: str(LIBRARY)},
    )
    assert result.returncode == 0, result.stderr
    return result.stdout.split(maxsplit=2)


def test_import_selects_pyo3_else_ctypes(tmp_path: Path) -> None:
    """Given the pyo3 module present, then the package uses it; absent, the ctypes layer."""
    source = pyo3_build.ROOT / "python" / "pyrmathdiamond"
    with_pyo3 = tmp_path / "with"
    pyo3_build.build_and_stage(with_pyo3)
    ignore = shutil.ignore_patterns("__pycache__", "_lib", "_native_pyo3*")
    shutil.copytree(source, with_pyo3 / "pyrmathdiamond", ignore=ignore, dirs_exist_ok=True)
    name, count, rest = probe(with_pyo3)
    assert (name, count) == ("pyrmathdiamond._native_pyo3", "74")
    assert rest.startswith("[] pyrmathdiamond._native_pyo3")
    shutil.copytree(source, tmp_path / "without" / "pyrmathdiamond", ignore=ignore)
    name, count, rest = probe(tmp_path / "without")
    assert (name, count) == ("pyrmathdiamond._functions", "74")
    assert rest.startswith("[] pyrmathdiamond._errors")
