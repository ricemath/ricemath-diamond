I will inspect the declared gate and its called scripts, then add fail-fast checks for required tools.
I will preserve checks for absent repository content and the standalone crate test behavior.
I will add focused missing-tool regression tests and run them without invoking the whole gate.
The merge checks must validate the complete gate because this session forbids running it.
Inspected gate prerequisites and called language scripts; found several silent skips and an incomplete early tool list. Next: add regression cases before implementation.
Added the early aggregate prerequisite function, mandatory target/module checks, and explicit missing-tool errors in called scripts. Regression cases now assert the new diagnostic and multiple missing tools.
Focused tests exposed a test-harness shell-context issue and quoting error; corrected the preflight isolation and expanded the mocks to include all real prerequisites. ARM64 regression cases already pass.
The expanded preflight cases pass; remaining failures are old XLL regression tests that explicitly expected skipped checks to end green. Updating those to require failure, then checking shell parsing and scoped-gate parsing.
Updated obsolete XLL skip expectations to assert exit 1, documented mandatory prerequisites, and added the task changelog part. Running Node regression cases and existing lint/scope Rust tests through mw-test.
Node regression suite passed 147 cases in 9 seconds. The mw-test Rust adapter rejected its own injected pytest options, so I added direct shell-parse and scoped-step parser checks to the Node suite; no new Rust tests were added.
All 153 focused Node cases passed, including real standalone missing-tool exits. Final checks cover shell syntax and scoped gate parsing; the whole gate remains reserved for merge checks.
Finished implementation and regression coverage, including the lint helper diagnostic. Final focused Node run and diff whitespace check are the handoff evidence; the merge system must run the complete gate.
