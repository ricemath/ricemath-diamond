Previously missed: 33; killed by this row: 16; equivalent: 17.

The locations below refer to the original work packet; test additions can move line numbers.
The integration tests are in `tests/mutants_3_discrim_norms.rs`; the iteration-limit test is
in `src/eigen.rs` within `#[cfg(test)]`. Reference values use exact boundary arithmetic,
trigonometry of specified arcs, and explicitly ordered floating-point sums, not new fixtures.
The f32 regressions check both negative eigenvalue cutoffs and reject trace values one ulp
outside both ends of the accepted interval, including the sigma argument. The f64 regression
`fidelity_f64_rejects_one_ulp_beyond_each_negative_cutoff` rejects eigenvalues one ulp
beyond both cutoffs; `fidelity_f32_checks_both_sides_of_the_middle_matrix_cutoff` checks
the inclusive middle-matrix cutoff and the immediately adjacent rejected value.

## Equivalent mutants

| Location | Mutation | Code fact that preserves the result |
|---|---|---|
| `discrim.rs:224`, `copies_arc` | `<` to `<=` | The additional zero case assigns zero to a value that is already zero. |
| `discrim.rs:228`, `copies_arc` | `>` to `>=` (column 44) | Insertion sort moves equal values but leaves the sorted values unchanged. |
| `discrim.rs:239`, `copies_arc` | `-` to `+` | The extra gaps read zero from the unused array suffix or `get_real` fallback and are nonpositive, so they cannot exceed the nonnegative best gap. |
| `discrim.rs:239`, `copies_arc` | `-` to `/` | The one extra gap ends at the zero suffix or `get_real` fallback and cannot exceed the nonnegative best gap. |
| `discrim.rs:241`, `copies_arc` | `>` to `>=` | Equal largest gaps select the same two-point arc or an arc at least pi, for which every positive copy count saturates the distance. |
| `eigen.rs:325`, `rotate` | `||` to `&&` | With distinct p and q the additional updates touch only the p/q block, which is overwritten from saved app, aqq, and apq before return. |
| `norms.rs:277`, `state_fidelity` | `+` to `-` | Negating the reconstructed square root twice in S sigma S leaves the middle matrix and fidelity unchanged. |
| `norms.rs:309`, `state_fidelity` | `+` to `-` | The sum of nonnegative square roots changes sign and is then squared. |
| `pauli.rs:295`, `weyl_channel_choi` | `%` to `+` | Adding d to row instead of reducing it changes a by a multiple of d, removed by the next modulo. |
| `pauli.rs:298`, `weyl_channel_choi` | `%` to `+` | Adding d to col instead of reducing it changes b by a multiple of d, removed by the next modulo. |
| `pauli.rs:304`, `weyl_channel_choi` | `||` to `&&` | Either z=0 or i=j makes the angle zero, so computing its cosine and sine gives the same accumulated phase. |
| `unitary.rs:137`, `half_arc_sine` | `<` to `<=` | The additional zero case assigns zero to a value that is already zero. |
| `unitary.rs:142`, `half_arc_sine` | `>` to `>=` (column 44) | Insertion sort moves equal values but leaves the sorted values unchanged. |
| `unitary.rs:153`, `half_arc_sine` | `-` to `+` | The extra gaps end at zero suffix entries or the `get_real` fallback and cannot exceed the nonnegative best gap. |
| `unitary.rs:153`, `half_arc_sine` | `-` to `/` | The extra gap ends at zero and cannot exceed the nonnegative best gap. |
| `unitary.rs:155`, `half_arc_sine` | `>` to `>=` | Tied largest gaps give the same two-point arc or a saturated half-arc sine of one. |
| `witness.rs:127`, `diamond_lower_at` | `+` to `-` | Negating the reconstructed root on both sides of J leaves root J root unchanged. |

## Killed mutants

