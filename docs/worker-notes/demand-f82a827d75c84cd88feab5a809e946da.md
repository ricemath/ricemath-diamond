Implement the Go float helpers, Complex, and DiamondBounds using the Rust definitions.
Write fixture replays and Rust unit-test ports first, and confirm they fail without implementation.
Keep the implementation within the five assigned Go files and standard-library dependencies.
Run focused race tests and the project gate; leave commits to the launcher.
Read the Rust definitions and Go gate; complex/types have no dedicated fixtures, so replays check fixture input representation/modulus and oracle bound storage. Tests are written first and the focused race build is running.
Confirmed the tests fail with missing Complex APIs before implementation. Added all five files (350 Go lines); corrected an untyped integer in a helper test and am rerunning the focused race tests.
Focused race tests pass, including product-rounding and both-precision validation boundaries. Formatting tools are applied; the full gate and strict Go lint are running. Kept additions within the row line budget.
Strict lint found the required DiamondBounds name stutters with package diamond; added the permitted documented Go exception. Linter cache is read-only by default, so subsequent runs use a temporary writable cache.
Strict Go lint now reports zero issues; the standard Rust/C tests and validation-report check passed. The gate is checking no_std next; only the five Go files and this required worker note differ from the dependency head.
The no_std tests, warning-free Rust docs, and microcontroller build passed; the gate is checking the C library before its Go steps. No fixture, dependency, plan, or gate configuration changed.
The first full gate stopped at staticcheck because its default cache is read-only. Rerunning the unchanged gate with writable temporary cache environment variables; strict golangci-lint already passed.
Stopped for owner resolution: required DiamondBounds triggers revive; its permitted Go exception passes strict Go lint but the repository checker rejects the zero-baseline increase. NEEDS_OWNER.json records two prerequisite options. Focused race tests pass; the full gate is blocked by this policy conflict.
