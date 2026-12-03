This attempt addresses the Python binding post-check findings in _functions.py.
I will preserve the existing binding behavior and narrow the ctypes result types.
I will run Python lint, typing, binding tests, and tools/gate.sh.
Reproduced Pyright result-union and optional-key errors, plus Refurb FURB123; narrowed result handling, typed conversion input, and copied bound arguments directly.
