# Copyright (c) 2026 Kevin J. Rice
"""The import of the package leaves the GIL as it was; a free-threaded Python keeps it off."""

from __future__ import annotations

import subprocess
import sys
import sysconfig
from pathlib import Path

import gil_probe

PYTHON = Path(__file__).resolve().parents[1]
FREE = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the two values agree."""
    script = (
        "import runpy, sys; "
        f"sys.argv = ['gil_probe', {str(PYTHON)!r}]; "
        f"runpy.run_path({gil_probe.__file__!r}, run_name='__main__')"
    )
    done = subprocess.run(
        [sys.executable, "-I", "-"],
        input=script,
        capture_output=True,
        text=True,
        check=False,
        timeout=120,
    )
    assert done.returncode == 0, done.stderr
    before, after = (word == "True" for word in done.stdout.split())
    assert gil_probe.compare(before=before, after=after, free_threaded=FREE)
    if FREE:
        assert not before
        assert not after


def test_compare_finds_a_wrong_pair() -> None:
    """Given a changed or a set GIL state, when compared, then the pair is refused."""
    assert gil_probe.compare(before=True, after=True, free_threaded=False)
    assert not gil_probe.compare(before=True, after=False, free_threaded=False)
    assert not gil_probe.compare(before=False, after=True, free_threaded=False)
    assert gil_probe.compare(before=False, after=False, free_threaded=True)
    assert not gil_probe.compare(before=True, after=True, free_threaded=True)
    assert not gil_probe.compare(before=False, after=True, free_threaded=True)
