Review finding: tests/float_lint_expect.rs is outside the packet scope. Plan: `git rm` that one tracked file (the finding says remove it).
Why: src/float.rs already holds the 2 documented expects; prove criteria with clippy, check_lints and the gate.
Done: file removed. clippy -D warnings clean, check_lints ok, cargo test 438 passed, 1 ignored. tools/gate.sh needs approval, not run.
Last: expects are in from_f64 and the test check_rounding, not in to_f64 as the packet says. Removing the commit message file.
