# Copyright (c) 2026 Kevin J. Rice
"""Build the pyo3 package `python/pyo3` offline and load its module for the pyo3 tests."""

from __future__ import annotations

import importlib.machinery
import importlib.util
import os
import shutil
import subprocess
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = ROOT / "python" / "pyo3" / "Cargo.toml"
NAME = "pyrmdiamond._native_pyo3"
# Python runs cargo with the arguments in the script text, so the argument list of each subprocess
# call is literal (ruff S603, S607).
RUN_CARGO = (
    "import shutil, subprocess, sys; "
    "sys.exit(subprocess.call([shutil.which('cargo') or 'cargo', *sys.argv[1:]]))"
)


def cargo(*args: str, cwd: Path = MANIFEST.parent) -> subprocess.CompletedProcess[str]:
    """Run cargo offline in `cwd`; the root cargo config applies, as cargo reads each parent."""
    env = os.environ | {"CARGO_NET_OFFLINE": "true"}
    env["PATH"] = f"{Path.home() / '.cargo' / 'bin'}{os.pathsep}{env.get('PATH', '')}"
    return subprocess.run(
        [sys.executable, "-I", "-"],
        input=RUN_CARGO.replace("*sys.argv[1:]", repr(args)[1:-1]),
        cwd=cwd,
        env=env,
        capture_output=True,
        text=True,
        check=False,
        timeout=300,
    )


def build_and_stage(folder: Path) -> Path:
    """Build the package, copy the library to `folder/pyrmdiamond/` as the module; return it."""
    result = cargo("build", "--offline", "--locked", "-j", "2")
    assert result.returncode == 0, result.stderr
    windows = sys.platform == "win32"
    suffix = {"darwin": "dylib", "win32": "dll"}.get(sys.platform, "so")
    stem = "_native_pyo3" if windows else "lib_native_pyo3"
    package = folder / "pyrmdiamond"
    package.mkdir(parents=True, exist_ok=True)
    (package / "__init__.py").write_text("", encoding="utf-8")
    module = package / ("_native_pyo3.pyd" if windows else "_native_pyo3.abi3.so")
    shutil.copyfile(MANIFEST.parent / "target" / "debug" / f"{stem}.{suffix}", module)
    return module


def load(path: Path) -> ModuleType:
    """Load the staged module under its full name without importing the ctypes package."""
    loader = importlib.machinery.ExtensionFileLoader(NAME, str(path))
    spec = importlib.util.spec_from_file_location(NAME, path, loader=loader)
    assert spec is not None
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module
