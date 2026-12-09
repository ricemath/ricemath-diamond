# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture call through the public Python package, with equal bits."""

from __future__ import annotations

import os
import re
import struct
from dataclasses import dataclass
from functools import cache
from itertools import starmap
from pathlib import Path
from typing import TYPE_CHECKING
from unittest.mock import patch

import pyrmathdiamond as diamond

if TYPE_CHECKING:
    from collections.abc import Callable

# Native function-number order. Tokens: integer, float, remaining real/complex list,
# or length-prefixed real/complex list (uppercase). Integer positions are explicit.
_LAYOUTS = (
    ("pauli_diagonal_diamond", "ir", (0,)),
    ("pauli_channel_diamond", "iRr", (0,)),
    ("qubit_ptm_diamond", "Rr", ()),
    ("depolarizing_diamond", "iff", (0,)),
    ("unitary_diamond_from_phases", "r", ()),
    ("unitary_diamond_qubit", "Cc", ()),
    ("unitary_discrimination_from_phases", "fr", ()),
    ("unitary_discrimination_qubit", "fCc", ()),
    ("hermitian_eigenvalues", "ic", (0,)),
    ("hermitian_eigen", "ic", (0,)),
    ("psd_sqrt", "ic", (0,)),
    ("trace_norm", "ic", (0,)),
    ("operator_norm", "ic", (0,)),
    ("helstrom_success", "ifCc", (0,)),
    ("choi_from_kraus", "iic", (0, 1)),
    ("choi_of_unitary", "ic", (0,)),
    ("choi_output_trace", "iic", (0, 1)),
    ("diamond_bounds", "iic", (0, 1)),
    ("diamond_distance_bounds", "iiCc", (0, 1)),
    ("diamond_lower_at", "iiCc", (0, 1)),
    ("diamond_lower_product", "iiCc", (0, 1)),
    ("pauli_twirl", "ic", (0,)),
    ("average_gate_fidelity", "ic", (0,)),
    ("schatten_norm", "ifc", (0,)),
    ("state_fidelity", "iCc", (0,)),
    ("weyl_channel_diamond", "iRr", (0,)),
    ("dephasing_diamond", "iff", (0,)),
    ("weyl_channel_choi", "ir", (0,)),
    ("pauli_transfer_matrix", "ic", (0,)),
    ("process_fidelity", "ic", (0,)),
    ("unitarity", "ic", (0,)),
    ("unitary_diamond_copies_from_phases", "ir", (0,)),
    ("unitary_discrimination_copies_from_phases", "fir", (1,)),
    ("copies_for_perfect_discrimination", "r", ()),
    ("pauli_channel_discrimination", "fiRr", (1,)),
    ("depolarizing_discrimination", "fiff", (1,)),
    ("qubit_ptm_discrimination", "fRr", ()),
)
FUNCTIONS = {
    name: (getattr(diamond, name), getattr(diamond, name + "_f32"), layout, integers)
    for name, layout, integers in _LAYOUTS
}
ENV_NAME = "RICEMATH_DIAMOND_RESULTS"
Argument = int | float | list[float] | list[complex]


@dataclass(frozen=True)
class Row:
    """One decoded transcript row; result bits remain in their original representation."""

    precision: str
    name: str
    case: str
    arguments: tuple[float, ...]
    bits: tuple[str, ...]
    status: int
    detail: str


def decode_line(line: str) -> Row:
    """Decode an R line, preserving the f64 encoding even for f32 calls."""
    marker, precision, number, case, args, results, status, detail = line.split("\t")
    assert marker == "R", f"unexpected record {marker!r}"
    assert precision in {"f64", "f32"}, f"unknown precision {precision!r}"
    index = int(number)
    assert 0 <= index < len(_LAYOUTS), f"unknown function number {index}"
    values = (
        ()
        if args == "-"
        else tuple(struct.unpack(">d", bytes.fromhex(bits))[0] for bits in args.split(","))
    )
    return Row(
        precision,
        _LAYOUTS[index][0],
        case,
        values,
        () if results == "-" else tuple(results.split(",")),
        int(status),
        detail,
    )


