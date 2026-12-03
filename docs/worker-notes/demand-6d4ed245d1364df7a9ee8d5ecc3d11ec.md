Implement Python part 2 through the existing ctypes factory and C ABI.
Check required exports and add missing C bindings only within the owner extension.
Add bit-exact and error tests, run focused checks, then the project gate.
Initial test cannot collect until the C library is built; baseline release build started.
Confirmed missing export test fails against baseline. Added Python APIs, missing C exports, generated header, C smoke checks and Python gate steps.
Added table-driven input cases; direct Rust bit capture needs the shared target rlib path. Strict lint requires executable test module, avoiding a new package file.
Captured Rust core f64/f32 outputs and added 68 bit comparisons plus 12 error cases. Running focused pytest and strict Ruff checks.
Focused suite passes 80 tests in 0.22 seconds; finishing strict lint cleanup before full gate.
Fixed a test-only struct format typo introduced during lint cleanup. Strict Ruff and focused tests rerun; full gate is running.
Fixed generator line length and added u32 overflow rejection with four edge tests. Focused suite now has 84 cases.
Gate reached C lint; split added smoke checks into separate functions to meet existing 80-line function limit.
C lint now passes; full gate is compiling workspace tests. Python lint, format and all 84 focused cases pass.
Final: implementation and 84 Python tests pass, but gate fails wasm::tests::the_names_match_the_c_export_lines: its C-count assertion expects 28, now finds 37; WASM already lists 37 names. WASM edits are forbidden; owner scope decision is required.
