Previously missed: 17; killed by this row: 0; equivalent: 17.

Locations identify the operators in the work packet, whose line numbers still match the source.
The integration tests are in `tests/mutants_5_discrim_unitary.rs`; no production code changes.
Equivalent mutations cannot be killed by a result assertion; the tests exercise their observable
contracts rather than requiring the implementation to use a particular expression.

| Location | Mutation | Code fact that preserves the result |
|---|---|---|
| `src/choi.rs:78:29`, `choi_entry` | `/` to `*` | The additional finite-range iterations read positive complex zero through `matrix::get` beyond the validated Kraus slice, adding zero to a sum initialized at positive zero. |
| `src/complex.rs:83:9`, `Complex::zero` | Body to `Default::default()` | The sealed Float implementations are f32 and f64, whose defaults and ZERO constants are positive zero, and Complex derives its default componentwise. |
| `src/discrim.rs:224:26`, `copies_arc` | `<` to `<=` | The extra zero case assigns positive zero to a remainder that is already positive zero after subtracting equal signed-zero operands. |
| `src/discrim.rs:228:44`, `copies_arc` | `>` to `>=` | Moving equal positive-zero or positive phase values in insertion sort leaves the sorted values unchanged. |
| `src/discrim.rs:239:19`, `copies_arc` | `-` to `+` | Changing the range end from n-1 to n+1 adds gaps ending at zero-filled suffix entries or the zero fallback, so none exceeds the nonnegative best gap. |
| `src/discrim.rs:239:19`, `copies_arc` | `-` to `/` | Changing the range end from n-1 to n/1 adds one gap ending at a zero suffix entry or fallback, which cannot exceed the nonnegative best gap. |
| `src/discrim.rs:241:16`, `copies_arc` | `>` to `>=` | Tied largest gaps give the same two-point arc or arcs at least pi, which saturate for every positive copy count. |
| `src/norms.rs:277:23`, `state_fidelity` | `+` to `-` | Negating every term in the reconstructed root negates S, whose two appearances in S sigma S cancel the sign. |
| `src/norms.rs:309:19`, `state_fidelity` | `+` to `-` | The accumulated nonnegative roots change overall sign before the final square removes it. |
| `src/pauli.rs:295:36`, `weyl_channel_choi` | `%` to `+` | Replacing row%d by row+d changes a by a multiple of d, removed by the subsequent modulo in x. |
| `src/pauli.rs:298:40`, `weyl_channel_choi` | `%` to `+` | Replacing col%d by col+d changes b by a multiple of d, removed by the subsequent modulo in the equality check. |
| `src/pauli.rs:304:43`, `weyl_channel_choi` | `||` to `&&` | Either z=0 or i=j gives zero angle, whose computed cosine and sine contribute the same phase as Complex::one after accumulation from positive zero. |
| `src/unitary.rs:137:26`, `half_arc_sine` | `<` to `<=` | The extra zero case assigns positive zero to an already positive-zero remainder. |
| `src/unitary.rs:142:44`, `half_arc_sine` | `>` to `>=` | Moving equal reduced phases in insertion sort preserves the sorted values. |
| `src/unitary.rs:153:19`, `half_arc_sine` | `-` to `+` | The two additional range iterations end at zero suffix entries or the zero fallback, so their nonpositive gaps cannot improve best. |
| `src/unitary.rs:153:19`, `half_arc_sine` | `-` to `/` | The additional range iteration ends at a zero suffix entry or fallback and cannot improve best. |
| `src/unitary.rs:155:14`, `half_arc_sine` | `>` to `>=` | Equal largest gaps select the same two-point arc or arcs at least pi, whose half-arc sine saturates at one. |

The Choi mutation changes runtime but exposes no evaluation counter; its loop is finite.
`block <= 16` bounds the increase in iterations by a factor of 256.
For the tie cases, two distinct largest gaps below pi leave a complementary arc above pi;
when a gap is at least pi, two such gaps can only tie at pi and represent antipodal points.
Repeated phases do not change these arguments. The tests check antipodal ties, repeated phases,
positive zero bits, identity Weyl coherences in both precisions, exact Kraus entries and output
tail preservation, and fidelities of identical and orthogonal complex pure states.

## Timeout audit

| Location | Mutation | Does an iteration limit stop it? |
|---|---|---|
| `src/discrim.rs:196:14`, `copies_for_perfect_discrimination` | `<` to `<=` | No independent limit: lo=hi can repeat when hi=mid leaves the endpoints equal. |
| `src/discrim.rs:197:28`, `copies_for_perfect_discrimination` | `-` to `/` | No independent limit: lo=1, hi=2 gives mid=2 and hi=mid can repeat. |
| `src/discrim.rs:197:34`, `copies_for_perfect_discrimination` | `/` to `%` | No independent limit: the remainder midpoint can fail to shrink the interval. |
| `src/discrim.rs:201:22`, `copies_for_perfect_discrimination` | `+` to `*` | No independent limit: lo=mid*1 repeats when mid=lo. |
| `src/discrim.rs:201:22`, `copies_for_perfect_discrimination` | `+` to `-` | No independent limit: lo=mid-1 can move backward or repeat. |
| `src/discrim.rs:231:15`, `copies_arc` | `-=` to `/=` | No independent limit: j/=1 never decreases j while the predecessor remains larger. |
| `src/unitary.rs:145:15`, `half_arc_sine` | `-=` to `/=` | No independent limit: j/=1 never decreases j while the predecessor remains larger. |

The original loops terminate by strict index or interval decrease; the mutations remove that
progress guarantee. `phase_searches_terminate` runs descending phases and binary-search counts
in a child process, checks their exact results, and kills and reaps the child after two seconds
if a mutation stalls. This limits the regression test, without changing production loops.

## Verification

Cargo-mutants 27.1.0 completed the exact 24 supplied candidates against
`phase_searches_terminate`: **17 MISSED (all equivalent above), seven caught, zero timeouts**.
The seven caught candidates are precisely the original timeout list; the parent kills and reaps
a nonterminating child within two seconds. The command uses `--cargo-arg=--test=mutants_5_discrim_unitary`
and `--cargo-test-arg=phase_searches_terminate` so unrelated direct calls cannot hang the run.
A separate 71-second scan ran all new integration tests against the 17 equivalent candidates:
**17 MISSED, zero caught, zero timeouts**, confirming every classification with the full new file.

The unrestricted six-file command enumerates 731 candidates. The initial sweep was stopped
after 25 completed outcomes (24 caught, Complex::zero missed); repeated unrestricted attempts
were stopped before completing their baselines. This is not a completed 731-candidate sweep.
All MISSED candidates actually reported by these runs have a row in the table above.

The complete focused integration file passes in 0.01 seconds (eight tests including the shared
helper check); production sources, fixtures, dependencies and specifications are unchanged.
`tools/gate.sh` exited zero and ended with **GATE GREEN**. It passed workspace Clippy,
Rust std/no_std tests, and the configured binding checks. The successful invocation set
`TMPDIR` and `XDG_CACHE_HOME` to writable directories under `target/`; an earlier invocation
stopped when staticcheck tried to write to its default read-only cache. No configuration changed.
