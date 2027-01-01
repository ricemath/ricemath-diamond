# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/pyo3_wheel.feature: the maturin wheel holds and uses the pyo3 module.

The installed-wheel scenarios run in the wheel step of `tools/gate.sh`, which sets
`PYRMATHDIAMOND_WHEEL` to the built wheel and runs this file with the Python of a fresh virtual
environment. The text scenarios (workflow, docs, gate) run in every pytest run.
"""

from __future__ import annotations

import importlib
import inspect
import os
import re
import sys
import zipfile
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
WHEEL = os.environ.get("PYRMATHDIAMOND_WHEEL", "")
needs_wheel = pytest.mark.skipif(
    not WHEEL, reason="PYRMATHDIAMOND_WHEEL is not set (gate wheel step)"
)
ERROR_CLASSES = (
    "DiamondError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
PLATFORMS = (
    "linux-x86_64",
    "linux-aarch64",
    "macos-x86_64",
    "macos-arm64",
    "windows-x64",
    "windows-arm64",
)


@needs_wheel
def test_installed_wheel_uses_pyo3() -> None:
    """Given the installed wheel, when pyrmathdiamond is imported, then _native_pyo3 is in use."""
    package = importlib.import_module("pyrmathdiamond")
    _native_pyo3 = importlib.import_module("pyrmathdiamond._native_pyo3")

    assert vars(package)["_impl"] is _native_pyo3
    module_file = _native_pyo3.__file__
    assert module_file is not None
    assert Path(module_file).resolve().is_relative_to(Path(sys.prefix).resolve())
    assert ".abi3." in Path(module_file).name or module_file.endswith(".pyd")


@needs_wheel
def test_replay_goes_through_pyo3() -> None:
    """Given the installed wheel, then each public function that the replay calls is pyo3's."""
    package = importlib.import_module("pyrmathdiamond")
    _native_pyo3 = importlib.import_module("pyrmathdiamond._native_pyo3")

    assert package.FUNCTIONS
    for name, function in package.FUNCTIONS.items():
        assert function is getattr(_native_pyo3, name), name
        public = getattr(package, name)
        # A function with number forms wraps the backend function (pyrmathdiamond/_forms.py).
        assert public is function or public.__wrapped__ is function, name


@needs_wheel
def test_public_names_match_in_installed_wheel() -> None:
    """Given both layers of the wheel, then names, signatures and error classes match."""
    if not os.environ.get("RICEMATH_DIAMOND_LIB"):
        pytest.skip("RICEMATH_DIAMOND_LIB is not set; the ctypes layer has no C library")
    _errors = importlib.import_module("pyrmathdiamond._errors")
    _functions = importlib.import_module("pyrmathdiamond._functions")
    _native_pyo3 = importlib.import_module("pyrmathdiamond._native_pyo3")

    for name, function in _functions.FUNCTIONS.items():
        found = getattr(_native_pyo3, name)
        assert str(inspect.signature(found)) == str(inspect.signature(function)), name
    for name in ERROR_CLASSES:
        ours, theirs = getattr(_native_pyo3, name), getattr(_errors, name)
        assert issubclass(ours, Exception), name
        assert [c.__name__ for c in ours.__mro__] == [c.__name__ for c in theirs.__mro__], name
    assert {k.name for k in _native_pyo3.ErrorKind} == {k.name for k in _errors.ErrorKind}


@needs_wheel
def test_wheel_holds_pyo3_module_and_ctypes_layer() -> None:
    """Given the built wheel, then it holds the abi3 pyo3 module and the ctypes layer files."""
    assert "-abi3-" in Path(WHEEL).name
    names = set(zipfile.ZipFile(WHEEL).namelist())
    pattern = r"pyrmathdiamond/_native_pyo3\.(abi3\.so|pyd)"
    assert any(re.fullmatch(pattern, n) for n in names), names
    for item in ("__init__.py", "_native.py", "_functions.py", "_errors.py", "py.typed"):
        assert f"pyrmathdiamond/{item}" in names, item


def test_workflow_builds_per_platform_and_publishes_only_from_publish_job() -> None:
    """Given wheels.yml, then it builds per platform and publishes only from the publish job."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    code = "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("#"))
    assert "maturin build --release --locked" in code
    assert "cibuildwheel" not in code
    for name in PLATFORMS:
        assert f"name: {name}" in code, name
    assert "secrets" not in code
    # Publishing is confined to the publish job (trusted publishing, no token) on py-v tags.
    publish_index = code.index("\n  publish:")
    assert "pypa/gh-action-pypi-publish" in code[publish_index:]
    assert "refs/tags/py-v" in code[publish_index:]
    assert not re.search(r"upload-pypi|twine", code, re.IGNORECASE)


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, then it names the compiled module and the call-overhead note."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    assert "pyrmathdiamond._native_pyo3" in text
    assert "## Call overhead: ctypes and pyo3" in text
    assert re.search(r"\d+(\.\d+)? µs", text)


def test_gate_wheel_step_is_not_skipped() -> None:
    """Given tools/gate.sh, then the wheel step builds with maturin and has no SKIPPED branch."""
    text = (ROOT / "tools" / "gate.sh").read_text(encoding="utf-8")
    start = text.index('step "Python: wheel build (maturin, pyo3), install and replay"')
    step = text[start : text.index("\nstep ", start + 1)]
    assert "SKIPPED" not in step
    assert "maturin build" in step
    assert "test_replay.py" in step
    assert "test_bdd_pyo3_wheel.py" in step
