#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the built C library, verify part 2 against captured Rust core bits."""

import ctypes
import inspect
import struct
from unittest.mock import patch

import pytest
import ricemath_diamond as diamond
from ricemath_diamond._native import Detail, load

IDENTITY = [1.0, 0.0, 0.0, 1.0]
P = [1.0, 0.0, 0.0, 0.0]
Q = [0.0, 1.0, 0.0, 0.0]
# Captured from one direct Rust core run per precision, without calling ctypes.
# Hex encodes IEEE bits; f32 comparisons use struct.pack("<f", value).


def arguments(name: str, case: int) -> tuple:
    """Build the two valid input sets of the direct Rust capture."""
    j = [0.0] * 16
    for index in [0, 3, 12, 15] if case == 0 else [0, 5, 10, 15]:
        j[index] = 1.0 if case == 0 else 0.5
    phases = [0.0, 0.5 if case == 0 else 1.0]
    v = [1.0, 0.0, 0.0, 1j] if case == 0 else [0.0, 1.0, 1.0, 0.0]
    prior, copies = (0.25, 2) if case == 0 else (0.5, 4)
    return {
        "pauli_twirl": (1, j, [0.0] * 4),
        "average_gate_fidelity": (2, j),
        "pauli_transfer_matrix": (1, j, [0.0] * 16),
        "process_fidelity": (2, j),
        "unitarity": (1, j),
        "unitary_diamond_from_phases": (phases,),
        "unitary_diamond_qubit": (IDENTITY, v),
        "unitary_discrimination_from_phases": (prior, phases),
        "unitary_discrimination_qubit": (prior, IDENTITY, v),
        "unitary_diamond_copies_from_phases": (phases, copies),
        "unitary_discrimination_copies_from_phases": (prior, phases, copies),
        "copies_for_perfect_discrimination": (phases,),
        "pauli_channel_discrimination": (prior, 1, P, Q),
        "depolarizing_discrimination": (prior, 2, 0.25, 0.5),
        "qubit_ptm_discrimination": (prior, [1.0, 1.0, 1.0], [0.0, 0.0, 0.0]),
        "diamond_lower_at": (2, 2, j, [1.0, 0.0, 0.0, 0.0]),
        "diamond_lower_product": (2, 2, j, [1.0, 0.0]),
    }[name]


BITS = {
    "pauli_twirl": (
        "3ff0000000000000 0000000000000000 0000000000000000 0000000000000000/3f800000 "
        "00000000 00000000 00000000,3fd0000000000000 3fd0000000000000 3fd0000000000000 "
        "3fd0000000000000/3e800000 3e800000 3e800000 3e800000"
    ),
    "average_gate_fidelity": "3ff0000000000000/3f800000,3fe0000000000000/3f000000",
    "pauli_transfer_matrix": (
        "3ff0000000000000 0000000000000000 0000000000000000 0000000000000000 "
        "0000000000000000 3ff0000000000000 0000000000000000 0000000000000000 "
        "0000000000000000 0000000000000000 3ff0000000000000 0000000000000000 "
        "0000000000000000 0000000000000000 0000000000000000 3ff0000000000000/3f800000 "
        "00000000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 00000000 "
        "3f800000 00000000 00000000 00000000 00000000 3f800000,3ff0000000000000 "
        "0000000000000000 0000000000000000 0000000000000000 0000000000000000 "
        "0000000000000000 0000000000000000 0000000000000000 0000000000000000 "
        "0000000000000000 0000000000000000 0000000000000000 0000000000000000 "
        "0000000000000000 0000000000000000 0000000000000000/3f800000 00000000 00000000 "
        "00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 "
        "00000000 00000000 00000000 00000000"
    ),
    "process_fidelity": "3ff0000000000000/3f800000,3fd0000000000000/3e800000",
    "unitarity": "3ff0000000000000/3f800000,0000000000000000/00000000",
    "unitary_diamond_from_phases": "3fdfaaeed4f31577/3efd5777,3feeaee8744b05f0/3f757744",
    "unitary_diamond_qubit": "3ff6a09e667f3bcd/3fb504f3,4000000000000000/40000000",
    "unitary_discrimination_from_phases": "3fe8b41cf339e089/3f45a0e8,3fe7abba1d12c17c/3f3d5dd1",
    "unitary_discrimination_qubit": "3feca62c1d6d2daa/3f653161,3ff0000000000000/3f800000",
    "unitary_diamond_copies_from_phases": "3feeaee8744b05f0/3f757744,4000000000000000/40000000",
    "unitary_discrimination_copies_from_phases": (
        "3fea660af4498466/3f533058,3ff0000000000000/3f800000"
    ),
    "copies_for_perfect_discrimination": "401c000000000000/40e00000,4010000000000000/40800000",
    "pauli_channel_discrimination": "3ff0000000000000/3f800000,3ff0000000000000/3f800000",
    "depolarizing_discrimination": "3fe8000000000000/3f400000,3fe3000000000000/3f180000",
    "qubit_ptm_discrimination": "3fea000000000000/3f500000,3fec000000000000/3f600000",
    "diamond_lower_at": "3ff0000000000000/3f800000,3ff0000000000000/3f800000",
    "diamond_lower_product": "3ff0000000000000/3f800000,3ff0000000000000/3f800000",
}


