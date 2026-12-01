Implement the root exports and deterministic fixture validation report within the release row.
Read the plan, existing replay helpers, and module tests to preserve their validation routes.
Prove the root API through a doc test, generate the report, and wire its comparison into the gate.
Check a corrupted oracle value in a scratch copy and run the project gate before finishing.
The replay helper already checks routes O/X and reports per-row failures; reuse it and catch validation panics to return exit code 1. The report needs all 23 functions, including the five seed functions.
Root exports and the report now compile; replay passes for all 23 functions in both types. Clippy names four helper lints (dead_code, panic, indexing_slicing, print_stderr); the checker counts lint names, so the single module-level expectation requires baseline count 4, rather than the packet's suggested count 1.
Scratch oracle rejection verified: changed one f64 average_gate_fidelity o value by +1; compiled the unchanged example against the scratch manifest directory. Exit 1, empty stdout, and route O row diagnostic; tracked fixtures unchanged. Initial scratch compile lookup found no rlib in the usual deps directory; locating the existing build output resolved it.
Finished: tools/gate.sh exited 0 with GATE GREEN, including report comparison after cargo test, docs, both host feature modes, and the thumbv7em-none-eabihf build. All release-row changes are complete; scratch corruption proof is recorded above for the launcher commit record.
