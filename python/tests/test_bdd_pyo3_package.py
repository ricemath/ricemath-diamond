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

ROOT_TOML = (pyo3_build.ROOT / "Cargo.toml").read_text(encoding="utf-8")


def test_pyo3_package_builds_clean() -> None:
    """Given the head, when cargo build and cargo clippy run, then both exit 0 with no warning."""
    for command in ("build", "clippy"):
        result = pyo3_build.cargo(command, "--all-targets", "--offline", "--locked", "-j", "2")
        assert result.returncode == 0, result.stderr
        assert "warning" not in result.stderr


def test_pyo3_package_has_the_root_lint_tables() -> None:
    """Given both manifests, then the package lint tables equal the root workspace tables."""
    package = pyo3_build.MANIFEST.read_text(encoding="utf-8")
    assert package.endswith(ROOT_TOML[ROOT_TOML.index("[workspace.lints.rust]") :])
    assert 'crate-type = ["cdylib"]' in package
    assert re.search(r'pyo3 = \{ version = "=[0-9.]+", features = \["abi3-py311", ', package)
    assert '"extension-module"' in package
    assert (pyo3_build.MANIFEST.parent / "Cargo.lock").is_file()


def test_root_workspace_excludes_python_pyo3() -> None:
    """Given the root Cargo.toml, when cargo metadata runs, then python/pyo3 is no member."""
    args = ("metadata", "--offline", "--format-version", "1", "--no-deps")
    result = pyo3_build.cargo(*args, cwd=pyo3_build.ROOT)
    assert result.returncode == 0, result.stderr
    metadata = json.loads(result.stdout)
    assert "pyrmdiamond-pyo3" not in {package["name"] for package in metadata["packages"]}
    assert not any("python/pyo3" in member for member in metadata["workspace_members"])
    workspace = ROOT_TOML[ROOT_TOML.index("[workspace]\n") : ROOT_TOML.index("[workspace.lints")]
    assert 'exclude = ["python/pyo3"]' in workspace


def test_compiled_module_imports(tmp_path: Path) -> None:
    """Given the built module, when `import pyrmdiamond._native_pyo3` runs, then it succeeds."""
    folder = pyo3_build.build_and_stage(tmp_path).parents[1]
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