@pytest.mark.parametrize("name", tuple(BITS))
@pytest.mark.parametrize("case", [0, 1])
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_core_bits(name: str, case: int, suffix: str) -> None:
    """Given two valid inputs, each function returns the captured Rust bits."""
    function = getattr(diamond, name + suffix)
    args = arguments(name, case)
    # Named calls also verify public parameter names and ordering.
    keywords = dict(zip(inspect.signature(function).parameters, args, strict=True))
    result = function(**keywords)
    values = result if isinstance(result, list) else [result]
    if name == "copies_for_perfect_discrimination" and type(result) is not int:
        pytest.fail("copy count must be a Python int")
    fmt, integer = ("<f", "<I") if suffix else ("<d", "<Q")
    width = 8 if suffix else 16
    bits = " ".join(f"{struct.unpack(integer, struct.pack(fmt, v))[0]:0{width}x}" for v in values)
    if bits != BITS[name].split(",")[case].split("/")[bool(suffix)]:
        pytest.fail(f"{name}{suffix}: {bits}")
    if isinstance(result, list) and result is not args[-1]:
        pytest.fail("array result must be the supplied output buffer")


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "args", "expected"),
    [
        ("pauli_twirl", (0, [], [99.0]), (257, "n", "must be in 1 ..= 2", 0)),
        (
            "unitary_diamond_from_phases",
            ([],),
            (257, "phases", "must hold 1 ..= MAX_DIM phases", 0),
        ),
        (
            "unitary_discrimination_from_phases",
            (2.0, []),
            (257, "prior", "must be finite and in [0, 1]", 0),
        ),
        ("diamond_lower_at", (0, 2, [], []), (257, "d_in", "must be in 1 ..= MAX_DIM", 0)),
        (
            "unitary_diamond_copies_from_phases",
            ([0.0, 1.0], 0),
            (769, "copies", "must be positive", 2),
        ),
        (
            "copies_for_perfect_discrimination",
            ([0.0, 0.0],),
            (2, "", "no perfect discrimination within u32 copies", None),
        ),
    ],
)
def test_errors(name: str, args: tuple, expected: tuple, suffix: str) -> None:
    """Given invalid input, preserve the C status and per-call error detail."""
    kind = {2: diamond.NoValueError}.get(expected[0], diamond.InvalidInputError)
    with pytest.raises(kind) as caught:
        getattr(diamond, name + suffix)(*args)
    error = caught.value
    actual = (error.status, error.name, error.reason, error.position)
    if actual != expected:
        pytest.fail(f"incorrect C detail: {actual!r}")
    if name == "pauli_twirl" and args[-1] != [99.0]:
        pytest.fail("failure changed the output buffer")
    if getattr(diamond, "unitary_diamond_from_phases" + suffix)([0.0, 0.5]) <= 0:
        pytest.fail("success after an error must not reuse error details")


