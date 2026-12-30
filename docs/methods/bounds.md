# Methods of src/bounds.rs

## diamond_bounds

Calculates: a lower and an upper limit of the diamond norm of a Hermiticity-preserving map from its Choi matrix `J` (size `d x d`, `d = d_in * d_out`, no unit).

Equation: `||J||_1 / d_in <= ||Phi||_diamond <= max(lambda_max(Tr_out |J|), lower)`, where `|J| = V diag(|lambda_k|) V^dagger` and `Tr_out` is the partial trace over the output.

Steps the code does:
1. Check `d_in`, `d_out` in `1..=MAX_DIM` with `d_in * d_out <= MAX_DIM`, and check that `j` is Hermitian with finite entries.
2. Copy `j` into a work matrix (lower triangle, mirrored by `herm_at`).
3. Find the eigenvalues and eigenvectors with the Jacobi solver `eigen_lower` (at most 64 sweeps; `NoValue` if it does not converge).
4. `lower = (sum_k |lambda_k|) / d_in`.
5. Rebuild `|J| = sum_k |lambda_k| v_k v_k^dagger`.
6. Form `Tr_out |J|` (a `d_in x d_in` matrix) by summing the entries `(i d_out + a, k d_out + a)` over `a`.
7. `upper = max(largest eigenvalue of that matrix, lower)`.

Range and errors: `InvalidInput` for `d_in`, `d_out`, `j`; `NoValue` when the iteration does not converge. The two limits need not meet.

Source: the formula is published in the book of Watrous (see the register); the book was not read here (`read: none`), so the function is in the gap list.

## diamond_distance_bounds

Calculates: the same two limits for the diamond distance of two channels with Choi matrices `J1` and `J2`.

Steps the code does: check the dimensions and both matrices (`j1`, then `j2`), form the difference `J = J1 - J2` entry by entry from the lower triangles, and run the same steps 3 to 7 as `diamond_bounds`.

Range and errors: as `diamond_bounds`, with the names `j1` and `j2`. The channels are not checked for complete positivity or trace preservation.

Source: as `diamond_bounds`; the book was not read (gap).
