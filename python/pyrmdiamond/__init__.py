# Copyright (c) 2026 Kevin J. Rice
"""Python bindings over ricemath-diamond: the pyo3 module when present, else the ctypes layer."""

from __future__ import annotations

from ._native import PROTOTYPES, TYPES, LibraryNotFoundError

try:
    from . import _native_pyo3 as _impl
except ImportError:
    from . import _functions as _impl  # the ctypes layer over the C library

    from ._errors import (
        DiamondError,
        ErrorKind,
        InvalidInputError,
        NoValueError,
        NullPointerError,
        PanicError,
        UnknownError,
        check,
    )
    from ._functions import DiamondBounds

    __version__ = _impl.LIB.rm_diamond_version().decode("ascii")
else:
    from ._native_pyo3 import (
        DiamondBounds,
        DiamondError,
        ErrorKind,
        InvalidInputError,
        NoValueError,
        NullPointerError,
        PanicError,
        UnknownError,
        __version__,
        check,
    )

FUNCTIONS = {name + suffix: getattr(_impl, name + suffix) for name, _ in PROTOTYPES for suffix in TYPES}
globals().update(FUNCTIONS)
__all__ = [
    "DiamondBounds",
    "DiamondError",
    "ErrorKind",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "__version__",
    "check",
]
__all__ += list(FUNCTIONS)
