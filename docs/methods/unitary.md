# Methods of src/unitary.rs

## unitary_diamond_from_phases

Calculates: `||U . U^dagger - V . V^dagger||_diamond = 2 sin(a / 2)` for the shortest arc `a < pi` that holds the eigenphases of `U^dagger V` on the circle, else 2. Steps (`half_arc_sine`): check `1..=MAX_DIM` finite phases; reduce each phase to `[0, 2 pi)` with `floor`; insertion-sort them; the biggest gap between neighbours, including the wrap gap `first + 2 pi - last`, decides the arc `a = 2 pi - gap`; if `a >= pi` the half sine is 1, else `sin(a / 2)`; the result is twice that. Errors: `InvalidInput phases`. Source: the formula (distance `2 sqrt(1 - delta^2)`) is published in the book of Watrous (not read; gap).

## unitary_diamond_qubit

Calculates: the same distance for two qubit unitaries, `|lambda_1 - lambda_2|`, at most 2. Steps (`qubit_half_gap`): check both matrices (4 finite entries, unitary within `2^-12` per entry); `w = U^dagger V`; `z = (w00 - w11)^2 + 4 w01 w10`; half gap `= min(1, sqrt(|z|) / 2)` using `hypot` for `|z|`; the result is twice that. Errors: `InvalidInput u`, `v`. Source: Watrous (not read; gap).
