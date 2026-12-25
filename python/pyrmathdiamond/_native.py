# Copyright (c) 2026 Kevin J. Rice
"""Load the C library and describe its functions for ctypes."""

from __future__ import annotations

import ctypes
import importlib.util
import os
import sys
from pathlib import Path

ENV_NAME = "RICEMATH_DIAMOND_LIB"
_SUFFIX = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
_FILE = ("" if sys.platform == "win32" else "lib") + "ricemath_diamond_capi" + _SUFFIX


class LibraryNotFoundError(OSError):
    """The C library is in none of the three searched places."""


class Detail(ctypes.Structure):
    """Mirror of `rm_diamond_error_detail`."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


def _pair(real: type) -> tuple[type, type]:
    """Make the complex and the bounds structure of one float type."""
    complex_type = type("Complex", (ctypes.Structure,), {"_fields_": (("re", real), ("im", real))})
    bounds_type = type(
        "Bounds",
        (ctypes.Structure,),
        {"_fields_": (("lower", real), ("upper", real))},
    )
    return complex_type, bounds_type


TYPES = {
    "": (ctypes.c_double, *_pair(ctypes.c_double)),
    "_f32": (ctypes.c_float, *_pair(ctypes.c_float)),
}

_EIGEN = (
    "d:size a:in_complex a_len:size values:out_real values_len:size"
    " vectors:out_complex vectors_len:size"
)
_HELSTROM = (
    "d:size prior:real rho:in_complex rho_len:size sigma:in_complex sigma_len:size out:out_real"
)
# Every C function in the export order of capi/src/lib.rs: "name:kind" arguments in C order,
# outputs last; `detail` is added by `bind`. The `_f32` twin has the same arguments.
PROTOTYPES = (
    ("pauli_diagonal_diamond", "n:size c:in_real c_len:size out:out_real"),
    ("pauli_channel_diamond", "n:size p:in_real p_len:size q:in_real q_len:size out:out_real"),
    ("qubit_ptm_diamond", "a:in_real a_len:size b:in_real b_len:size out:out_real"),
    ("depolarizing_diamond", "d:size p:real q:real out:out_real"),
    ("unitary_diamond_from_phases", "phases:in_real phases_len:size out:out_real"),
    ("unitary_diamond_qubit", "u:in_complex u_len:size v:in_complex v_len:size out:out_real"),
    (
        "unitary_discrimination_from_phases",
        "prior:real phases:in_real phases_len:size out:out_real",
    ),
    (
        "unitary_discrimination_qubit",
        "prior:real u:in_complex u_len:size v:in_complex v_len:size out:out_real",
    ),
    (
        "hermitian_eigenvalues",
        "d:size a:in_complex a_len:size values:out_real values_len:size",
    ),
    (
        "hermitian_eigen",
        _EIGEN,
    ),
    ("psd_sqrt", "d:size a:in_complex a_len:size out:out_complex out_len:size"),
    ("trace_norm", "d:size a:in_complex a_len:size out:out_real"),
    ("operator_norm", "d:size a:in_complex a_len:size out:out_real"),
    (
        "helstrom_success",
        _HELSTROM,
    ),
    (
        "choi_from_kraus",
        "d_in:size d_out:size kraus:in_complex kraus_len:size out:out_complex out_len:size",
    ),
    ("choi_of_unitary", "d:size u:in_complex u_len:size out:out_complex out_len:size"),
    (
        "choi_output_trace",
        "d_in:size d_out:size j:in_complex j_len:size out:out_complex out_len:size",
    ),
    ("diamond_bounds", "d_in:size d_out:size j:in_complex j_len:size out:out_bounds"),
    (
        "diamond_distance_bounds",
        "d_in:size d_out:size j1:in_complex j1_len:size j2:in_complex j2_len:size out:out_bounds",
    ),
    (
        "diamond_lower_at",
        "d_in:size d_out:size j:in_complex j_len:size sigma:in_complex sigma_len:size out:out_real",
    ),
    (
        "diamond_lower_product",
        "d_in:size d_out:size j:in_complex j_len:size ket:in_complex ket_len:size out:out_real",
    ),
    ("pauli_twirl", "n:size j:in_complex j_len:size out:out_real out_len:size"),
    ("average_gate_fidelity", "d:size j:in_complex j_len:size out:out_real"),
    ("schatten_norm", "d:size a:in_complex a_len:size p:real out:out_real"),
    (
        "state_fidelity",
        "d:size rho:in_complex rho_len:size sigma:in_complex sigma_len:size out:out_real",
    ),
    ("weyl_channel_diamond", "d:size p:in_real p_len:size q:in_real q_len:size out:out_real"),
    ("dephasing_diamond", "d:size p:real q:real out:out_real"),
    ("weyl_channel_choi", "d:size p:in_real p_len:size out:out_complex out_len:size"),
    ("pauli_transfer_matrix", "n:size j:in_complex j_len:size out:out_real out_len:size"),
    ("process_fidelity", "d:size j:in_complex j_len:size out:out_real"),
    ("unitarity", "n:size j:in_complex j_len:size out:out_real"),
    (
        "unitary_diamond_copies_from_phases",
        "phases:in_real phases_len:size copies:u32 out:out_real",
    ),
    (
        "unitary_discrimination_copies_from_phases",
        "prior:real phases:in_real phases_len:size copies:u32 out:out_real",
    ),
    ("copies_for_perfect_discrimination", "phases:in_real phases_len:size out:out_u32"),
    (
        "pauli_channel_discrimination",
        "prior:real n:size p:in_real p_len:size q:in_real q_len:size out:out_real",
    ),
    ("depolarizing_discrimination", "prior:real d:size p:real q:real out:out_real"),
    (
        "qubit_ptm_discrimination",
        "prior:real a:in_real a_len:size b:in_real b_len:size out:out_real",
    ),
)
FIXED = ("rm_diamond_error_kind", "rm_diamond_error_kind_name", "rm_diamond_version")


def arguments(text: str) -> list[tuple[str, str]]:
    """Split a prototype text into (name, kind) pairs."""
    pairs = [item.split(":") for item in text.split()]
    return [(name, kind) for name, kind in pairs]


def _ctype(kind: str, suffix: str) -> type:
    """Return the ctypes type of an argument kind."""
    real, complex_type, bounds_type = TYPES[suffix]
    table = {
        "size": ctypes.c_size_t,
        "u32": ctypes.c_uint32,
        "out_u32": ctypes.POINTER(ctypes.c_uint32),
        "real": real,
        "in_real": ctypes.POINTER(real),
        "out_real": ctypes.POINTER(real),
        "in_complex": ctypes.POINTER(complex_type),
        "out_complex": ctypes.POINTER(complex_type),
        "out_bounds": ctypes.POINTER(bounds_type),
    }
    return table[kind]


def bind(lib: ctypes.CDLL) -> None:
    """Set the argument and result types of every function."""
    for name, text in PROTOTYPES:
        for suffix in TYPES:
            function = getattr(lib, f"rm_diamond_{name}{suffix}")
            kinds = [_ctype(kind, suffix) for _, kind in arguments(text)]
            function.argtypes = [*kinds, ctypes.POINTER(Detail)]
            function.restype = ctypes.c_int32
    lib.rm_diamond_error_kind.argtypes = [ctypes.c_int32]
    lib.rm_diamond_error_kind.restype = ctypes.c_int32
    lib.rm_diamond_error_kind_name.argtypes = [ctypes.c_int32]
    lib.rm_diamond_error_kind_name.restype = ctypes.c_char_p
    lib.rm_diamond_version.argtypes = []
    lib.rm_diamond_version.restype = ctypes.c_char_p


def _module_file() -> Path | None:
    """Return the file of the pyo3 module without importing it."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec is not None and spec.origin else None


def load() -> ctypes.CDLL:
    """Find, open and bind the library."""
    bundled = Path(__file__).resolve().parent / "_lib" / _FILE
    default = Path(__file__).resolve().parents[2] / "target" / "release" / _FILE
    module = _module_file()
    given = os.environ.get(ENV_NAME)
    path = Path(given) if given else bundled if bundled.is_file() else default
    if not given and not bundled.is_file() and not default.is_file() and module is not None:
        path = module  # the exports are kept in the module file (python/pyo3/src/keep.rs)
    if not path.is_file():
        message = (
            f"library not found: {ENV_NAME}={given!r}; wheel {bundled}; default {default};"
            f" module file {module}"
        )
        raise LibraryNotFoundError(message)
    lib = ctypes.CDLL(str(path))
    bind(lib)
    return lib
