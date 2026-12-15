17 mutants not caught before this row, 0 killed by this row, 17 listed as equivalent.

Each mutant below gives the same observable result as the real code. Lines are found by function and operator.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/choi.rs `choi_entry` (`count`) | `/` to `*` | `get` returns zero for an index past the slice, so each extra Kraus term adds exactly zero; only the loop count changes. |
| src/complex.rs `Complex::zero` | body to `Default::default()` | `Complex` derives `Default` and `T::default()` is positive zero, the same bits as `Self::real(T::ZERO)`. |
| src/discrim.rs `copies_arc` (`r < T::ZERO`) | `<` to `<=` | The branch sets `r` to zero, and `r == 0` already is zero; `r` cannot be negative zero, because `x - x` is positive zero. |
| src/discrim.rs `copies_arc` (insertion sort test) | `>` to `>=` | It only moves equal values past each other; the sorted array holds the same bits. |
| src/discrim.rs `copies_arc` (`for k in 0..n - 1`) | `-` to `+`; `-` to `/` | The extra steps read index `n-1` and `n`: index `n` holds zero (or is past the array and reads zero), so the gap is `-last` or 0, which is never above `best` (`best` is above 0 because `last < tau`); the result is the same. |
| src/discrim.rs `copies_arc` (`gap > best`) | `>` to `>=` | A tie of an inner gap with the wrap gap means that gap is at least half of `tau`, so the arc is at least pi and the caller clamps to 1 in both branches (`tied_largest_gaps_give_the_clamped_distance`). |
| src/norms.rs `state_fidelity` (build of `S`) | `+` to `-` | `S` becomes `-S`; the result uses `S sigma S`, in which the two signs cancel exactly (a negation is exact in floats). |
| src/norms.rs `state_fidelity` (`sum`) | `+` to `-` | `sum` becomes `-sum` and the code returns `sum * sum`; a negation is exact, so the square is the same. |
| src/pauli.rs `weyl_channel_choi` (`row % d`) | `%` to `+` | `a` is used only in `(a + d - i) % d`; `row + d` and `row % d` are equal modulo `d`, so `x` is the same. |
| src/pauli.rs `weyl_channel_choi` (`col % d`) | `%` to `+` | Same reason: `b` is used only in `(b + d - j) % d`. |
| src/pauli.rs `weyl_channel_choi` (`z == 0 \|\| i == j`) | `\|\|` to `&&` | When exactly one of the two is true, the angle is a signed zero, so `cos` is 1 and `sin` is a zero that the sum with the positive-zero start turns into positive zero: the phase is `1 + 0i` as before. |
| src/unitary.rs `half_arc_sine` (`r < T::ZERO`) | `<` to `<=` | Same as `copies_arc`. |
| src/unitary.rs `half_arc_sine` (sort test) | `>` to `>=` | Same as `copies_arc`. |
| src/unitary.rs `half_arc_sine` (`for k in 0..n - 1`) | `-` to `+`; `-` to `/` | The extra steps read index `n-1` and `n`: index `n` holds zero (or is past the array and reads zero), so the gap is `-last` or 0, which is never above `best` (`best` is above 0 because `last < tau`); the result is the same. |
| src/unitary.rs `half_arc_sine` (`g > best`) | `>` to `>=` | Same as `copies_arc`. |


## Mutants with a test run over 120 seconds

| Location | Mutation | Iteration limit in the real code | Can the mutant run with no limit |
|---|---|---|---|
| src/discrim.rs `copies_for_perfect_discrimination` (`while lo < hi`) | `<` to `<=` | The interval `[lo, hi]` halves, so at most 32 steps. | Yes: at `lo == hi` with `hi = mid`, nothing changes and the loop never ends. |
| same function (`mid`) | `-` to `/`; `/` to `%` | Same. | Yes: `mid` can equal `lo` or `hi`, and the interval stops to shrink. |
| same function (`lo = mid + 1`) | `+` to `*`; `+` to `-` | Same. | Yes: `lo` stays at `mid` or moves back. |
| src/discrim.rs `copies_arc` (`j -= 1`) | `-=` to `/=` | `j` falls by 1 each step, so at most `n` steps. | Yes: `j / 1` keeps `j`, and the shift test stays true. |
| src/unitary.rs `half_arc_sine` (`j -= 1`) | `-=` to `/=` | Same. | Yes. |

These locations are reported to the owner; the code is not changed in this row.

The mutation tool was not run in this row (it needs approval in this environment); the list of the row text was used, and the reasons were checked against the code by reading it.
