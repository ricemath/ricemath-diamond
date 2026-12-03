# Copyright (c) 2026 Kevin J. Rice
"""Concurrent public calls must preserve the serial result bits and errors."""

import struct
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_diamond as diamond
from test_replay import FUNCTIONS, Row, call_arguments, flatten, read_rows


def outcome(row: Row) -> tuple[object, ...]:
    """Capture result bits or the complete public error independently for each call."""
    function_f64, function_f32, _, _ = FUNCTIONS[row.name]
    function = function_f32 if row.precision == "f32" else function_f64
    try:
        result = function(*call_arguments(row))
    except diamond.DiamondError as error:
        return (type(error), vars(error))
    return tuple(struct.pack(">d", value).hex() for value in flatten(result))


def test_threads_equal_serial_bits_and_errors() -> None:
    """Given eight threads, four replays equal serial bits and errors within 20 seconds."""
    start = monotonic()
    rows, end = read_rows()
    assert len(rows) == end
    for precision in ("f64", "f32"):
        assert {row.name for row in rows if row.precision == precision} == set(FUNCTIONS)
    serial = [outcome(row) for row in rows]
    assert any(row.status for row in rows), "include errors as well as successful results"
    assert any(not row.status for row in rows), "include successful results"
    # The C library has no state; each call makes its own detail struct and buffers.
    # ctypes.CDLL releases the GIL during each C call, so native calls can overlap.
    with ThreadPoolExecutor(max_workers=8) as executor:
        concurrent = list(executor.map(outcome, rows * 4))
    assert concurrent == serial * 4
    assert monotonic() - start < 20, "thread replay must finish within 20 seconds"
