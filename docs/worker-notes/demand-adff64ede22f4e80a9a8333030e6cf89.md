Implement the scoped stateless C ABI crate and paired f64/f32 tests.
Read the repository plan, provenance, and lint rules before implementation.
Verify failure behavior first, then focused tests and the full project gate.
- 2026-12-02T07:06:17Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-adff64ede22f4e80a9a8333030e6cf89.md.
Tests written first; base failed with missing crate. Initial build found macro shadowing and const-slice limitations; correcting these before lint checks.
All seven focused tests pass for f64/f32. Lint review found const MSRV and formatting issues; tightening test macros and fixing them without lint exceptions.
Focused tests and strict host clippy pass without exceptions; full gate and thumb no_std clippy are running. Reduced duplication to meet the row line budget.
Thumb no_std clippy passed (target reports its expected unsupported cdylib warning). The first gate passed earlier checks; final verification follows the pointer-style cleanup.
Full gate ended GATE GREEN; final cleanup keeps the implementation within 400 added lines, including the required notes. No named core signatures or results changed.
Completed all eight paired exports and tests; full gate and thumb no_std clippy pass. Final verification reruns after the line-budget cleanup; no core, fixture, gate, or lint-baseline edits.
- 2026-12-02T07:11:23Z launcher: no commit for 60 s; 457 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/src/lib.rs, docs/worker-notes/demand-adff64ede22f4e80a9a8333030e6cf89.md.
