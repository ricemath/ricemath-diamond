# Copyright (c) 2026 Kevin J. Rice
"""Python bindings over ricemath-diamond: the pyo3 module when present, else the ctypes layer."""

from __future__ import annotations

import importlib

from ._native import PROTOTYPES, TYPES, LibraryNotFoundError

try:
    _impl = importlib.import_module("._native_pyo3", __package__)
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
    from ._native_pyo3 import (  # pyright: ignore[reportMissingImports]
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

_NAMES = [name + suffix for name, _ in PROTOTYPES for suffix in TYPES]
FUNCTIONS = {name: getattr(_impl, "FUNCTIONS", vars(_impl))[name] for name in _NAMES}
from ._forms import wrap as _wrap  # noqa: E402
from ._forms_table import FORMS as _FORMS  # noqa: E402

# `FUNCTIONS` keeps the backend functions; the public name of a function with number forms looks
# at the types of its arguments (docs/number-forms.tsv) and calls the backend for float input.
globals().update(FUNCTIONS)
for _name in _FORMS:
    globals()[_name] = _wrap(_name, FUNCTIONS[_name], FUNCTIONS[_name + "_f32"])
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
__all__ += list(FUNCTIONS)  # pyright: ignore[reportUnsupportedDunderAll]
