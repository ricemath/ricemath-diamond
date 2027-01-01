# Copyright (c) 2026 Kevin J. Rice
"""Number forms of the Python package: one call per form of each function in the list."""

from __future__ import annotations

import ast
import csv
import ctypes
import re
import sys
from fractions import Fraction
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))
import pyrmathdiamond as package  # noqa: E402
from pyrmathdiamond import _forms, _forms_table  # noqa: E402
from pyrmathdiamond._native import Detail  # noqa: E402

README = (ROOT / "python/README.md").read_text(encoding="utf-8")
FORMS = _forms_table.FORMS


def _listed() -> list[dict[str, str]]:
    with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8", newline="") as handle:
        return list(csv.DictReader(handle, delimiter="\t"))


def _evaluate(text: str) -> object:
    """Evaluate a tuple of numbers and lists, with `[x] * n` for a repeated list."""
    return eval(compile(ast.parse(text, mode="eval"), "<example>", "eval"), {"__builtins__": {}})  # noqa: S307


def _example(text: str) -> list[object]:
    """Read the Rust example of the list as Python arguments."""
    text = re.sub(r"_f(32|64)\b", "", text.replace("&mut ", "").replace("&", ""))
    text = re.sub(r"\[([^;\]]+);\s*(\d+)\]", lambda m: f"[{m[1]}] * {m[2]}", text)
    return list(_evaluate(f"({text},)"))


class _F32(float):
    """A float that says it is a numpy.float32 (the dispatch reads the type name only)."""


_F32.__name__ = "float32"
_F32.__module__ = "numpy"


def _wrap_f32(value: object) -> object:
    return [_F32(v) for v in value] if isinstance(value, list) else _F32(value)  # type: ignore[attr-defined]


def _kinds(name: str) -> list[str]:
    return [item.split(":")[1] for item in FORMS[name][0].split()]


def _map(name: str, args: list[object], convert: object) -> list[object]:
    """Apply `convert` to each real argument of the example."""
    out = []
    for kind, value in zip(_kinds(name), args, strict=True):
        if kind == "real":
            out.append(convert(value))  # type: ignore[operator]
        elif kind == "in_real":
            out.append([convert(v) for v in value])  # type: ignore[attr-defined, operator]
        else:
            out.append(value)
    return out


def _outcome(function: object, args: list[object]) -> object:
    try:
        return function(*args)  # type: ignore[operator]
    except package.InvalidInputError as error:
        return type(error)


ROWS = [r for r in _listed() if r["function"] in FORMS]


def test_every_form_of_the_list_is_here_or_on_the_page() -> None:
    """Given a form in the list, when the coverage runs, then the package has it or the page says."""
    assert ROWS
    section = README.split("## Number types", 1)[1].split("\n## ", 1)[0]
    for row in _listed():
        name = row["function"]
        wants_ratio = row["ratio"] != "-" and row["integer"] != "-"
        if name in FORMS:
            assert ("ratio" in FORMS[name][1]) == wants_ratio or "ratio" not in FORMS[name][1]
            continue
        if wants_ratio or row["f32"] != "-":
            assert f"`{name}`" in section, f"{name}: no form here and no reason on the page"


@pytest.mark.parametrize("row", ROWS, ids=lambda r: r["function"])
def test_each_form_matches_the_plain_function(row: dict[str, str]) -> None:
    """Given the example of the list, when each form runs, then it matches the plain function."""
    name = row["function"]
    args = _example(row["example"])
    plain = package.FUNCTIONS[name]
    expected = _outcome(plain, args)
    assert _outcome(getattr(package, name), args) == expected  # the f64 form
    if "f32" in FORMS[name][1]:
        wrapped = _map(name, args, _wrap_f32)
        assert _outcome(getattr(package, name), wrapped) == _outcome(
            package.FUNCTIONS[name + "_f32"], args
        )
    if "ratio" in FORMS[name][1]:
        exact = _map(name, args, lambda v: Fraction(v))
        assert _outcome(getattr(package, name), exact) == expected  # ratio form
        whole = _map(name, args, lambda v: round(v))
        same = _outcome(plain, _map(name, whole, float))
        assert _outcome(getattr(package, name), whole) == same  # integer form


def test_plain_names_are_unchanged() -> None:
    """Given the plain call, then the public name gives the bits of the backend function."""
    assert package.depolarizing_diamond(2, 0.25, 0.5) == package.FUNCTIONS["depolarizing_diamond"](
        2, 0.25, 0.5
    )
    assert not any(n.endswith(("_ratio", "_i64")) for n in package.__all__)


def test_integer_above_2_pow_53_is_an_error() -> None:
    """Given 2^53 + 1, when a function with a ratio form gets it, then the result is an error."""
    big = 2**53 + 1
    with pytest.raises(package.InvalidInputError):
        package.depolarizing_diamond(2, big, 0)
    with pytest.raises(package.InvalidInputError):
        package.depolarizing_diamond(2, Fraction(big), 0)
    with pytest.raises(ValueError, match="not exactly representable"):
        package.depolarizing_diamond(2, big, 0.5)
    assert package.depolarizing_diamond(2, 2**53, 0) == package.depolarizing_diamond(2, 2.0**53, 0.0)


def test_denominator_zero_is_an_error() -> None:
    """Given a denominator of 0, when the ratio function runs, then the result is an error."""
    with pytest.raises(ZeroDivisionError):
        Fraction(1, 0)
    lib = _forms._library()
    function = lib.rm_diamond_depolarizing_diamond_ratio
    out, detail = ctypes.c_double(), Detail()
    status = function(
        ctypes.c_size_t(2),
        _forms._Ratio(1, 0),
        _forms._Ratio(1, 2),
        ctypes.byref(out),
        ctypes.byref(detail),
    )
    assert status & 255 == 1


def test_value_above_the_range_of_f32_is_an_error() -> None:
    """Given a value above the range of f32, when the f32 form runs, then the result is an error."""
    with pytest.raises(package.DiamondError):
        package.depolarizing_diamond(2, _F32(1e39), _F32(0.5))


def test_bool_is_refused() -> None:
    """Given a bool, when a function with forms gets it, then it raises TypeError."""
    with pytest.raises(TypeError):
        package.depolarizing_diamond(2, True, 0.5)
    with pytest.raises(TypeError):
        package.unitary_diamond_from_phases([0.0, False])


def test_big_numerator_does_not_fit() -> None:
    """Given a ratio beyond int64, then the call raises OverflowError."""
    with pytest.raises(OverflowError):
        package.depolarizing_diamond(2, Fraction(1 << 70, 3), 0)
