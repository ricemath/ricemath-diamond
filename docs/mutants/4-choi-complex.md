Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

| Location | Mutation | Why it is equal |
|---|---|---|
| `src/choi.rs:78`, `choi_entry` | `kraus.len() / block` to `kraus.len() * block` | For validated Kraus blocks, the extra iterations read beyond the slice through `matrix::get`, which returns complex positive zero, so they add zero to the same accumulated entries. |
| `src/complex.rs:83`, `Complex::zero` | Replace the body with `Default::default()` | `Float` is sealed to `f32` and `f64`, whose `ZERO` constants and defaults are positive zero, and `Complex` derives its default component by component. |

The Choi mutation increases the work but exposes no evaluation or step counter in the API;
`block = 1` leaves even the loop count unchanged.
The mutation scan reported this change as TIMEOUT at its automatic 20-second test limit;
the extra iterations can multiply the loop count by 256 without changing the matrix entries.
The accumulator starts at positive zero, so signed-zero products and exact cancellation do not
leave a negative-zero result that the extra additions could change.

`tests/mutants_4_choi_complex.rs` checks both zero components by bits for both float types,
and exact Choi matrices for block sizes 1, 2 and 16 with an untouched output tail.
An opposite-phase Kraus pair checks the bits after exact cancellation with signed-zero inputs.
These tests support the equivalence facts; they do not claim to kill equivalent mutants.

Validation with cargo-mutants 27.1.0 completed all 142 mutations: 133 caught, one MISSED
(`Complex::zero`), one TIMEOUT (`choi_entry`), and seven unviable.
The run used the requested two-file command with `TMPDIR` under `target/` because the
initial run exhausted the system temporary filesystem and left 138 mutations unviable.
Neither scan reported any other MISSED or TIMEOUT mutation.

The focused tests pass in 0.01 seconds together, and `tools/gate.sh` exits zero with
`GATE GREEN` when temporary and cache directories are set under `target/` via `TMPDIR`
and `XDG_CACHE_HOME`; no production source or repository configuration changed.
