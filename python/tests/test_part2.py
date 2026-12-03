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
    for index in ([0, 3, 12, 15] if case == 0 else [0, 5, 10, 15]):
        j[index] = 1.0 if case == 0 else 0.5
    phases = [0.0, 0.5 if case == 0 else 1.0]
    v = [1.0, 0.0, 0.0, 1j] if case == 0 else [0.0, 1.0, 1.0, 0.0]
    prior, copies = (0.25, 2) if case == 0 else (0.5, 4)
    return {
        "pauli_twirl": (1, j, [0.0] * 4,),
        "average_gate_fidelity": (2, j,),
        "pauli_transfer_matrix": (1, j, [0.0] * 16,),
        "process_fidelity": (2, j,),
        "unitarity": (1, j,),
        "unitary_diamond_from_phases": (phases,),
        "unitary_diamond_qubit": (I, v,),
        "unitary_discrimination_from_phases": (prior, phases,),
        "unitary_discrimination_qubit": (prior, I, v,),
        "unitary_diamond_copies_from_phases": (phases, copies,),
        "unitary_discrimination_copies_from_phases": (prior, phases, copies,),
        "copies_for_perfect_discrimination": (phases,),
        "pauli_channel_discrimination": (prior, 1, P, Q,),
        "depolarizing_discrimination": (prior, 2, 0.25, 0.5,),
        "qubit_ptm_discrimination": (prior, [1.0, 1.0, 1.0], [0.0, 0.0, 0.0],),
        "diamond_lower_at": (2, 2, j, [1.0, 0.0, 0.0, 0.0],),
        "diamond_lower_product": (2, 2, j, [1.0, 0.0],),
    }[name]
