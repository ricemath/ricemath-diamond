# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as `before after`.

Run it in a fresh process: python3 -I gil_probe.py FOLDER, where FOLDER holds the package.
"""

from __future__ import annotations

import importlib
import sys


def compare(*, before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the import left the GIL as it was; a free-threaded Python has none."""
    if free_threaded:
        return not before and not after
    return before == after


def state() -> bool:
    """Return True when the GIL is on (a Python without the function always has it)."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def main() -> None:
    """Read the state, import the package, read the state again."""
    sys.path.insert(0, sys.argv[1])
    before = state()
    importlib.import_module("pyrmathdiamond")

    print(before, state())


if __name__ == "__main__":
    main()
