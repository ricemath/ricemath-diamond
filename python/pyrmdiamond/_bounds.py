# Copyright (c) 2026 Kevin J. Rice
"""The result class of the bounds functions; the pyo3 module runs this source as well."""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class DiamondBounds:
    """Lower and upper bound of a diamond norm or distance."""

    lower: float
    upper: float
