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

# Public functions from the Rust modules, using the shared C prototype table.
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
        if (kind.startswith("out_") and kind not in _OUT_ARRAYS) or (
            kind in _OUT_ARRAYS and following != name + "_len"
        ):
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
    args: list[tuple[str, str]],
    bound: dict[str, Any],
    suffix: str,
    single: ctypes.Structure | ctypes.c_double | ctypes.c_float | ctypes.c_uint32,
) -> tuple[list[Any], list[tuple[list[Any], ctypes.Array[Any], str]]]:
    """Build the C arguments; return them with the output arrays to copy back."""
    c_args: list[Any] = []
    lengths: dict[str, int] = {}
    outputs: list[tuple[list[Any], ctypes.Array[Any], str]] = []
    for item, kind in args:
        if kind == "size" and item.endswith("_len"):
            c_args.append(lengths[item[:-4]])
        elif kind in {"size", "u32"}:
            value = int(bound[item])
            if kind == "u32" and not 0 <= value < 1 << 32:
                message = f"{item} must fit uint32_t"
                raise OverflowError(message)
            c_args.append(value)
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


def _finish(
    outputs: list[tuple[list[Any], ctypes.Array[Any], str]],
    single: ctypes.Structure | ctypes.c_double | ctypes.c_float | ctypes.c_uint32,
    result_kind: str | None,
) -> object:
    """Copy the output arrays back and return the result of the call."""
    for items, c_array, kind in outputs:
        for index in range(len(items)):
            value = c_array[index]
            items[index] = value if kind == "out_real" else complex(value.re, value.im)
    if result_kind is not None:
        if isinstance(single, ctypes.Structure):
            return DiamondBounds(single.lower, single.upper)
        return single.value
    copies = [items for items, _, _ in outputs]
    return copies[0] if len(copies) == 1 else tuple(copies)


def _make(name: str, text: str, suffix: str) -> Callable[..., object]:
    """Make the Python function of one C function."""
    args = arguments(text)
    names, result_kind = _roles(args)
    _, _, bounds_type = TYPES[suffix]
    function = getattr(LIB, f"rm_diamond_{name}{suffix}")
    signature = inspect.Signature(
        [inspect.Parameter(item, inspect.Parameter.POSITIONAL_OR_KEYWORD) for item in names],
    )

    def call(*given: object, **named: object) -> object:
        bound = signature.bind(*given, **named).arguments.copy()
        if result_kind == "out_bounds":
            result_type = bounds_type
        elif result_kind == "out_u32":
            result_type = ctypes.c_uint32
        else:
            result_type = TYPES[suffix][0]
        single = result_type()
        c_args, outputs = _convert(args, bound, suffix, single)
        detail = Detail()
        check(function(*c_args, ctypes.byref(detail)), detail)
        return _finish(outputs, single, result_kind)

    call.__name__ = call.__qualname__ = name + suffix
    call.__doc__ = f"Call `rm_diamond_{name}{suffix}`; output sequences are filled and returned."
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


FUNCTIONS: dict[str, Callable[..., object]] = {
    name + suffix: _make(name, text, suffix)
    for name, text in PROTOTYPES
    if name in PUBLIC
    for suffix in TYPES
}
