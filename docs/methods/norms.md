# Methods of src/norms.rs

## trace_norm

Calculates: `||A||_1 = sum_k |lambda_k|` for a Hermitian `d x d` matrix `A`.

Definition: the trace norm is the sum of the singular values. For a Hermitian matrix the singular values are the absolute values of the eigenvalues, so the formula is the definition.

Steps the code does: check `d` and `a`; `eigen_lower` (values only); sum the absolute values.

Range and errors: `InvalidInput` for `d`, `a`; `NoValue` if the Jacobi iteration does not converge.

## operator_norm

Calculates: `||A||_op = max_k |lambda_k|`. Definition: the largest singular value, which for a Hermitian matrix is the largest absolute eigenvalue.

Steps the code does: `eigen_lower` (values ascending); the answer is `max(|first|, |last|)`.

Range and errors: as `trace_norm`.

## helstrom_success

Calculates: the best success probability to tell two states `rho` and `sigma` apart with prior `w` for `rho`: `P = (1 + ||w rho - (1 - w) sigma||_1) / 2`, at most 1.

Steps the code does: check `d`, then `prior` finite in `[0, 1]`, then both states (Hermitian, finite); form `w rho - (1 - w) sigma` entry by entry; take its trace norm as in `trace_norm`; return `min(1, (1 + norm) / 2)`.

Range and errors: `InvalidInput` for `d`, `prior`, `rho`, `sigma`; `NoValue` if the iteration does not converge. Trace and positivity of the states are not checked.

Source: the formula is published in the book of Helstrom (see the register); it was not read here (gap).

## schatten_norm

Calculates: `||A||_p = (sum_k |lambda_k|^p)^(1/p)` for Hermitian `A` and `p >= 1`. Definition of the Schatten norm.

Steps the code does: check `p` finite and at least 1; `eigen_lower`; `top = max|lambda|`; if `top = 0` return 0; else `top * (sum_k (|lambda_k| / top)^p)^(1/p)`. The division by `top` avoids an overflow of the power.

Range and errors: `InvalidInput` for `d`, `a`, `p`; `NoValue` as above.

## state_fidelity

Calculates: the squared fidelity `F = (Tr sqrt(sqrt(rho) sigma sqrt(rho)))^2` of two density matrices. This is the definition of the squared (Uhlmann-Jozsa) fidelity.

Steps the code does: check `d`, both matrices, and that each real trace is within `1/4096` of 1; eigen-decompose `rho`; cutoff `c = 8 d eps max|lambda|`; an eigenvalue below `-c` gives `InvalidInput rho`; build `sqrt(rho)`; form `M = sqrt(rho) sigma sqrt(rho)`; eigenvalues `mu_k` of `M`; one below `-c` gives `InvalidInput sigma`; `F = (sum_k sqrt(max(mu_k, 0)))^2`.

Range and errors: `InvalidInput` for `d`, `rho`, `sigma`; `NoValue` as above.
