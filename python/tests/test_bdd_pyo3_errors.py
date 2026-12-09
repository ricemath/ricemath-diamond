# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/pyo3_errors.feature: the pyo3 error classes match the ctypes layer."""

from __future__ import annotations

import enum
import importlib.machinery
import importlib.util
from types import ModuleType, SimpleNamespace

import pyo3_build
import pytest


@pytest.fixture(scope="module")
def layers(tmp_path_factory: pytest.TempPathFactory) -> tuple[ModuleType, ModuleType]:
    """Load the built pyo3 module by its full name, and `_errors.py` alone (no C library)."""
    path = pyo3_build.build_and_stage(tmp_path_factory.mktemp("pyo3"))
    errors = pyo3_build.ROOT / "python" / "pyrmathdiamond" / "_errors.py"
    native = importlib.machinery.ExtensionFileLoader(pyo3_build.NAME, str(path))
    loaders = (
        (pyo3_build.NAME, path, native),
        ("pyo3_test_ctypes_errors", errors, None),
    )
    modules = []
    for name, location, loader in loaders:
        spec = importlib.util.spec_from_file_location(name, location, loader=loader)
        assert spec is not None
        assert spec.loader is not None
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        modules.append(module)
    return modules[0], modules[1]


def detail(field: bytes = b"", reason: bytes = b"", set_bits: int = 0) -> SimpleNamespace:
    """Build a detail object with the attributes of the ctypes struct `Detail`."""
    numbers = {"expected": 3, "found": 4, "index": 5, "expected_value": 0.5, "found_value": 1.5}
    return SimpleNamespace(field=field, reason=reason, set=set_bits, **numbers)


def state(error: BaseException) -> tuple:
    """Class name, message, arguments and every field of an error."""
    return (type(error).__name__, str(error), error.args, vars(error))


def test_error_classes_match_the_ctypes_layer(layers: tuple[ModuleType, ModuleType]) -> None:
    """Given _errors.py, then each class has the same name, bases, fields and status number."""
    native, ctypes_errors = layers
    found, expected = (
        {
            k: v
            for k, v in vars(m).items()
            if isinstance(v, type)
            and v.__module__ == m.__name__
            and issubclass(v, (BaseException, enum.Enum))
        }
        for m in layers
    )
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
            ours = found[name]
            if issubclass(cls, BaseException):
                assert issubclass(ours, BaseException)
                assert state(ours(513, given)) == state(cls(513, given))
    assert native.check(0, detail()) is None


DIM = (b"d", b"must be in 1 ..= MAX_DIM")
STATUSES = [1, 2, 3, 4, 5, 6, 255, 256, 257, 513, 1026, 0x7FFF_FF01]


@pytest.mark.parametrize(
    ("code", "status", "given"),
    [(s, s, detail(*DIM)) for s in STATUSES]
    + [(-1, 513, detail(*DIM)), (-2, 2, detail(b"", b"the Jacobi iteration did not converge"))],
)
def test_each_status_maps_to_the_same_class(
    layers: tuple[ModuleType, ModuleType], code: int, status: int, given: SimpleNamespace
) -> None:
    """Given a C status or a core Rust error, when it is raised, then class and message match."""
    native, ctypes_errors = layers
    with pytest.raises(native.DiamondError) as ours:
        vars(native)["_raise"](code, *(text.decode() for text in DIM))
    with pytest.raises(ctypes_errors.DiamondError) as theirs:
        ctypes_errors.check(status, given)
    assert state(ours.value) == state(theirs.value)
