# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/pyo3_package.feature: the pyo3 package builds, lints and imports."""

from __future__ import annotations

import json
import re
import subprocess
import sys
from typing import TYPE_CHECKING

import pyo3_build

if TYPE_CHECKING:
    from pathlib import Path


def test_pyo3_package_builds_clean() -> None:
    """Given the head, when cargo build and cargo clippy run, then both exit 0 with no warning."""
    built = pyo3_build.cargo("build")
    assert built.returncode == 0, built.stderr
    assert "warning" not in built.stderr
    linted = pyo3_build.cargo("clippy")
    assert linted.returncode == 0, linted.stderr
    assert "warning" not in linted.stderr


def test_pyo3_package_has_the_root_lint_tables() -> None:
    """Given both manifests, then the package lint tables equal the root workspace tables."""
    root = (pyo3_build.ROOT / "Cargo.toml").read_text(encoding="utf-8")
    package = pyo3_build.MANIFEST.read_text(encoding="utf-8")
    tables = root[root.index("[workspace.lints.rust]") :]
    assert package.endswith(tables)
    assert 'crate-type = ["cdylib"]' in package
    assert re.search(r'pyo3 = \{ version = "=[0-9.]+", features = \["abi3-py311", ', package)
    assert '"extension-module"' in package
    assert (pyo3_build.MANIFEST.parent / "Cargo.lock").is_file()


def test_root_workspace_excludes_python_pyo3() -> None:
    """Given the root Cargo.toml, when cargo metadata runs, then python/pyo3 is no member."""
    result = subprocess.run(
        [
            sys.executable,
            "-I",
            "-",
            "metadata",
            "--offline",
            "--format-version",
            "1",
            "--no-deps",
        ],
        input=pyo3_build.RUN_CARGO,
        cwd=pyo3_build.ROOT,
        env=pyo3_build.cargo_env(),
        capture_output=True,
        text=True,
        check=True,
        timeout=60,
    )
    metadata = json.loads(result.stdout)
    names = {package["name"] for package in metadata["packages"]}
    assert "pyrmdiamond-pyo3" not in names
    members = metadata["workspace_members"]
    assert not any("python/pyo3" in member for member in members)
    root = (pyo3_build.ROOT / "Cargo.toml").read_text(encoding="utf-8")
    workspace = root[root.index("[workspace]\n") : root.index("[workspace.lints.rust]")]
    assert 'exclude = ["python/pyo3"]' in workspace


def test_compiled_module_imports(tmp_path: Path) -> None:
    """Given the built module, when `import pyrmdiamond._native_pyo3` runs, then it succeeds."""
    folder = pyo3_build.stage(pyo3_build.build(), tmp_path)
    code = (
        f"import sys; sys.path.insert(0, {str(folder)!r}); "
        "import pyrmdiamond._native_pyo3 as m; print(m.__name__)"
    )
    result = subprocess.run(
        [sys.executable, "-I", "-"],
        input=code,
        capture_output=True,
        text=True,
        check=False,
        timeout=60,
    )
    assert result.returncode == 0, result.stderr
    assert result.stdout.strip() == "pyrmdiamond._native_pyo3"


def test_no_unsafe_and_no_numpy() -> None:
    """Given the source of python/pyo3, when it is searched, then no unsafe and no numpy crate."""
    folder = pyo3_build.MANIFEST.parent
    for path in (folder / "src").rglob("*.rs"):
        assert not re.search(r"\bunsafe\b", path.read_text(encoding="utf-8")), path
    for name in ("Cargo.toml", "Cargo.lock"):
        text = (folder / name).read_text(encoding="utf-8")
        assert not re.search(r"(?m)^\s*(name = \")?numpy\b", text), name
