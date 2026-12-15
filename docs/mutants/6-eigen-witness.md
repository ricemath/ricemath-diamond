Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2 (cargo-mutants and cargo were not available on this machine, so the analysis is by reading the code and the mutants were not re-run).

## Equivalent mutants

| Location | Mutation | Why it is equal |
|---|---|---|
| src/eigen.rs line 325 (`rotate`), col 19 | `r == p \|\| r == q` to `r == p && r == q` | The test `r == p && r == q` is never true, so the loop also runs for `r == p` and `r == q`, but those passes only write the entries `(p,p)`, `(p,q)`, `(q,p)` and `(q,q)`, which the four `set` calls after the loop overwrite, and no later pass reads them (`app`, `aqq` are copied before the loop). |
| src/witness.rs line 127 (`diamond_lower_at`), col 23 | `s + z.scale(..)` to `s - z.scale(..)` | `s` starts at zero, so every entry of `root` changes sign; `root` enters `vectors` exactly twice (`root * J * root`), the two signs cancel, and `trace_norm` gets the same matrix. |
