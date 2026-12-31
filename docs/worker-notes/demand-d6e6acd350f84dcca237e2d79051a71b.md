Review the existing lint script and retained gate findings.
Restore required Excel gate wiring without weakening lint checks.
Run focused regression tests; full gate is reserved for merge tests.
Excel ESLint gate line is restored already; prerequisite regression expects stale skip list. Add precise expectation and Unix test guard, then rerun focused tests.
