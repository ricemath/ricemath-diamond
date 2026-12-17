Review finding: tests/float_lint_expect.rs is outside the packet scope. Plan: `git rm` that one tracked file (the finding says remove it).
Why: src/float.rs already holds the 2 documented expects; prove criteria with clippy, check_lints and the gate.
- 2026-12-17T05:31:02Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/commit-msg-799aff41.txt, docs/worker-notes/demand-799aff41b0ca44aebd7396da1057af7f.md, tests/float_lint_expect.rs.
- 2026-12-17T05:32:03Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/commit-msg-799aff41.txt, docs/worker-notes/demand-799aff41b0ca44aebd7396da1057af7f.md, tests/float_lint_expect.rs.
