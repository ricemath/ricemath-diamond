# Methods of src/witness.rs

## diamond_lower_at

Calculates: the lower bound `||(sqrt(sigma) (x) I) J (sqrt(sigma) (x) I)||_1` of the diamond norm for a reference state `sigma` (`d_in x d_in`, trace 1). Steps: check `d_in`, `d_out`, product at most `MAX_DIM`, `j` Hermitian; check `sigma` has trace 1 within `2^-12`; eigen-decompose `sigma`, cutoff `c = 8 d_in eps max|lambda|`, an eigenvalue below `-c` gives `InvalidInput sigma`; build `sqrt(sigma)`; multiply `J` by `sqrt(sigma) (x) I` from the left and the right; return the trace norm (sum of absolute eigenvalues) of the product. Errors: `InvalidInput d_in`, `d_out`, `j`, `sigma`; `NoValue`. Source: Watrous (not read; gap).

## diamond_lower_product

Calculates: `||Phi(|phi><phi|)||_1`, a lower bound from a pure input `phi` (`ket`, norm 1 within `2^-12`), where `Phi(|phi><phi|)_ab = sum_ij phi_i conj(phi_j) J[(i d_out + a), (j d_out + b)]`. Steps: check the sizes and `ket`; form the `d_out x d_out` output matrix; return its trace norm. Errors: `InvalidInput`, `NoValue`. Source: Watrous (not read; gap).
