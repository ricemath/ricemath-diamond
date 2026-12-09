# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/pyo3_parity.feature: the pyo3 functions match the ctypes layer."""

from __future__ import annotations

import array
import ast
import cmath
import importlib.machinery
import importlib.util
import inspect
import math
import struct
import threading
from typing import TYPE_CHECKING, Any

import pyo3_build
import pytest
from pyrmathdiamond import _functions, _native
from pyrmathdiamond._errors import DiamondError

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

CTYPES = _functions.FUNCTIONS
NAMES = list(CTYPES)
# Lengths of the output sequences, by function (d = 2, n = 1, d_in = d_out = 2).
OUT_LEN = {
    "psd_sqrt": 4,
    "choi_from_kraus": 16,
    "choi_of_unitary": 16,
    "choi_output_trace": 4,
    "weyl_channel_choi": 16,
    "pauli_twirl": 4,
    "pauli_transfer_matrix": 16,
}


@pytest.fixture(scope="module")
def native(tmp_path_factory: pytest.TempPathFactory) -> ModuleType:
    """Build and load the pyo3 module by its full name."""
    path = pyo3_build.build_and_stage(tmp_path_factory.mktemp("pyo3"))
    loader = importlib.machinery.ExtensionFileLoader(pyo3_build.NAME, str(path))
    spec = importlib.util.spec_from_file_location(pyo3_build.NAME, path, loader=loader)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def matrices() -> dict[str, Any]:
    """Test matrices made by arithmetic: a state, two unitaries and a Choi matrix."""
    c, s = math.cos(0.3), math.sin(0.3)
    phase = cmath.exp(0.2j)
    u = [1, 0, 0, phase]
    v = [c, -s, s, c]
    choi = _functions.FUNCTIONS["choi_of_unitary"](2, v, [0j] * 16)
    rho = [0.625, 0.125 - 0.0625j, 0.125 + 0.0625j, 0.375]
    return {"u": u, "v": v, "j": choi, "rho": rho}


def arguments(name: str) -> list[Any]:
    """Fresh arguments of one function, by C parameter name and kind."""
    base = name.removesuffix("_f32")
    text = dict(_native.PROTOTYPES)[base]
    m = matrices()
    reals = {"c": [0.5, -0.25, 0.125, 0.0], "a": [0.875, 0.75, 0.625], "b": [0.125, 0.25, 0.375]}
    four = {"p": [0.625, 0.125, 0.125, 0.125], "q": [0.375, 0.25, 0.25, 0.125]}
    complexes = {"a": m["rho"], "rho": m["rho"], "sigma": m["rho"], "u": m["u"], "v": m["v"]}
    complexes |= {"kraus": m["v"], "j": m["j"], "j1": m["j"], "ket": [0.5] * 4}
    complexes["j2"] = _functions.FUNCTIONS["choi_of_unitary"](2, m["u"], [0j] * 16)
    args = _native.arguments(text)
    given: dict[str, Any] = {}
    for item, kind in args:
        if kind == "size":
            given[item] = 1 if item == "n" else 2
        elif kind == "real":
            given[item] = {"prior": 0.5, "p": 3.0 if base == "schatten_norm" else 0.25}.get(
                item, 0.125
            )
        elif kind == "u32":
            given[item] = 3
        elif kind == "in_real":
            pick = (
                reals
                if base.startswith("qubit_ptm")
                else {"phases": [0.0, 1.0, 2.5], **reals, **four}
            )
            given[item] = list(pick[item])
        elif kind == "in_complex":
            given[item] = list(complexes[item])
        elif kind == "out_real":
            given[item] = [0.0] * OUT_LEN.get(base, 2)
        elif kind == "out_complex":
            given[item] = [0j] * OUT_LEN.get(base, 4)
    roles = vars(_functions)["_roles"]
    return [given[item] for item in roles(args)[0]]


def bits(value: object) -> object:
    """Return a result in bits, so -0.0 and NaN compare exactly."""
    if isinstance(value, float):
        return struct.pack("<d", value)
    if isinstance(value, complex):
        return (bits(value.real), bits(value.imag))
    if isinstance(value, (list, tuple, array.array)):
        return [bits(item) for item in value]
    if hasattr(value, "lower"):
        pair: Any = value
        return ("bounds", bits(pair.lower), bits(pair.upper))
    return value


