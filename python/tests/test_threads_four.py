# Copyright (c) 2026 Kevin J. Rice
"""Four threads give the serial result bits; the module keeps the GIL state it found."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import read_rows
from test_threads import outcome


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, each result has the serial bits."""
    rows, _ = read_rows()
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as executor:
        parts = list(executor.map(lambda _: [outcome(row) for row in rows], range(4)))
    assert all(part == serial for part in parts)


def test_import_keeps_the_gil_state() -> None:
    """Given the GIL is off before the import, when the package loads, it is still off."""
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = check() if check else None\n"
        "import pyrmathdiamond\n"
        "assert before is not False or not check(), 'the import turned the GIL on'\n"
    )
    result = subprocess.run(  # noqa: S603 - fixed arguments, no outside input
        [sys.executable, "-c", code], check=False, capture_output=True, text=True
    )
    assert result.returncode == 0, result.stderr
