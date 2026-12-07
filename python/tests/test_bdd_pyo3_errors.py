# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/pyo3_errors.feature: the pyo3 error classes match the ctypes layer."""

from __future__ import annotations

import importlib.util
from types import ModuleType, SimpleNamespace

import pyo3_build
import pytest

FIELDS = (
    "status",
    "kind",
    "kind_name",
    "name",
    "reason",
    "position",
    "expected",
    "found",
)


@pytest.fixture(scope="module")
def native(tmp_path_factory: pytest.TempPathFactory) -> ModuleType:
    """Load the built pyo3 module under its full name."""
    return pyo3_build.load(pyo3_build.build_and_stage(tmp_path_factory.mktemp("pyo3")))


@pytest.fixture(scope="module")
def ctypes_errors() -> ModuleType:
    """`python/pyrmdiamond/_errors.py`, loaded alone (it needs no C library)."""
    path = pyo3_build.ROOT / "python" / "pyrmdiamond" / "_errors.py"
    spec = importlib.util.spec_from_file_location("pyo3_test_ctypes_errors", path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def classes(module: ModuleType) -> dict[str, type]:
    """Return the exception classes defined in a module, by name."""
    items = vars(module).items()
    return {k: v for k, v in items if isinstance(v, type) and v.__module__ == module.__name__}


def detail(field: bytes = b"", reason: bytes = b"", set_bits: int = 0) -> SimpleNamespace:
    """Build a detail object with the attributes of the ctypes struct `Detail`."""
    numbers = {
        "expected": 3,
        "found": 4,
        "index": 5,
        "expected_value": 0.5,
        "found_value": 1.5,
    }
    return SimpleNamespace(field=field, reason=reason, set=set_bits, **numbers)


def state(error: BaseException) -> tuple:
    """Class name, message, arguments and the fields of an error."""
    return (
        type(error).__name__,
        str(error),
        error.args,
        *(getattr(error, n) for n in FIELDS),
    )


def test_error_classes_match_the_ctypes_layer(
    native: ModuleType, ctypes_errors: ModuleType
) -> None:
    """Given _errors.py, then each class has the same name, bases, fields and status number."""
    expected, found = classes(ctypes_errors), classes(native)
    assert "DiamondError" in expected
    assert sorted(found) == sorted(expected)
    for name, cls in expected.items():
        assert [b.__name__ for b in found[name].__bases__] == [b.__name__ for b in cls.__bases__]
    numbers = {k: v.__name__ for k, v in vars(ctypes_errors)["_CLASSES"].items()}
    assert {k: v.__name__ for k, v in vars(native)["_CLASSES"].items()} == numbers
    assert [(m.name, int(m)) for m in native.ErrorKind] == [
        (m.name, int(m)) for m in ctypes_errors.ErrorKind
    ]
    for set_bits in (0, 31, 5):
        given = detail(b"rho", b"must be Hermitian", set_bits)
        for name, cls in expected.items():
            if issubclass(cls, BaseException):
                ours, theirs = found[name](513, given), cls(513, given)
                assert vars(ours) == vars(theirs)
                assert state(ours) == state(theirs)


@pytest.mark.parametrize("status", [0, 1, 2, 3, 4, 5, 6, 255, 256, 257, 513, 1026, 0x7FFF_FF01])
def test_each_status_maps_to_the_same_class(
    native: ModuleType, ctypes_errors: ModuleType, status: int
) -> None:
    """Given a C status, when the pyo3 module raises it, then the class and message match."""
    given = detail(b"d", b"must be in 1 ..= MAX_DIM")
    if status == 0:
        assert native.check(0, given) is None
        return
    with pytest.raises(native.DiamondError) as ours:
        vars(native)["_raise_status"](status, "d", "must be in 1 ..= MAX_DIM")
    with pytest.raises(ctypes_errors.DiamondError) as theirs:
        ctypes_errors.check(status, given)
    assert state(ours.value) == state(theirs.value)


@pytest.mark.parametrize(
    ("kind", "status", "field", "reason"),
    [
        (1, 513, b"d", b"must be in 1 ..= MAX_DIM"),
        (2, 2, b"", b"the Jacobi iteration did not converge"),
    ],
)
def test_each_rust_error_maps_to_the_same_class(
    native: ModuleType,
    ctypes_errors: ModuleType,
    kind: int,
    status: int,
    field: bytes,
    reason: bytes,
) -> None:
    """Given a core Rust error, when it is raised, then it is the ctypes class of its C status."""
    with pytest.raises(native.DiamondError) as ours:
        vars(native)["_raise_core_error"](kind)
    with pytest.raises(ctypes_errors.DiamondError) as theirs:
        ctypes_errors.check(status, detail(field, reason))
    assert state(ours.value) == state(theirs.value)
