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
# Python runs cargo, so that every argument list of a subprocess call is literal (ruff S603, S607).
RUN_CARGO = (
    "import shutil, subprocess, sys; "
    "sys.exit(subprocess.call([shutil.which('cargo') or 'cargo', *sys.argv[1:]]))"
)


def cargo_env() -> dict[str, str]:
    """Return the environment of a cargo run: offline, with the user cargo folder on the path."""
    env = dict(os.environ, CARGO_NET_OFFLINE="true")
    env["PATH"] = f"{Path.home() / '.cargo' / 'bin'}{os.pathsep}{env.get('PATH', '')}"
    return env


def cargo(command: str) -> subprocess.CompletedProcess[str]:
    """Run `cargo build` or `cargo clippy` offline and locked in the package folder.

    Cargo reads its configuration from the folder and each parent, so the root cargo config
    applies. The argument lists are literal, so no untrusted text reaches the process.
    """
    env = cargo_env()
    folder = MANIFEST.parent
    if command == "build":
        return subprocess.run(
            [sys.executable, "-I", "-", "build", "--offline", "--locked", "-j", "2"],
            input=RUN_CARGO,
            cwd=folder,
            env=env,
            capture_output=True,
            text=True,
            check=False,
            timeout=300,
        )
    assert command == "clippy", command
    return subprocess.run(
        [
            sys.executable,
            "-I",
            "-",
            "clippy",
            "--all-targets",
            "--offline",
            "--locked",
            "-j",
            "2",
        ],
        input=RUN_CARGO,
        cwd=folder,
        env=env,
        capture_output=True,
        text=True,
        check=False,
        timeout=300,
    )


def build() -> Path:
    """Build the package and return the path of the shared library."""
    result = cargo("build")
    assert result.returncode == 0, result.stderr
    suffix = {"darwin": "dylib", "win32": "dll"}.get(sys.platform, "so")
    stem = "_native_pyo3" if sys.platform == "win32" else "lib_native_pyo3"
    return MANIFEST.parent / "target" / "debug" / f"{stem}.{suffix}"


def stage(library: Path, folder: Path) -> Path:
    """Copy the library into `folder/pyrmdiamond/` as the module file; return `folder`."""
    package = folder / "pyrmdiamond"
    package.mkdir(parents=True, exist_ok=True)
    (package / "__init__.py").write_text("", encoding="utf-8")
    suffix = ".pyd" if sys.platform == "win32" else ".abi3.so"
    shutil.copyfile(library, package / f"_native_pyo3{suffix}")
    return folder


def load(folder: Path) -> ModuleType:
    """Load the staged module under its full name without importing the ctypes package."""
    path = next((folder / "pyrmdiamond").glob("_native_pyo3*"))
    loader = importlib.machinery.ExtensionFileLoader(NAME, str(path))
    spec = importlib.util.spec_from_file_location(NAME, path, loader=loader)
    assert spec is not None
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module
