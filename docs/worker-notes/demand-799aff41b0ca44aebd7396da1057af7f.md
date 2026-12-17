Review finding: tests/float_lint_expect.rs is outside the packet scope. Plan: `git rm` that one tracked file (the finding says remove it).
Why: src/float.rs already holds the 2 documented expects; prove criteria with clippy, check_lints and the gate.
