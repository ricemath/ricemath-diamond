# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from the table of C prototypes by one factory."""

from __future__ import annotations

import ctypes
import inspect
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

from ._errors import check
from ._native import PROTOTYPES, TYPES, Detail, arguments, load

if TYPE_CHECKING:
    from collections.abc import Callable

LIB = load()

# Public functions of part 1, as in the Rust modules choi, eigen, bounds, norms and pauli.
PUBLIC = (
    "choi_from_kraus",
    "choi_of_unitary",
    "choi_output_trace",
    "hermitian_eigenvalues",
    "hermitian_eigen",
    "psd_sqrt",
    "diamond_bounds",
    "diamond_distance_bounds",
    "trace_norm",
    "operator_norm",
    "helstrom_success",
    "schatten_norm",
    "state_fidelity",
    "pauli_diagonal_diamond",
    "pauli_channel_diamond",
    "qubit_ptm_diamond",
    "depolarizing_diamond",
    "weyl_channel_diamond",
    "dephasing_diamond",
    "weyl_channel_choi",
)
_OUT_ARRAYS = ("out_real", "out_complex")


@dataclass(frozen=True)
class DiamondBounds:
    """Lower and upper bound of a diamond norm or distance."""

    lower: float
    upper: float


def _roles(args: list[tuple[str, str]]) -> tuple[list[str], str | None]:
    """Return the Python parameter names and the kind of a single-value result."""
    names: list[str] = []
    result = None
    for index, (name, kind) in enumerate(args):
        following = args[index + 1][0] if index + 1 < len(args) else ""
        if kind == "size" and name.endswith("_len"):
            continue
        if kind.startswith("out_") and kind not in _OUT_ARRAYS:
            result = kind
        elif kind in _OUT_ARRAYS and following != name + "_len":
            result = kind
        else:
            names.append(name)
    return names, result


def _array(kind: str, items: list[Any], suffix: str) -> ctypes.Array[Any]:
    """Copy a sequence into a C array that is never empty."""
    real, complex_type, _ = TYPES[suffix]
    if kind.endswith("real"):
        return (real * max(len(items), 1))(*[float(item) for item in items])
    values = [complex(item) for item in items]
    return (complex_type * max(len(values), 1))(*[complex_type(z.real, z.imag) for z in values])


def _convert(
    args: list[tuple[str, str]], bound: dict[str, Any], suffix: str, single: object
) -> tuple[list[Any], list[tuple[list[Any], ctypes.Array[Any], str]]]:
    """Build the C arguments; return them with the output arrays to copy back."""
    c_args: list[Any] = []
    lengths: dict[str, int] = {}
    outputs: list[tuple[list[Any], ctypes.Array[Any], str]] = []
    for item, kind in args:
        if kind == "size" and item.endswith("_len"):
            c_args.append(lengths[item[:-4]])
        elif kind == "size":
            c_args.append(int(bound[item]))
        elif kind == "real":
            c_args.append(float(bound[item]))
        elif item not in bound:
            c_args.append(ctypes.byref(single))
        else:
            lengths[item] = len(bound[item])
            c_array = _array(kind, list(bound[item]), suffix)
            c_args.append(c_array)
            if kind.startswith("out_"):
                outputs.append((bound[item], c_array, kind))
    return c_args, outputs
