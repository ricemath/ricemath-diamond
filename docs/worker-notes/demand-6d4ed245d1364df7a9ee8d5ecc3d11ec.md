This attempt addresses the Python binding post-check findings in _functions.py.
I will preserve the existing binding behavior and narrow the ctypes result types.
I will run Python lint, typing, binding tests, and tools/gate.sh.
Reproduced Pyright result-union and optional-key errors, plus Refurb FURB123; narrowed result handling, typed conversion input, and copied bound arguments directly.
Focused checks pass: Pyright has zero errors, Refurb is clean, Ruff lint/format pass, and all 84 Python tests pass in 0.37 seconds. The full project gate is running.
Package-wide Pyright has zero errors (one pre-existing __all__ warning). The full gate fails in wasm::tests::the_names_match_the_c_export_lines: C exports total 37, but the WASM test expects 28. The WASM path is explicitly forbidden for this row; no WASM edit was made.
Stopped after fixing all reported Python findings. NEEDS_OWNER.json requests a narrow authorization for the stale WASM export-count assertion; the protected file remains unchanged. Full gate is blocked by that assertion.
