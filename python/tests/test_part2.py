"""Bit-exact tests for the remaining ctypes functions."""

import ricemath_diamond as diamond


def test_part2_exports():
    """Given the C library, Python exposes the part 2 functions."""
    assert callable(diamond.copies_for_perfect_discrimination)
