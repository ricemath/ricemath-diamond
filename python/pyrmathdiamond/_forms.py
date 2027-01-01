# Copyright (c) 2026 Kevin J. Rice
"""One public name for the f64, f32, integer and ratio forms of a function.

The name looks at the types of its real arguments. The table in `_forms_table.py` is generated
from `docs/number-forms.tsv`; this module holds the only code of the dispatch.
"""

from __future__ import annotations

import ctypes
import functools
import inspect
import math
from fractions import Fraction
from typing import TYPE_CHECKING, Any

from ._forms_table import FORMS
from ._native import Detail, load

if TYPE_CHECKING:
    from collections.abc import Callable

_EXACT = 1 << 53
_INT64 = 1 << 63
_UINT32 = 1 << 32


class Ratio(ctypes.Structure):
    """Mirror of `rm_ratio`."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


@functools.cache
def library() -> ctypes.CDLL:
    """Open the C library on the first integer or ratio call."""
    return load()


def _is_f32(value: object) -> bool:
    """Tell a numpy.float32 without an import of numpy."""
    kind = type(value)
    return kind.__name__ == "float32" and kind.__module__ == "numpy"


def _int_to_float(value: int, name: str) -> float:
    """Return the float of an int that a float holds; else raise `ValueError`."""
    try:
        result = float(value)
    except OverflowError:
        result = math.inf
    if not math.isfinite(result) or int(result) != value:
        message = f"{name}: the integer {value} is not exactly representable in a float"
        raise ValueError(message)
    return result


def _parts(value: object) -> tuple[int, int]:
    """Return numerator and denominator of an int or a Fraction; refuse what int64 cannot hold."""
    fraction = Fraction(value)  # type: ignore[arg-type]
    if not (-_INT64 <= fraction.numerator < _INT64 and fraction.denominator < _INT64):
        message = f"{value} does not fit in a signed 64 bit numerator and denominator"
        raise OverflowError(message)
    return fraction.numerator, fraction.denominator


def _one(value: object, ending: str) -> Ratio | ctypes.c_int64:
    """Make the C number of an int (`i64`) or of an int or a Fraction (`ratio`)."""
    if ending == "ratio":
        return Ratio(*_parts(value))
    numerator, denominator = _parts(value)
    if denominator != 1:
        message = f"{value} is not an integer"
        raise ValueError(message)
    return ctypes.c_int64(numerator)


def _exact_call(
    check: Callable[..., None],
    name: str,
    kinds: list[tuple[str, str]],
    values: list[Any],
    ending: str,
) -> object:
    """Call `rm_diamond_NAME_ratio` or `_i64` and return the number that it writes."""
    function = getattr(library(), f"rm_diamond_{name}_{ending}")
    number = Ratio if ending == "ratio" else ctypes.c_int64
    c_args: list[Any] = []
    for (item, kind), value in zip(kinds, values, strict=True):
        if kind in {"size", "u32"}:
            count = int(value)
            if not 0 <= count < (_UINT32 if kind == "u32" else 1 << 64):
                message = f"{item} is out of range"
                raise OverflowError(message)
            c_args.append(ctypes.c_uint32(count) if kind == "u32" else ctypes.c_size_t(count))
        elif kind == "real":
            c_args.append(_one(value, ending))
        else:
            items = [_one(v, ending) for v in value]
            c_args.append((number * max(len(items), 1))(*items))
            c_args.append(ctypes.c_size_t(len(items)))
    out = ctypes.c_uint32() if name == "copies_for_perfect_discrimination" else ctypes.c_double()
    detail = Detail()
    arguments = [*c_args, ctypes.byref(out), ctypes.byref(detail)]
    function.restype = ctypes.c_int32
    check(function(*arguments), detail)
    return out.value


def wrap(
    name: str,
    plain: Callable[..., object],
    f32: Callable[..., object],
    check: Callable[..., None],
) -> Callable[..., Any]:
    """Return the public function of `name`: it picks the form from the types of its reals."""
    spec, forms = FORMS[name]
    kinds: list[tuple[str, str]] = [
        (item.split(":")[0], item.split(":")[1]) for item in spec.split()
    ]
    signature = inspect.signature(plain)
    reals = [(i, kind) for i, (_, kind) in enumerate(kinds) if kind in {"real", "in_real"}]

    @functools.wraps(plain)
    def call(*given: object, **named: object) -> object:
        bound = signature.bind(*given, **named)
        values = [bound.arguments[item] for item, _ in kinds]
        numbers: list[object] = []
        for index, kind in reals:
            values[index] = list(values[index]) if kind == "in_real" else values[index]
            numbers += values[index] if kind == "in_real" else [values[index]]
        if any(isinstance(v, bool) for v in numbers):
            message = f"{name}: a bool is not a number here"
            raise TypeError(message)
        if not numbers or all(type(v) is float for v in numbers):
            return plain(*given, **named)
        if "f32" in forms and all(_is_f32(v) for v in numbers):
            return f32(*given, **named)
        exact = all(isinstance(v, int | Fraction) for v in numbers)
        if exact and "ratio" in forms:
            ints = all(isinstance(v, int) for v in numbers)
            return _exact_call(check, name, kinds, values, "i64" if ints else "ratio")
        for index, kind in reals:  # a float beside the others: the plain form, each int checked

            def convert(v: object, name: str = name) -> float:
                return _int_to_float(v, name) if isinstance(v, int) else float(v)  # type: ignore[arg-type]

            bound.arguments[kinds[index][0]] = (
                [convert(v) for v in values[index]] if kind == "in_real" else convert(values[index])
            )
        return plain(*bound.args, **bound.kwargs)

    call.__wrapped__ = plain  # type: ignore[attr-defined]
    return call
