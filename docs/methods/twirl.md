# Methods of src/twirl.rs

Choi matrices here are unnormalized and input first (index `i d + a`), size `d^2 x d^2`, `d = 2^n` or `d` in `1..=4`.

## pauli_twirl

Calculates: the Pauli error probabilities `p_P = <<P|J|P>> / d^2` of the twirled channel, with `|P>>_(i d + a) = P[a][i]`. Steps: check `n` in `1..=2`; for each Pauli string build the vector `|P>>` (`fill_pauli`), compute `<<P|J|P>>` with the Hermitian entries of `J` (`bracket`), divide the real part by `d^2`, write to `out[m]`. Errors: `InvalidInput n`, `j`, `out`. Source: the twirl is described in the book of Nielsen and Chuang (not read; gap).

## average_gate_fidelity

Calculates: `F_avg = (d F_pro + 1) / (d + 1)` with `F_pro` from `process_fidelity`. Steps: check `d` in `1..=4`; sum the real parts of `J[(i d + i), (k d + k)]` over `i, k`; divide by `d^2`; apply the formula. Errors: `InvalidInput d`, `j`. Source: Nielsen and Chuang (not read; gap).

## pauli_transfer_matrix

Calculates: `R[p 4^n + q] = Re sum_ijab P_q[i][j] P_p[b][a] J[(i d + a), (j d + b)] / d`, the Pauli transfer matrix of the channel. Definition: `R_pq = Tr(P_q Phi(P_p)) / d`; the code evaluates it from `J` (`fill_ptm`) with the Pauli entries of `pauli_entry`. Steps: check `n` in `1..=2`, `j`, room (`16^n`) in `out`; four nested sums per entry. Errors: `InvalidInput n`, `j`, `out`.

## process_fidelity

Calculates: `F_pro = sum_ij Re J[(i d + i), (j d + j)] / d^2`, the overlap of the Choi state with the maximally entangled state (definition). Steps: check `d` in `1..=4`; double sum; divide by `d^2`. Errors: `InvalidInput d`, `j`.

## unitarity

Calculates: `u = sum_{p,q >= 1} R_pq^2 / (d^2 - 1)`, the mean square of the non-identity block of the transfer matrix (definition used by Wallman et al.; the paper was not read). Steps: check `n`; `fill_ptm`; sum the squares for `p, q` from 1 to `d^2 - 1`; divide by `d^2 - 1`. Errors: `InvalidInput n`, `j`.
