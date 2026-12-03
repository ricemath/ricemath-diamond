# Copyright (c) 2026 Kevin J. Rice
"""Compare identity and T channels, with the same output as the C example."""

import sys

import ricemath_diamond as diamond

# Exact binary64 phase pi/4 and T-matrix entries, as used by the C example.
phases = [0.0, float.fromhex("0x1.921fb54442d18p-1")]
identity = [1, 0, 0, 1]
t = [1, 0, 0, complex(0.7071067811865476, 0.7071067811865475)]
h = [2, -1j, 1j, 2]

sys.stdout.write(f"phases: {diamond.unitary_diamond_from_phases(phases):.15g}\n")
sys.stdout.write(f"qubit: {diamond.unitary_diamond_qubit(identity, t):.15g}\n")
j = diamond.choi_of_unitary(2, identity, [0j] * 16)
k = diamond.choi_of_unitary(2, t, [0j] * 16)
bounds = diamond.diamond_distance_bounds(2, 2, j, k)
sys.stdout.write(f"bounds: {bounds.lower:.15g} {bounds.upper:.15g}\n")
sys.stdout.write(f"depolarizing: {diamond.depolarizing_diamond(2, 0.1, 0.3):.15g}\n")
values = diamond.hermitian_eigenvalues(2, h, [0.0] * 2)
sys.stdout.write(f"eigenvalues: {values[0]:.15g} {values[1]:.15g}\n")
sys.stdout.write(f"f32 phases: {diamond.unitary_diamond_from_phases_f32(phases):.6g}\n")
try:
    diamond.depolarizing_diamond(17, 0, 0)
except diamond.InvalidInputError as error:
    sys.stdout.write(
        f"error: {error.status} kind={error.kind} {error.kind_name} "
        f"position={error.position} field={error.name}\n",
    )