| Original location | Mutation | Regression test |
|---|---|---|
| `discrim.rs:190` | `<` to `<=` | `perfect_discrimination_accepts_the_u32_max_limit` checks the inclusive count limit. |
| `discrim.rs:224` | `||` to `&&` | `arc_of_a_phase_just_below_zero_wraps_to_zero` checks a remainder rounded to tau. |
| `discrim.rs:224` | `<` to `==` | `arc_of_a_phase_reduced_to_a_negative_value_is_zero` checks a negative remainder. |
| `discrim.rs:237` | `-` to `/` | `arc_of_two_phases_uses_the_wrap_gap_when_it_is_the_largest` checks the shortest arc. |
| `discrim.rs:240` | `-` to `+` | `shifting_a_short_arc_preserves_its_distance` checks that a global phase shift preserves a one-radian arc. |
| `eigen.rs:297` | `+=` to `*=` | `iteration_limit_rejects_nonconvergence` checks termination in an isolated child with a one-second deadline. |
| `norms.rs:158` | `*` to `+` | `helstrom_distinguishes_orthogonal_states_at_maximum_dimension` needs all 256 scratch entries, exceeding the mutated capacity of 32. |
| `norms.rs:265` | `<` to `<=` | `state_fidelity_accepts_rho_eigenvalue_exactly_at_minus_cutoff` checks the inclusive negative cutoff. |
| `norms.rs:306` | `<` to `<=` | `state_fidelity_accepts_sigma_eigenvalue_exactly_at_minus_cutoff` checks the middle-matrix cutoff. |
| `norms.rs:322` | `>` to `>=` | `state_fidelity_accepts_trace_exactly_at_the_tolerance` checks both trace boundaries. |
| `pauli.rs:293` | Each of three `*` to `/` mutations | `weyl_choi_needs_exactly_d_to_the_fourth_entries` checks the output-size boundary. |
| `witness.rs:138` | `+` to `-` | `witness_sums_eigenvalues_in_ascending_order` distinguishes the reversed eigenvalue summation order. |
| `witness.rs:149` | `+` to `-` | `witness_sums_eigenvalues_in_ascending_order` distinguishes the reversed eigenvalue summation order. |
| `witness.rs:219` | `+` to `-` | `witness_sums_eigenvalues_in_ascending_order` distinguishes the reversed eigenvalue summation order. |

The private iteration-limit test supplies a nonfinite work entry to make convergence impossible;
it tests the defensive sweep limit directly, without claiming that public APIs accept nonfinite input.
The parent terminates and reaps the child if the counter mutation removes the limit.

## Original timeout audit

| Location | Mutation | Does an iteration limit stop it? |
|---|---|---|
| `discrim.rs:196`, `copies_for_perfect_discrimination` | `<` to `<=` | No: when lo=hi and the upper branch keeps hi=mid, the interval no longer shrinks. |
| `discrim.rs:197`, `copies_for_perfect_discrimination` | `-` to `/` | No: with lo=1 and hi=2 the quotient midpoint is 2, so the upper branch repeats hi=mid=2. |
| `discrim.rs:197`, `copies_for_perfect_discrimination` | `/` to `%` | No: the remainder midpoint need not shrink the interval, so the same endpoints can repeat. |
| `discrim.rs:201`, `copies_for_perfect_discrimination` | `+` to `*` | No: lo=mid can repeat the lower endpoint indefinitely. |
| `discrim.rs:201`, `copies_for_perfect_discrimination` | `+` to `-` | No: lo=mid-1 can repeat or move backward instead of shrinking the interval. |
| `discrim.rs:231`, `copies_arc` | `-=` to `/=` | No: j/=1 leaves j unchanged when a predecessor exceeds r. |
| `unitary.rs:145`, `half_arc_sine` | `-=` to `/=` | No: j/=1 leaves j unchanged when a predecessor exceeds r. |

The real binary search and insertion sorts terminate by strict interval/index decrease;
they have no independent iteration cap. Production code remains unchanged in this tests-only row.
The Jacobi counter mutation is likewise unbounded without its sweep increment; the new test catches it.

## Input-range finding

`copies_arc` (`src/discrim.rs:223`) and `half_arc_sine` (`src/unitary.rs:136`) reduce
finite phases by subtracting a rounded multiple of tau. For the exactly represented integer
`17.0e15`, cancellation produces a negative remainder and the following branch replaces it
with zero. A nonzero integer cannot be an integer multiple of the irrational number tau,
so this is a loss of phase information for an accepted input. The negative-remainder test
checks the existing clamp behavior, rather than claiming an exact mathematical reference
for that large phase. Correcting range reduction is outside this tests-only row.

## Verification

Cargo-mutants 27.1.0 checked all 33 original mutants against the final regression file
and library unit tests: **16 caught, 17 missed, no timeouts** in 35 seconds. Every missed
mutant is listed in the equivalent table above. Both compilation and execution were limited
to those test targets; the project gate separately checks the complete project.
The requested unrestricted 958-candidate sweep was interrupted for the session time budget:
101 outcomes were recorded (91 caught, 3 missed, 6 timed out, 1 unviable). Its three misses
are `copies_arc:224` (`<` to `<=`), `copies_arc:228` (`>` to `>=`) and `copies_arc:239`
(`-` to `+`), all listed above. This is a partial sweep, not a claim about all 958 candidates.
