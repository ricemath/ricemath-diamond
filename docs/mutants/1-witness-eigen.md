Mutants not caught before this row: 33; killed by this row: 19 (by `tests/mutants_1_witness_eigen.rs`); listed as equivalent: 14 (13 equal by code, 1 endless loop that no test can show; cargo-mutants was not run here; the counts come from reading the code, and a few kills were checked by hand).

## Equivalent mutants

| Location | Mutation | Why it is equal |
|---|---|---|
| `src/choi.rs` `choi_entry` (`kraus.len() / block`) | `/` to `*` | The extra loop indices read past the end of `kraus`; `get` returns 0 there, so each extra term adds zero. |
| `src/complex.rs` `Complex::zero` | `Default::default()` | `Complex` derives `Default`, and the default of a float is 0, the same as `ZERO`. |
| `src/eigen.rs` `iterate` (`sweep += 1`) | `+=` to `*=` | For every input that converges the counter is never read after the loop; see the loop note below. |
| `src/eigen.rs` `rotate` (`r == p \|\| r == q`) | `\|\|` to `&&` | The rows `p` and `q` then write only entries `(p,p)`, `(p,q)`, `(q,p)`, `(q,q)`, and these four are set again after the loop; no other row reads them. |
| `src/unitary.rs` `half_arc_sine` (`r < T::ZERO` in the reset test) | `<` to `<=` | A remainder of exactly 0 is reset to 0, the same value. |
| `src/unitary.rs` `half_arc_sine` (`get_real(&x, j - 1) > r`) | `>` to `>=` | It only moves a value past an equal value; equal floats are the same bits here. |
| `src/unitary.rs` `half_arc_sine` (`for k in 0..n - 1`) | `-` to `+`, `-` to `/` | The extra gaps read `x[n]` and later, which are 0 (`get_real` returns 0 past the end); such a gap is never larger than the wrap gap. |
| `src/unitary.rs` `half_arc_sine` (`g > best`) | `>` to `>=` | A tie of the largest gap has size at most `pi`, so the arc is at least `pi` and the result is 1 for both choices. |
| `src/witness.rs` lines `s = s + z.scale(..)` (root), `s = s + get(root) * herm_at(..)` (temp), `s + (get(ket, i) * ..)` (product) | `+` to `-` | The sum starts at 0, so the mutant gives the negated sum; the sign cancels in `root J root` (the same `root` twice), and the trace norm ignores an overall sign. |

(The last row counts 4 mutants: `diamond_lower_at` root, temp and final sum, and `diamond_lower_product`.)

## Loop notes (TIMEOUT)

`src/unitary.rs` `half_arc_sine`, `j -= 1` to `j /= 1`: the loop `while j > 0 && x[j-1] > r` has no iteration limit. With the change `j` never falls and the test never changes, so an input with phases that are not in ascending order runs without end. The real code ends because `j` falls by one each time. No test can fail on it without hanging, so this row does not test it; the location is reported in the answer.

`src/eigen.rs` `iterate`, `sweep += 1` to `*= 1`: the check `sweep == MAX_SWEEPS` then never fires, so an input that does not converge would loop for ever. No finite input reaches `MAX_SWEEPS` in the tests.
