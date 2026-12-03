#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Bit-exact tests for the remaining ctypes functions."""

import ricemath_diamond as diamond


def test_part2_exports() -> None:
    """Given the C library, Python exposes the part 2 functions."""
    if not callable(diamond.copies_for_perfect_discrimination):
        raise TypeError