def outcome(function: Callable[..., object], *given: object, **named: object) -> tuple[Any, ...]:
    """Return the result in bits, or the name of the raised error class and its status."""
    try:
        return ("ok", bits(function(*given, **named)))
    except (DiamondError, ArithmeticError, LookupError, OSError, TypeError, ValueError) as error:
        return ("error", type(error).__name__, getattr(error, "status", None))


def test_public_names_match(native: ModuleType) -> None:
    """Given both layers, then each public name exists in both with the same signature."""
    for name in NAMES:
        found = getattr(native, name)
        assert str(inspect.signature(found)) == str(inspect.signature(CTYPES[name])), name
    classes = ("DiamondError", "InvalidInputError", "NoValueError", "DiamondBounds", "check")
    assert all(hasattr(native, item) for item in classes)


def test_f64_and_f32_results_match(native: ModuleType) -> None:
    """Given the same inputs to both layers, then the results are equal in bits."""
    good = 0
    for name in NAMES:
        expected = outcome(CTYPES[name], *arguments(name))
        assert outcome(getattr(native, name), *arguments(name)) == expected, name
        good += expected[0] == "ok"
    assert good >= len(NAMES) - 8
    for name in ("trace_norm", "trace_norm_f32", "unitary_diamond_copies_from_phases"):
        bad = arguments(name)
        bad[0] = -1 if name.startswith("trace") else bad[0]
        bad[-1] = 1 << 40 if name.startswith("unitary") else bad[-1]
        assert outcome(getattr(native, name), *bad) == outcome(CTYPES[name], *bad)


def test_buffer_inputs_and_bad_buffers(native: ModuleType) -> None:
    """Given buffers of each kind, then both layers give the same result or error class."""
    values = [0.5, -0.25, 0.125, 0.0]
    inputs = [
        array.array("d", values),
        array.array("f", values),
        memoryview(array.array("d", values * 2))[::2],
        array.array("i", [1, 0, 0, 0]),
        bytes([1, 0, 0, 0]),
        "abcd",
        array.array("d", values[:3]),
    ]
    for given in inputs:
        for name in ("pauli_diagonal_diamond", "pauli_diagonal_diamond_f32"):
            assert outcome(getattr(native, name), 1, given) == outcome(CTYPES[name], 1, given)
    rho = array.array("d", [0.75, 0.0, 0.0, 0.25])
    for name in ("trace_norm", "hermitian_eigenvalues_f32"):
        extra = [array.array("d", [0.0, 0.0])] if "eigen" in name else []
        assert outcome(getattr(native, name), 2, rho, *extra) == outcome(
            CTYPES[name], 2, rho, *extra
        )


def test_defaults_match(native: ModuleType) -> None:
    """Given an omitted parameter, then both layers use the same default or raise TypeError."""
    for name in NAMES:
        ours = inspect.signature(getattr(native, name)).parameters.values()
        theirs = inspect.signature(CTYPES[name]).parameters.values()
        assert [p.default for p in ours] == [p.default for p in theirs], name
        given = arguments(name)[:-1]
        assert outcome(getattr(native, name), *given)[:2] == outcome(CTYPES[name], *given)[:2]
    named = dict(zip(("d", "p", "q"), (2, 0.25, 0.125), strict=True))
    assert outcome(native.depolarizing_diamond, **named) == outcome(
        CTYPES["depolarizing_diamond"], **named
    )


def test_stubs_match_signatures() -> None:
    """Given the stubs, then each public name has a stub with the same parameters and defaults."""
    tree = ast.parse(
        (pyo3_build.ROOT / "python" / "pyrmathdiamond" / "__init__.pyi").read_text("utf-8")
    )
    stubs = {node.name: node.args for node in tree.body if isinstance(node, ast.FunctionDef)}
    for name in NAMES:
        parameters = list(inspect.signature(CTYPES[name]).parameters.values())
        assert [a.arg for a in stubs[name].args] == [p.name for p in parameters], name
        assert len(stubs[name].defaults) == sum(p.default is not p.empty for p in parameters), name


def test_gil_released_for_pure_math(native: ModuleType) -> None:
    """Given two threads calling a pure-math function, then both finish with correct results."""
    name = "hermitian_eigen"
    expected = outcome(CTYPES[name], *arguments(name))
    results: list[object] = []

    def run() -> None:
        results.extend(outcome(getattr(native, name), *arguments(name)) for _ in range(200))

    threads = [threading.Thread(target=run) for _ in range(2)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join(timeout=30)
    assert len(results) == 400
    assert all(result == expected for result in results)
