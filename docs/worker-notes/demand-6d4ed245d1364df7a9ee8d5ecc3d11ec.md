This attempt addresses the Python binding post-check findings in _functions.py.
I will preserve the existing binding behavior and narrow the ctypes result types.
I will run Python lint, typing, binding tests, and tools/gate.sh.
Reproduced Pyright result-union and optional-key errors, plus Refurb FURB123; narrowed result handling, typed conversion input, and copied bound arguments directly.
Focused checks pass: Pyright has zero errors, Refurb is clean, Ruff lint/format pass, and all 84 Python tests pass in 0.37 seconds. The full project gate is running.