def read_rows() -> tuple[list[Row], int]:
    """Load the required native transcript and validate its envelope."""
    path = os.environ.get(ENV_NAME)
    assert path, f"{ENV_NAME} must name the native fixture_results.tsv"
    lines = Path(path).read_text(encoding="utf-8").splitlines()
    assert lines, "empty transcript"
    assert lines[-1].startswith("END "), "missing final END count"
    assert all(line.startswith("R\t") for line in lines[:-1]), "unexpected transcript record"
    return [decode_line(line) for line in lines[:-1]], int(lines[-1][4:])


def call_arguments(row: Row) -> list[Argument]:
    """Translate the numbered-call layout to Python arguments and fresh output buffers."""
    _, _, layout, integers = FUNCTIONS[row.name]
    args: list[Argument] = []
    offset = 0
    for position, kind in enumerate(layout):
        if kind in "if":
            value = row.arguments[offset]
            args.append(int(value) if position in integers else value)
            offset += 1
            continue
        width = 2 if kind.lower() == "c" else 1
        if kind.isupper():
            count = int(row.arguments[offset]) * width
            offset += 1
        else:
            count = len(row.arguments) - offset
        values = row.arguments[offset : offset + count]
        offset += count
        if width == 2:
            assert len(values) % 2 == 0, "odd complex list length"
            args.append(list(starmap(complex, zip(values[::2], values[1::2], strict=True))))
        else:
            args.append(list(values))
    assert offset == len(row.arguments), "unconsumed arguments"
    # These Python signatures follow the core rather than the numbered-call scalar prefix.
    if row.name in {"schatten_norm", "unitary_discrimination_copies_from_phases"}:
        args[1], args[2] = args[2], args[1]
    if row.name == "unitary_diamond_copies_from_phases":
        args.reverse()
    add_outputs(row.name, args)
    return args


def add_outputs(name: str, args: list[Argument]) -> None:
    """Allocate exactly the output lengths used by the native transcript producer."""
    dimension = min(int(args[0]), 16) if isinstance(args[0], int) else 0
    sizes = {
        "hermitian_eigenvalues": (dimension,),
        "hermitian_eigen": (dimension, dimension**2),
        "psd_sqrt": (dimension**2,),
        "choi_of_unitary": (dimension**4,),
        "choi_output_trace": (dimension**2,),
        "weyl_channel_choi": (dimension**4,),
        "pauli_twirl": (1 << (2 * min(dimension, 2)),),
        "pauli_transfer_matrix": (1 << (4 * min(dimension, 2)),),
    }
    if name == "choi_from_kraus":
        assert isinstance(args[1], int)
        args.append([0.0] * (dimension * min(args[1], 16)) ** 2)
    args.extend([0.0] * size for size in sizes.get(name, ()))


def flatten(result: object) -> list[float]:
    """Flatten scalars, complex arrays, eigen pairs and bounds in native result order."""
    if isinstance(result, diamond.DiamondBounds):
        return [result.lower, result.upper]
    if isinstance(result, (list, tuple)):
        return [value for part in result for value in flatten(part)]
    if isinstance(result, complex):
        return [result.real, result.imag]
    assert isinstance(result, (int, float)), f"unexpected result {result!r}"
    return [float(result)]


@cache
def parameter_names() -> tuple[list[list[str]], dict[str, list[str]]]:
    """Read logical positions and documented C positions independently of the binding."""
    root = Path(__file__).resolve().parents[2]
    source = (root / "wasm" / "src" / "lib.rs").read_text(encoding="utf-8")
    table = source.split("const PARAMS", 1)[1].split("= [", 1)[1].split("];", 1)[0]
    logical = [names.split() for names in re.findall(r'"([^"]+)"', table)]
    header = (root / "capi" / "include" / "ricemath_diamond.h").read_text(encoding="utf-8")
    prototypes = re.findall(r"int32_t rm_diamond_(\w+)\(([^)]+)\);", header)
    c_names = {
        name: [argument.split()[-1].lstrip("*") for argument in args.split(",")]
        for name, args in prototypes
    }
    assert len(logical) == len(FUNCTIONS), "logical parameter table has changed"
    return logical, c_names


