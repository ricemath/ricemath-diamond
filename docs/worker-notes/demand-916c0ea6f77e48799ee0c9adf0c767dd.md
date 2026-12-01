# CHOI-MATRICES

Implement `choi_from_kraus`, `choi_of_unitary` and `choi_output_trace` in `src/choi.rs` exactly as the module doc (input checks in argument order, index formula, sum from 0 in ascending index). Prove them with `tests/choi.rs` (fixture replay plus route P) and set `spec/choi.yaml` to `implemented`. No other file of the row changes.

- Read the stub, spec, error helpers and `tests/unitary.rs`. Fixture error names match the doc (`d_in`, `d_out`, `kraus`, `d`, `u`, `j`).
- Next: write `tests/choi.rs` and the three functions, then `cargo test --offline --test choi`.
- Wrote the three functions (checks in argument order, sum from 0) and `tests/choi.rs`. Running fmt and `cargo test --offline --test choi`.