@pytest.mark.parametrize("copies", [-1, 1 << 32])
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_copy_range(copies: int, suffix: str) -> None:
    """Given an out-of-range count, reject it before ctypes can wrap it."""
    with pytest.raises(OverflowError, match="copies must fit uint32_t"):
        getattr(diamond, "unitary_diamond_copies_from_phases" + suffix)([0.0, 0.5], copies)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_null_pointer_boundary_order(suffix: str) -> None:
    """Given null C pointers, when checked, then pointer order precedes core validation."""
    lib = load()
    function = getattr(lib, "rm_diamond_trace_norm" + suffix)
    real = ctypes.c_float if suffix else ctypes.c_double
    complex_type = function.argtypes[1]._type_
    matrix = (complex_type * 1)(complex_type(1, 0))
    output = real(99)
    for dimension, source, target, position, field in [
        (0, None, None, 1, "a"),
        (0, matrix, None, 3, "out"),
        (0, matrix, ctypes.byref(output), 0, "d"),
    ]:
        detail = Detail()
        status = function(dimension, source, 1, target, ctypes.byref(detail))
        kind = 1 if field == "d" else 3
        expected = kind + 256 * (position + 1)
        assert (status, detail.code, detail.field.decode()) == (expected, expected, field)
        error_class = diamond.InvalidInputError if kind == 1 else diamond.NullPointerError
        with pytest.raises(error_class) as caught:
            diamond.check(status, detail)
        assert (caught.value.kind, caught.value.position, caught.value.name) == (
            kind,
            position,
            field,
        )
        assert caught.value.reason
        assert struct.pack(">d", output.value) == struct.pack(">d", 99)
    # A null optional detail is accepted, and a subsequent call succeeds.
    assert function(1, matrix, 1, ctypes.byref(output), None) == 0
    assert struct.pack(">d", output.value) == struct.pack(">d", 1)


@pytest.mark.parametrize(
    ("kind", "error_class"),
    [
        (1, diamond.InvalidInputError),
        (2, diamond.NoValueError),
        (3, diamond.NullPointerError),
        (4, diamond.PanicError),
        (5, diamond.UnknownError),
        (127, diamond.UnknownError),
    ],
)
def test_error_translation_boundary(kind: int, error_class: type) -> None:
    """Given an ABI status, when translated, then class and marked details survive."""
    # Panic needs an internal library defect; Unknown needs a future core variant.
    # Injecting statuses tests the public translator without claiming a native trigger.
    status = kind + 512
    detail = Detail(
        code=status,
        set=31,
        expected=4,
        found=2,
        index=1,
        expected_value=1.5,
        found_value=0.5,
        field=b"p",
        reason=b"boundary",
    )
    with pytest.raises(error_class) as caught:
        diamond.check(status, detail)
    error = caught.value
    assert (error.status, error.kind, error.position, error.name, error.reason) == (
        status,
        kind,
        1,
        "p",
        "boundary",
    )
    assert (error.expected, error.found, error.index) == (4, 2, 1)
    assert struct.pack(">dd", error.expected_value, error.found_value) == struct.pack(
        ">dd", 1.5, 0.5
    )
    detail.set = 0
    with pytest.raises(error_class) as unmarked:
        diamond.check(status, detail)
    assert all(
        getattr(unmarked.value, name) is None
        for name in ("expected", "found", "index", "expected_value", "found_value")
    )
    diamond.check(0, detail)


def test_missing_library_boundary() -> None:
    """Given an absent library, when loaded, then the binding names its search inputs."""
    with (
        patch("ricemath_diamond._native.Path.is_file", return_value=False),
        pytest.raises(diamond.LibraryNotFoundError, match=r"RICEMATH_DIAMOND_LIB=.*default"),
    ):
        load()


if __name__ == "__main__":
    raise SystemExit(pytest.main([__file__]))
