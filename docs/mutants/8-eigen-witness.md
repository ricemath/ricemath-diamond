Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| src/eigen.rs line 331 (`rotate`), col 19 | `\|\|` to `&&` | The skip `r == p \|\| r == q` only avoids writes to entries of the 2x2 block (p,q); with `&&` those writes happen, but the four block entries are all overwritten by the `set` calls after the loop, and no other row reads them inside the loop. |
| src/witness.rs line 127 (`diamond_lower_at`), col 23 | `+` to `-` | The mutation negates `root`, which is used exactly twice as a factor (`root * J * root`) in the following loops, and negation is exact in floating point, so the two sign changes cancel bit for bit. |
