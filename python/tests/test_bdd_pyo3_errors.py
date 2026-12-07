# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/pyo3_errors.feature: the pyo3 error classes match the ctypes layer."""

from __future__ import annotations

import importlib.util
from pathlib import Path
from types import ModuleType, SimpleNamespace

import pyo3_build
import pytest

ERRORS_PY = pyo3_build.ROOT / "python" / "pyrmdiamond" / "_errors.py"
FIELDS = ("expected", "found", "index", "expected_value", "found_value")


@pytest.fixture(scope="module")
def native(tmp_path_factory: pytest.TempPathFactory) -> ModuleType:
    """Load the built pyo3 module under its full name."""
    folder = pyo3_build.stage(pyo3_build.build(), Path(tmp_path_factory.mktemp("pyo3")))
    return pyo3_build.load(folder)


@pytest.fixture(scope="module")
def ctypes_errors() -> ModuleType:
    """`python/pyrmdiamond/_errors.py`, loaded alone (it needs no C library)."""
    spec = importlib.util.spec_from_file_location("pyo3_test_ctypes_errors", ERRORS_PY)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def exception_classes(module: ModuleType) -> dict[str, type]:
    """Return the exception classes defined in a module, by name."""
    return {
        name: value
        for name, value in vars(module).items()
        if isinstance(value, type)
        and issubclass(value, BaseException)
        and value.__module__ == module.__name__
    }


def detail(field: bytes = b"", reason: bytes = b"", set_bits: int = 0) -> SimpleNamespace:
    """Build a detail object with the attributes of the ctypes struct `Detail`."""
    return SimpleNamespace(
        field=field,
        reason=reason,
        set=set_bits,
        expected=3,
        found=4,
        index=5,
        expected_value=0.5,
        found_value=1.5,
    )


def state(error: BaseException) -> tuple:
    """Class name, message and every field of an error."""
    names = ("status", "kind", "kind_name", "name", "reason", "position", *FIELDS)
    return (type(error).__name__, str(error), *(getattr(error, n) for n in names))


def test_error_classes_match_the_ctypes_layer(
    native: ModuleType, ctypes_errors: ModuleType
) -> None:
    """Given _errors.py, then each class has the same name, bases, fields and status number."""
    expected = exception_classes(ctypes_errors)
    found = exception_classes(native)
    assert expected
    assert sorted(found) == sorted(expected)
    for name, cls in expected.items():
        assert [b.__name__ for b in found[name].__bases__] == [b.__name__ for b in cls.__bases__]
        assert found[name].__doc__ == cls.__doc__
    numbers = {k: v.__name__ for k, v in vars(ctypes_errors)["_CLASSES"].items()}
    assert {k: v.__name__ for k, v in native._CLASSES.items()} == numbers  # noqa: SLF001
    assert [(m.name, int(m)) for m in native.ErrorKind] == [
        (m.name, int(m)) for m in ctypes_errors.ErrorKind
    ]
    for set_bits in (0, 31, 5):
        given = detail(b"rho", b"must be Hermitian", set_bits)
        for name, cls in expected.items():
            ours = found[name](513, given)
            theirs = cls(513, given)
            assert set(vars(ours)) == set(vars(theirs))
            assert state(ours) == state(theirs)
            assert ours.args == theirs.args


@pytest.mark.parametrize("status", [1, 2, 3, 4, 5, 6, 255, 256, 257, 513, 1026, 0x7FFF_FF01])
def test_each_status_maps_to_the_same_class(
    native: ModuleType, ctypes_errors: ModuleType, status: int
) -> None:
    """Given a C status, when the pyo3 module raises it, then the class and message match."""
    with pytest.raises(native.DiamondError) as ours:
        native._raise_status(status, "d", "must be in 1 ..= MAX_DIM")  # noqa: SLF001
    with pytest.raises(ctypes_errors.DiamondError) as theirs:
        ctypes_errors.check(status, detail(b"d", b"must be in 1 ..= MAX_DIM"))
    assert state(ours.value) == state(theirs.value)
    with pytest.raises(native.DiamondError) as checked:
        native.check(status, detail(b"d", b"must be in 1 ..= MAX_DIM", 31))
    assert type(checked.value).__name__ == type(theirs.value).__name__


@pytest.mark.parametrize(
    "case",
    [
        (1, 1 + 2 * 256, b"d", b"must be in 1 ..= MAX_DIM", ValueError),
        (2, 2, b"", b"the Jacobi iteration did not converge", ArithmeticError),
    ],
)
def test_each_rust_error_maps_to_the_same_class(
    native: ModuleType, ctypes_errors: ModuleType, case: tuple[int, int, bytes, bytes, type]
) -> None:
    """Given a core Rust error, when it is raised, then it is the ctypes class of its C status."""
    kind, status, field, reason, base = case
    with pytest.raises(base) as ours:
        native._raise_core_error(kind)  # noqa: SLF001
    with pytest.raises(ctypes_errors.DiamondError) as theirs:
        ctypes_errors.check(status, detail(field, reason))
    assert state(ours.value) == state(theirs.value)
    assert isinstance(ours.value, native.DiamondError)


def test_status_zero_raises_nothing(native: ModuleType) -> None:
    """Given status 0, when check runs, then it raises nothing."""
    assert native.check(0, detail()) is None
