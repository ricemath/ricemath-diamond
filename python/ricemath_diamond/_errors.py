# Copyright (c) 2026 Kevin J. Rice
"""Error classes: one per kind of the C library, built from a code and a detail struct."""

from __future__ import annotations

import enum
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from ._native import Detail

_FIRST_POSITION = 256
_FLAGS = {1: "expected", 2: "found", 4: "index", 8: "expected_value", 16: "found_value"}


class ErrorKind(enum.IntEnum):
    """Kind of an error code, the low byte of the status."""

    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class DiamondError(Exception):
    """Base class of every error of the C library."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy the status and the marked fields of one detail struct."""
        self.status = status
        self.kind = status & 255
        known = self.kind in {int(item) for item in ErrorKind}
        self.kind_name = ErrorKind(self.kind).name.lower() if known else "unknown"
        self.name = detail.field.decode("utf-8", "replace")
        self.reason = detail.reason.decode("utf-8", "replace")
        self.position = (status >> 8) - 1 if status >= _FIRST_POSITION else None
        for flag, field in _FLAGS.items():
            setattr(self, field, getattr(detail, field) if detail.set & flag else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(DiamondError, ValueError):
    """An input is invalid."""


class NoValueError(DiamondError, ArithmeticError):
    """The numeric method gives no value."""


class NullPointerError(DiamondError):
    """A pointer argument is null."""


class PanicError(DiamondError):
    """The library had an internal error."""


class UnknownError(DiamondError):
    """A code of an unknown kind."""


_CLASSES = {1: InvalidInputError, 2: NoValueError, 3: NullPointerError, 4: PanicError}


def check(code: int, detail: Detail) -> None:
    """Raise the error class of a non-zero code."""
    if code != 0:
        raise _CLASSES.get(code & 255, UnknownError)(code, detail)
