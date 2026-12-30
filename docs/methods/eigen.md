# Methods of src/eigen.rs

## hermitian_eigenvalues

Calculates: the eigenvalues of a Hermitian `d x d` matrix `A`, ascending.

Steps the code does:
1. Check `d` in `1..=MAX_DIM`, `a` Hermitian with finite entries, and room in `values`.
2. `eigen_lower`: read only the lower triangle (the upper one is the conjugate, `herm_at`). Find the largest absolute real or imaginary part `m`. If `m = 0`, all values are 0. Otherwise scale the matrix by `2^-e` (`e` the exponent of `m`) so the iteration cannot overflow.
3. Cyclic complex Jacobi iteration: the stop test is `off^2 <= eps^2 * ||A||_F^2` where `off` is the norm of the off-diagonal part. Until then, one sweep rotates each pair `(p, q)` with `p < q` in order. The rotation takes `tau = (a_qq - a_pp) / (2 |a_pq|)`, `t = sign(tau) / (|tau| + sqrt(1 + tau^2))`, `c = 1 / sqrt(1 + t^2)`, `s = t c`, and the phase of `a_pq`. At most 64 sweeps; then `NoValue`.
4. Read the diagonal, scale back by `2^e`, sort ascending.

Range and errors: `InvalidInput` for `d`, `a`, `values`; `NoValue` if 64 sweeps do not converge.

Source: the Jacobi method is published in the book of Golub and Van Loan (see the register); it was not read here (gap).

## hermitian_eigen

Calculates: the same eigenvalues and also the eigenvectors, stored as the columns of `V` with `A = V diag(lambda) V^dagger`.

Steps the code does: as `hermitian_eigenvalues`, with `V` started as the identity, each rotation applied to the columns of `V`, and the columns sorted with the values. It checks room in `values` (`d`) and `vectors` (`d*d`).

Range and errors: as above, with `InvalidInput vectors`.

Source: as `hermitian_eigenvalues` (gap).

## psd_sqrt

Calculates: the square root `X` of a positive semidefinite Hermitian `A`, with `X^2 = A`.

Derivation: start from the spectral decomposition `A = V diag(lambda) V^dagger` with `V` unitary and `lambda_k >= 0` (from `hermitian_eigen`). Put `X = V diag(sqrt(lambda_k)) V^dagger`. Then `X^2 = V diag(sqrt(lambda_k))(V^dagger V) diag(sqrt(lambda_k)) V^dagger = V diag(lambda_k) V^dagger = A`, and `X` is Hermitian with eigenvalues `sqrt(lambda_k) >= 0`. This is what the code writes; the cutoff below is the only departure.

Steps the code does: check `d`, `a`, room in `out`; run `eigen_lower` with vectors; set `c = 8 d eps max|lambda|`; an eigenvalue below `-c` gives `InvalidInput a`; an eigenvalue at most `c` is replaced by 0, else by its square root; then `out[i][j] = sum_k V[i][k] conj(V[j][k]) sqrt(lambda_k)`.

Range and errors: `InvalidInput` for `d`, `a`, `out`; `NoValue` if the iteration does not converge.
