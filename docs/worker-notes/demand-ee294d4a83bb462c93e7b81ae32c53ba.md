DIAMOND-REFACTORY-10-FLOAT: the owner keeps both f64 to f32 cast expects, so no change to src/float.rs or the baseline.
The casts are in `from_f64` and the test `check_rounding` (the packet says `to_f64`, which has no cast).
Plan: add tests/float_lint_expect.rs for the two lint criteria, then run clippy, check_lints and the gate.
