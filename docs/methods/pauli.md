# Methods of src/pauli.rs

Notation: `P` runs over the `4^n` Pauli strings; a Pauli-diagonal map is `X -> sum_P c_P P X P`.

## pauli_diagonal_diamond

Calculates: `||X -> sum_P c_P P X P||_diamond = sum_P |c_P|`. Steps: check `n` in `1..=4` and `c` (`4^n` finite values); sum the absolute values. Errors: `InvalidInput n` or `c`. Source: the formula is published in the book of Watrous (not read; gap).

## pauli_channel_diamond

Calculates: `sum_P |p_P - q_P|` for two Pauli channels with probabilities `p`, `q`. Steps: check `n`, `p`, `q` (finite, each in `[0, 1]`); sum `|p_k - q_k|` over `4^n` entries. Errors: `InvalidInput n`, `p`, `q`. Source: Watrous (not read; gap).

## qubit_ptm_diamond

Calculates: for two qubit Pauli channels with diagonal Pauli transfer entries `a`, `b` (3 values each), with `x, y, z` the differences `a_k - b_k`: `(|x+y+z| + |x-y-z| + |y-x-z| + |z-x-y|) / 4`. Steps: check that both have three finite values; form the differences; add the four absolute values in that order; multiply by `0.25`. Errors: `InvalidInput a` or `b`. Source: Watrous (not read; gap).

## depolarizing_diamond

Calculates: `2 |p - q| (d^2 - 1) / d^2` for two depolarizing channels of dimension `d` with parameters `p`, `q`. Steps: check `d` in `1..=MAX_DIM` and finite `p`, `q`; `g = |p - q|`; `(g + g) (f - 1) / f` with `f = d^2`. Errors: `InvalidInput d`, `p`, `q`. Source: Watrous (not read; gap).

## weyl_channel_diamond

Calculates: `sum_{x,z} |p_xz - q_xz|` for two Weyl channels (weights indexed `x d + z`, `d^2` weights each). Steps: check `d` in `1..=16`, both weight lists (finite, in `[0, 1]`; the sum is not checked); sum the absolute differences. Errors: `InvalidInput d`, `p`, `q`. Source: Watrous (not read; gap).

## dephasing_diamond

Calculates: `2 |p - q| (d - 1) / d` for two dephasing channels. Steps: check `d` and finite scalars; `g = |p - q|`; `(g + g) (d - 1) / d`. Errors: `InvalidInput d`, `p`, `q`. Source: Watrous (not read; gap).

## weyl_channel_choi

Calculates: the input-first Choi matrix of a Weyl channel, `J[i d + a, j d + b] = sum_z p[x d + z] exp(2 pi i z (i - j) / d)` when `x = (a - i) mod d = (b - j) mod d`, else 0. Steps: check `d` in `1..=4` and room (`d^4`) in `out`; for each row and column pair compute `x`, test that the two shifts agree, and sum over `z` the weight times the phase (the phase is 1 when `z = 0` or `i = j`). Entries beyond `d^4` are not touched. Errors: `InvalidInput d`, `p`, `out`. Source: Watrous (not read; gap).
