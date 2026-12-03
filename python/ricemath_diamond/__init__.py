# Copyright (c) 2026 Kevin J. Rice
"""Pure-Python ctypes bindings over the ricemath-diamond C library (part 1)."""

from __future__ import annotations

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
from ._functions import FUNCTIONS, LIB, DiamondBounds
from ._native import LibraryNotFoundError

globals().update(FUNCTIONS)
__version__ = LIB.rm_diamond_version().decode("ascii")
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
__all__.extend(FUNCTIONS)