def c_status(row: Row) -> int:
    """Translate a logical error position to the header's C parameter position."""
    kind = row.status & 255
    if row.status < 256:
        return kind
    logical, c_names = parameter_names()
    number = tuple(FUNCTIONS).index(row.name)
    field = logical[number][(row.status >> 8) - 1]
    assert field == row.detail, f"native position and detail disagree: {row!r}"
    suffix = "_f32" if row.precision == "f32" else ""
    names = c_names[row.name + suffix]
    return kind + 256 * (names.index(field) + 1) if field in names else kind


def compare_call(row: Row) -> list[str]:
    """Call one public function and return differences; safe to reuse from thread tests."""
    function_f64, function_f32, _, _ = FUNCTIONS[row.name]
    function: Callable[..., object] = function_f32 if row.precision == "f32" else function_f64
    status, detail, bits = 0, "-", ()
    try:
        result = function(*call_arguments(row))
        bits = tuple(struct.pack(">d", value).hex() for value in flatten(result))
    except diamond.DiamondError as error:
        status, detail = error.status, error.name or "-"
    actual = (status, detail, bits)
    expected = (c_status(row), row.detail, row.bits)
    return (
        []
        if actual == expected
        else [f"{row.precision} {row.name} {row.case}: got {actual!r}, expected {expected!r}"]
    )


def test_fixture_rows_replay() -> None:
    """Given native rows, Python calls preserve every status, detail field and result bit."""
    rows, _ = read_rows()
    differences = [difference for row in rows for difference in compare_call(row)]
    assert not differences, f"{len(differences)} differences:\n" + "\n".join(differences[:10])


def test_missing_results_environment() -> None:
    """Given no transcript variable, loading fails with its required name."""
    with patch.dict(os.environ):
        os.environ.pop(ENV_NAME, None)
        message = ""
        try:
            read_rows()
        except AssertionError as error:
            message = str(error)
        assert ENV_NAME in message, f"expected failure naming {ENV_NAME}, got {message!r}"


def test_every_function_covered() -> None:
    """Given the transcript, all native functions have table entries in both precisions."""
    rows, end = read_rows()
    assert len(rows) == end, f"replayed {len(rows)} R rows, END says {end}"
    source = Path(__file__).resolve().parents[2] / "wasm" / "src" / "lib.rs"
    names = source.read_text(encoding="utf-8").split("pub const FUNCTION_NAMES", 1)[1]
    native = re.findall(r"c\"([^\"]+)\"", names.split("];", 1)[0])
    assert native == list(FUNCTIONS), "function table differs from the native function numbers"
    for precision in ("f64", "f32"):
        seen = {row.name for row in rows if row.precision == precision}
        assert seen == set(FUNCTIONS), f"{precision} coverage differs: {seen ^ set(FUNCTIONS)}"


def test_declared_functions_have_successful_replay() -> None:
    """Given public exports, when replaying both precisions, then each has core bits."""
    declared = {
        name
        for name in diamond.__all__  # pyright: ignore[reportAttributeAccessIssue]
        if name not in {"check", "__version__"} and name[0].islower()
    }
    expected = set(FUNCTIONS) | {name + "_f32" for name in FUNCTIONS}
    assert declared == expected, f"public functions without replay: {declared ^ expected}"
    rows, _ = read_rows()
    for precision in ("f64", "f32"):
        successful = {row.name for row in rows if row.precision == precision and row.status == 0}
        assert successful == set(FUNCTIONS), f"{precision} missing core result bits"
