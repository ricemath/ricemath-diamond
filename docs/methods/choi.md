# Methods of src/choi.rs

## choi_from_kraus

Calculates: the Choi matrix `J` of the map `Phi(X) = sum_m K_m X K_m^dagger` (no unit), input index first.

Equation: `J = sum_ij |i><j| (x) Phi(|i><j|)`.

Derivation: start from the definition of `J` above and the Kraus form of `Phi`. Then `Phi(|i><j|) = sum_m K_m |i><j| K_m^dagger = sum_m (K_m |i>)(K_m |j>)^dagger`. The entry `(a, b)` of this matrix is `sum_m K_m[a][i] conj(K_m[b][j])`, because `K_m |i>` is column `i` of `K_m`. The block `|i><j|` of the outer product puts it at the row `i d_out + a` and the column `j d_out + b`. So `J[(i d_out + a), (j d_out + b)] = sum_m K_m[a][i] conj(K_m[b][j])`. This is what the code writes.

Steps the code does: check the dimensions (`1..=MAX_DIM`, product at most `MAX_DIM`), check that `kraus` is a non-empty multiple of `d_in * d_out` finite entries, check that `out` has room for `(d_in d_out)^2` entries, then fill `out` with the sum over the Kraus operators (`write_choi`).

Range and errors: `InvalidInput` for `d_in`, `d_out`, `kraus`, `out`. No check of trace preservation (use `choi_output_trace`).

## choi_of_unitary

Calculates: the Choi matrix of `X -> u X u^dagger`.

Derivation: it is the case of one Kraus operator `K_1 = u` in the derivation of `choi_from_kraus`, so `J[(i d + a), (j d + b)] = u[a][i] conj(u[b][j])`. The code calls the same writer `write_choi`, so the bits equal those of `choi_from_kraus`.

Steps the code does: check `d` in `1..=MAX_DIM` and `d * d <= MAX_DIM`, check that `u` is `d x d`, finite and unitary within `2^-12` per entry of `u^dagger u - I`, check room in `out` (`d^4`), then write.

Range and errors: `InvalidInput` for `d`, `u`, `out`. The trace of `J` is `d`, not 1.

## choi_output_trace

Calculates: the partial trace over the output, `(Tr_out J)[i][k] = sum_a J[(i d_out + a), (k d_out + a)]`.

Derivation: this is the definition of the partial trace over the second factor of `C^(d_in) (x) C^(d_out)`, written in the index order `i d_out + a` of the Choi matrix. For a trace-preserving map, `Tr Phi(|i><k|) = delta_ik`, so the result is the identity.

Steps the code does: check dimensions, check that `j` has `(d_in d_out)^2` finite entries (Hermiticity is not required), check room in `out`, then for each `(i, k)` sum the `d_out` diagonal-block entries.

Range and errors: `InvalidInput` for `d_in`, `d_out`, `j`, `out`.
