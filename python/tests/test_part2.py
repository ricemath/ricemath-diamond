#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the built C library, verify part 2 against captured Rust core bits."""

import inspect
import struct

import pytest
import ricemath_diamond as diamond

I = [1.0, 0.0, 0.0, 1.0]
P = [1.0, 0.0, 0.0, 0.0]
Q = [0.0, 1.0, 0.0, 0.0]
# Captured from one direct Rust core run per precision, without calling ctypes.
# Hex encodes IEEE bits; f32 comparisons use struct.pack("<f", value).
CASES = (
    "pauli_twirl",
    "average_gate_fidelity",
    "pauli_transfer_matrix",
    "process_fidelity",
    "unitarity",
    "unitary_diamond_from_phases",
    "unitary_diamond_qubit",
    "unitary_discrimination_from_phases",
    "unitary_discrimination_qubit",
    "unitary_diamond_copies_from_phases",
    "unitary_discrimination_copies_from_phases",
    "copies_for_perfect_discrimination",
    "pauli_channel_discrimination",
    "depolarizing_discrimination",
    "qubit_ptm_discrimination",
    "diamond_lower_at",
    "diamond_lower_product",
)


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
        "unitary_diamond_qubit": (I, v),
        "unitary_discrimination_from_phases": (prior, phases),
        "unitary_discrimination_qubit": (prior, I, v),
        "unitary_diamond_copies_from_phases": (phases, copies),
        "unitary_discrimination_copies_from_phases": (prior, phases, copies),
        "copies_for_perfect_discrimination": (phases,),
        "pauli_channel_discrimination": (prior, 1, P, Q),
        "depolarizing_discrimination": (prior, 2, 0.25, 0.5),
        "qubit_ptm_discrimination": (prior, [1.0, 1.0, 1.0], [0.0, 0.0, 0.0]),
        "diamond_lower_at": (2, 2, j, [1.0, 0.0, 0.0, 0.0]),
        "diamond_lower_product": (2, 2, j, [1.0, 0.0]),
    }[name]


# Each pair is (f64, f32), captured directly from the Rust core.
BITS = {
    "pauli_twirl": [
        (
            "3ff0000000000000 0000000000000000 0000000000000000 0000000000000000",
            "3f800000 00000000 00000000 00000000",
        ),
        (
            "3fd0000000000000 3fd0000000000000 3fd0000000000000 3fd0000000000000",
            "3e800000 3e800000 3e800000 3e800000",
        ),
    ],
    "average_gate_fidelity": [("3ff0000000000000", "3f800000"), ("3fe0000000000000", "3f000000")],
    "pauli_transfer_matrix": [
        (
            "3ff0000000000000 0000000000000000 0000000000000000 0000000000000000 0000000000000000 3ff0000000000000 0000000000000000 0000000000000000 0000000000000000 0000000000000000 3ff0000000000000 0000000000000000 0000000000000000 0000000000000000 0000000000000000 3ff0000000000000",
            "3f800000 00000000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 00000000 3f800000",
        ),
        (
            "3ff0000000000000 0000000000000000 0000000000000000 0000000000000000 0000000000000000 0000000000000000 0000000000000000 0000000000000000 0000000000000000 0000000000000000 0000000000000000 0000000000000000 0000000000000000 0000000000000000 0000000000000000 0000000000000000",
            "3f800000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000",
        ),
    ],
    "process_fidelity": [("3ff0000000000000", "3f800000"), ("3fd0000000000000", "3e800000")],
    "unitarity": [("3ff0000000000000", "3f800000"), ("0000000000000000", "00000000")],
    "unitary_diamond_from_phases": [
        ("3fdfaaeed4f31577", "3efd5777"),
        ("3feeaee8744b05f0", "3f757744"),
    ],
    "unitary_diamond_qubit": [("3ff6a09e667f3bcd", "3fb504f3"), ("4000000000000000", "40000000")],
    "unitary_discrimination_from_phases": [
        ("3fe8b41cf339e089", "3f45a0e8"),
        ("3fe7abba1d12c17c", "3f3d5dd1"),
    ],
    "unitary_discrimination_qubit": [
        ("3feca62c1d6d2daa", "3f653161"),
        ("3ff0000000000000", "3f800000"),
    ],
    "unitary_diamond_copies_from_phases": [
        ("3feeaee8744b05f0", "3f757744"),
        ("4000000000000000", "40000000"),
    ],
    "unitary_discrimination_copies_from_phases": [
        ("3fea660af4498466", "3f533058"),
        ("3ff0000000000000", "3f800000"),
    ],
    "copies_for_perfect_discrimination": [
        ("401c000000000000", "40e00000"),
        ("4010000000000000", "40800000"),
    ],
    "pauli_channel_discrimination": [
        ("3ff0000000000000", "3f800000"),
        ("3ff0000000000000", "3f800000"),
    ],
    "depolarizing_discrimination": [
        ("3fe8000000000000", "3f400000"),
        ("3fe3000000000000", "3f180000"),
    ],
    "qubit_ptm_discrimination": [
        ("3fea000000000000", "3f500000"),
        ("3fec000000000000", "3f600000"),
    ],
    "diamond_lower_at": [("3ff0000000000000", "3f800000"), ("3ff0000000000000", "3f800000")],
    "diamond_lower_product": [("3ff0000000000000", "3f800000"), ("3ff0000000000000", "3f800000")],
}


@pytest.mark.parametrize("name", CASES)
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
    if bits != BITS[name][case][bool(suffix)]:
        pytest.fail(f"{name}{suffix}: {bits}")
    if isinstance(result, list) and result is not args[-1]:
        pytest.fail("array result must be the supplied output buffer")


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "args", "status", "field", "reason", "position"),
    [
        ("pauli_twirl", (0, [], [99.0]), 257, "n", "must be in 1 ..= 2", 0),
        ("unitary_diamond_from_phases", ([],), 257, "phases", "must hold 1 ..= MAX_DIM phases", 0),
        (
            "unitary_discrimination_from_phases",
            (2.0, []),
            257,
            "prior",
            "must be finite and in [0, 1]",
            0,
        ),
        ("diamond_lower_at", (0, 2, [], []), 257, "d_in", "must be in 1 ..= MAX_DIM", 0),
        (
            "unitary_diamond_copies_from_phases",
            ([0.0, 1.0], 0),
            769,
            "copies",
            "must be positive",
            2,
        ),
        (
            "copies_for_perfect_discrimination",
            ([0.0, 0.0],),
            2,
            "",
            "no perfect discrimination within u32 copies",
            None,
        ),
    ],
)
def test_errors(
    name: str,
    args: tuple,
    status: int,
    field: str,
    reason: str,
    position: int | None,
    suffix: str,
) -> None:
    """Given invalid input, preserve the C status and per-call error detail."""
    kind = diamond.NoValueError if status == 2 else diamond.InvalidInputError
    with pytest.raises(kind) as caught:
        getattr(diamond, name + suffix)(*args)
    error = caught.value
    actual = (error.status, error.name, error.reason, error.position)
    if actual != (status, field, reason, position):
        pytest.fail(f"incorrect C detail: {actual!r}")
    if name == "pauli_twirl" and args[-1] != [99.0]:
        pytest.fail("failure changed the output buffer")
    if getattr(diamond, "unitary_diamond_from_phases" + suffix)([0.0, 0.5]) <= 0:
        pytest.fail("success after an error must not reuse error details")


if __name__ == "__main__":
    raise SystemExit(pytest.main([__file__]))
