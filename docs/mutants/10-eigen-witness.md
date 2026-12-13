Not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| src/eigen.rs line 331 (`rotate`), col 19 | `\|\|` to `&&` | With `&&` the loop also runs for `r == p` and `r == q`, but every entry it writes there (`(p,p)`, `(p,q)`, `(q,p)`, `(q,q)`) is overwritten by the four `set` calls after the loop, and no later iteration reads those entries. |
| src/witness.rs line 127 (`diamond_lower_at`), col 23 | `+` to `-` | The sum builds `-sqrt(sigma)` instead of `sqrt(sigma)`; this matrix is used once on each side of `J`, so the two signs cancel and the trace norm is unchanged. |
