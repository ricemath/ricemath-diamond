# Methods of src/discrim.rs

Common step (`success`): with prior `w`, `s` the sine term, `P = min(1, (1 + sqrt((1 - 2 w)^2 + 4 w (1 - w) s^2)) / 2)`. `s = sin(a / 2)` for an arc `a < pi`, else 1. Pauli-type functions use `P = min(1, (1 + sum_k |w p_k - (1 - w) q_k|) / 2)` (`finish`). The prior is checked finite in `[0, 1]` first.

## unitary_discrimination_from_phases

Calculates: `P` of the common step with `s` from the shortest arc of the eigenphases (as `unitary_diamond_from_phases`). Errors: `InvalidInput prior`, `phases`. Source: Helstrom (not read; gap).

## unitary_discrimination_qubit

Calculates: `P` with `s` from `qubit_half_gap` of two qubit unitaries. Errors: `InvalidInput prior`, `u`, `v`. Source: Helstrom (not read; gap).

## unitary_diamond_copies_from_phases

Calculates: `2 s_N` for `N` parallel copies: `s_N = sin(N a / 2)` if `N a < pi`, else 1, with `a` the shortest arc (`copies_arc`, the same sort-and-gap steps as `unitary_diamond_from_phases`). Errors: `InvalidInput phases`, `copies` (zero). Source: Watrous (not read; gap).

## unitary_discrimination_copies_from_phases

Calculates: `P` of the common step with `s_N`. Errors: `InvalidInput prior`, `phases`, `copies`. Source: Watrous (not read; gap).

## copies_for_perfect_discrimination

Calculates: the least `N` with `N a >= pi` in the float type `T`. Steps: arc `a`; if `a <= 0` or `u32::MAX * a < pi` return `NoValue`; binary search on `[1, u32::MAX]` for the first `N` with `from_u32(N) * a >= pi`. Source: Watrous (not read; gap).

## pauli_channel_discrimination

Calculates: `finish(sum_k |w p_k - (1 - w) q_k|)` over `4^n` entries. Errors: `InvalidInput prior`, `n`, `p`, `q`. Source: Watrous (not read; gap).

## depolarizing_discrimination

Calculates: with `f = d^2`, `c0 = w (1 - p + p / f) - (1 - w)(1 - q + q / f)`, `c1 = (w p - (1 - w) q) / f`, `finish(|c0| + (f - 1) |c1|)`. Errors: `InvalidInput prior`, `d`, `p`, `q`. Source: Watrous (not read; gap).

## qubit_ptm_discrimination

Calculates: the four probabilities `(1 + x + y + z)/4`, `(1 + x - y - z)/4`, `(1 - x + y - z)/4`, `(1 - x - y + z)/4` of each diagonal `(x, y, z)`, then `finish(sum |w pa_k - (1 - w) pb_k|)`. Errors: `InvalidInput prior`, `a`, `b`. Source: Watrous (not read; gap).
