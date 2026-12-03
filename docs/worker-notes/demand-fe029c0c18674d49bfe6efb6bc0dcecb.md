I will fix the two reported replay-test lint findings without changing test behavior.
I will inspect repository rules and the replay helper types, then make the smallest test-only edits.
I will run focused Python checks and the project gate, recording outcomes and replay timing.
Fixed FURB140 with itertools.starmap and selected the callable after tuple unpacking; ruff, pyright and refurb pass.
Initial replay used a stale transcript (50 status mismatches); regenerated it from the current Rust core and reran Python tests.
The regenerated 1,092-row transcript still has 50 C-versus-native status mismatches; gate reaches Python replay and fails there. Both requested lint fixes pass. Missing-variable checks fail with the required variable name.
Final: both reported lint findings are fixed; ruff check/format, pyright and refurb pass. Python: 85 passed, 1 failed in 1.09 s across 1,092 replay rows; gate fails at the same 50 status mismatches. C counts pointer-length parameters, while the native replay uses core argument positions; those protected APIs and transcript generator were not changed.
