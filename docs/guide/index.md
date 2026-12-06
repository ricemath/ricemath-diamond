# Choose a quantum channel or matrix calculation

Find Rust functions for diamond-norm distance, Choi bounds, Hermitian matrix methods, Helstrom discrimination, Pauli twirling, and average gate fidelity; quantum channel quantities are dimensionless and phases use radians.

## What you can compute

These pages follow the task groups in the [README](../../README.md#what-you-can-compute).

- [Compare unitary quantum gates by diamond distance](unitary-channel-diamond-distance.md): Compute the full distance from relative eigenphases or two qubit matrices.
- [Compare Pauli and depolarizing noise](pauli-depolarizing-diamond-distance.md): Compute exact closed forms for Pauli channels, diagonal PTMs, and depolarizing noise.
- [Build Choi matrices from Kraus operators](choi-matrix-from-kraus-operators.md): Construct input-first Choi matrices and take the output partial trace.
- [Bound a channel diamond norm from its Choi matrix](diamond-norm-bounds-from-choi-matrix.md): Compute a norm or distance interval and locate chosen-input lower bounds.
- [Compute Hermitian eigenvalues, matrix norms, and square roots](hermitian-eigenvalues-and-matrix-norms.md): Decompose Hermitian matrices, compute trace and operator norms, or take a positive semidefinite square root.
- [Distinguish quantum states and unitary channels](helstrom-state-and-channel-discrimination.md): Compute optimal success probabilities with a prior.
- [Compute Pauli twirls and average gate fidelity](pauli-twirl-and-average-gate-fidelity.md): Extract twirled Pauli error probabilities and fidelity against identity.

## Which function do I need?

| Question and common synonyms | Public root functions | Guide |
|---|---|---|
| How far apart are two ideal gates? Unitary channel error, full diamond distance, relative eigenphases | `unitary_diamond_from_phases`, `unitary_diamond_qubit` | [Unitary distances](unitary-channel-diamond-distance.md) |
| How different are two Pauli noise models? Signed Pauli map norm, diagonal Pauli transfer matrix (PTM), depolarizing strength | `pauli_diagonal_diamond`, `pauli_channel_diamond`, `qubit_ptm_diamond`, `depolarizing_diamond` | [Pauli and depolarizing distances](pauli-depolarizing-diamond-distance.md) |
| How do I convert Kraus operators or a gate to Choi form? Channel-state representation, output partial trace, trace preservation | `choi_from_kraus`, `choi_of_unitary`, `choi_output_trace` | [Choi construction](choi-matrix-from-kraus-operators.md) |
| How do I bound a general noisy channel? Diamond norm interval, channel distance, entangled reference state or product-input witness | `diamond_bounds`, `diamond_distance_bounds`, `diamond_lower_at`, `diamond_lower_product` | [Choi bounds](diamond-norm-bounds-from-choi-matrix.md) and [chosen-input rules](../../spec/witness.yaml) |
| How do I find a Hermitian spectrum or eigenbasis? Cyclic complex Jacobi method, trace (nuclear) norm, spectral (operator) norm, PSD square root | `hermitian_eigenvalues`, `hermitian_eigen`, `trace_norm`, `operator_norm`, `psd_sqrt` | [Matrix methods](hermitian-eigenvalues-and-matrix-norms.md) |
| Can I tell two states or gates apart? Helstrom discrimination, Bayesian prior, optimal success probability | `helstrom_success`, `unitary_discrimination_from_phases`, `unitary_discrimination_qubit` | [State and channel discrimination](helstrom-state-and-channel-discrimination.md) |
| What are the Pauli error probabilities or average fidelity? Pauli twirl, process fidelity relation, identity target | `pauli_twirl`, `average_gate_fidelity` | [Twirl and fidelity](pauli-twirl-and-average-gate-fidelity.md) |

All README task groups have a page. For units, valid inputs, errors, and measured fixture accuracy, follow the linked guide. For the complete API table, see the [README function index](../../README.md#find-a-function-by-the-quantity-you-need).
