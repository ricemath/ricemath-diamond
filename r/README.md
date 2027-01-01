# ricemathdiamond, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-diamond/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-diamond/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-diamond/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-diamond/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-diamond/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-diamond/blob/main/vb/README.md)

This R package gives the diamond distance of two quantum channels, and other values for one-qubit and many-qubit gates. The diamond distance is a number from 0 to 2. A small number means that a test can hardly tell two machines apart. A large number means that a test can tell them apart almost every time. The package calls the ricemath-diamond C library.

## Install

Build the C library first, then install the package from the `r/` folder. You need R 4.0 or later, a C compiler and Rust.

```sh
cargo build --release -p ricemath-diamond-capi
RICEMATH_DIAMOND_LIBDIR=$PWD/target/release R CMD INSTALL r
```

The package links the static library `libricemath_diamond_capi.a` of that folder into its own code. Once the package is installed, you can delete or move the build folder: `library(ricemathdiamond)` does not need it.

## Quick start

This program compares the identity gate with a T gate. The phases are in radians. The chance of each gate is 0.5.

```r
library(ricemathdiamond)
phases <- c(0, pi / 4)
d <- unitary_diamond_from_phases(phases)
s <- unitary_discrimination_from_phases(0.5, phases)
cat(sprintf("diamond distance: %.12f\n", d))
cat(sprintf("success probability: %.12f\n", s))
```

```text
diamond distance: 0.765366864730
success probability: 0.691341716183
```

## Errors

A call that fails raises an R error. The error has the classes `ricemath_invalid_input`, `ricemath_diamond_error`, `error` and `condition`. Its fields `status`, `field` and `reason` say what was wrong. Use `tryCatch` to read it.

```r
r <- tryCatch(unitary_diamond_from_phases(numeric(0)),
              ricemath_diamond_error = function(e) e)
cat(conditionMessage(r), "\n")
```

```text
unitary_diamond_from_phases: invalid_input (phases): must hold 1 ..= MAX_DIM phases
```

The text names the function, the kind of fault, the input and the reason. Correct that input and call again.

## Functions

A matrix is a base R matrix. A matrix from the package is a base R matrix too. Angles are in radians. A chance has no unit. Each function below raises `ricemath_invalid_input` when an input is out of range or not finite.

`diamond_version()` gives the version of the C library as text.

### diamond_bounds

**In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.

**Call:** `diamond_bounds(d_in, d_out, j)`

**Inputs:** `d_in`, `d_out`: sizes. `j`: a Choi matrix.

**Result:** a named vector with `lower` and `upper`, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### diamond_distance_bounds

**In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.

**Call:** `diamond_distance_bounds(d_in, d_out, j1, j2)`

**Inputs:** `d_in`, `d_out`: sizes. `j1`, `j2`: two Choi matrices.

**Result:** a named vector with `lower` and `upper`, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### choi_from_kraus

**In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.

**Call:** `choi_from_kraus(d_in, d_out, kraus)`

**Inputs:** `d_in`, `d_out`: sizes (counts). `kraus`: a list of `d_out` by `d_in` matrices.

**Result:** the Choi matrix, size `d_in * d_out`.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### choi_of_unitary

**In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.

**Call:** `choi_of_unitary(u)`

**Inputs:** `u`: a unitary matrix.

**Result:** the Choi matrix of size `d * d`.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### choi_output_trace

**In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.

**Call:** `choi_output_trace(d_in, d_out, j)`

**Inputs:** `d_in`, `d_out`: sizes. `j`: a Choi matrix of size `d_in * d_out`.

**Result:** a matrix of size `d_in`.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### unitary_discrimination_from_phases

**In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.

**Call:** `unitary_discrimination_from_phases(prior, phases)`

**Inputs:** `prior`: chance of the first gate, 0 to 1. `phases`: 1 to 16 angles in radians.

**Result:** a chance from 0.5 to 1, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### unitary_discrimination_qubit

**In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.

**Call:** `unitary_discrimination_qubit(prior, u, v)`

**Inputs:** `prior`: 0 to 1. `u`, `v`: two 2 by 2 unitary matrices.

**Result:** a chance from 0.5 to 1, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### hermitian_eigen

**In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.

**Call:** `hermitian_eigen(a)`

**Inputs:** `a`: Hermitian matrix, size 1 to 16.

**Result:** a list with `values` (rising order) and `vectors` (column k goes with `values[k]`).

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### hermitian_eigenvalues

**In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"

**Call:** `hermitian_eigenvalues(a)`

**Inputs:** `a`: a square matrix (a base R matrix of complex or real numbers), Hermitian, size 1 to 16.

**Result:** a numeric vector of eigenvalues in rising order.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### psd_sqrt

**In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.

**Call:** `psd_sqrt(a)`

**Inputs:** `a`: Hermitian matrix with no negative eigenvalue.

**Result:** the square root, a complex matrix of the same size.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### helstrom_success

**In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.

**Call:** `helstrom_success(prior, rho, sigma)`

**Inputs:** `prior`: chance of the first state, 0 to 1. `rho`, `sigma`: density matrices of the same size.

**Result:** a chance from 0 to 1, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### operator_norm

**In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.

**Call:** `operator_norm(a)`

**Inputs:** `a`: square matrix, size 1 to 16.

**Result:** one number, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### trace_norm

**In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.

**Call:** `trace_norm(a)`

**Inputs:** `a`: square matrix, size 1 to 16.

**Result:** one number, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### depolarizing_diamond

**In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.

**Call:** `depolarizing_diamond(d, p, q)`

**Inputs:** `d`: size. `p`, `q`: depolarizing strengths, 0 to 1.

**Result:** the distance, a number from 0 to 2, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### pauli_channel_diamond

**In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.

**Call:** `pauli_channel_diamond(n, p, q)`

**Inputs:** `n`: qubits. `p`, `q`: weight vectors of `4^n` values.

**Result:** the distance, a number from 0 to 2, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### pauli_diagonal_diamond

**In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.

**Call:** `pauli_diagonal_diamond(n, c)`

**Inputs:** `n`: qubits. `c`: the diagonal values, `4^n` numbers.

**Result:** one number, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### qubit_ptm_diamond

**In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.

**Call:** `qubit_ptm_diamond(a, b)`

**Inputs:** `a`, `b`: the three diagonal values of each one-qubit Pauli transfer matrix.

**Result:** the distance, a number from 0 to 2, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### average_gate_fidelity

**In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.

**Call:** `average_gate_fidelity(d, j)`

**Inputs:** `d`: size. `j`: a Choi matrix.

**Result:** a number from 0 to 1, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### pauli_twirl

**In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.

**Call:** `pauli_twirl(n, j)`

**Inputs:** `n`: number of qubits. `j`: a Choi matrix.

**Result:** the Choi matrix of the twirled channel.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### unitary_diamond_from_phases

**In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.

**Call:** `unitary_diamond_from_phases(phases)`

**Inputs:** `phases`: 1 to 16 finite angles in radians. Order and a common shift do not matter.

**Result:** the diamond distance, a number from 0 to 2, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### unitary_diamond_qubit

**In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.

**Call:** `unitary_diamond_qubit(u, v)`

**Inputs:** `u`, `v`: two 2 by 2 unitary matrices.

**Result:** the diamond distance, a number from 0 to 2, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### diamond_lower_at

**In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.

**Call:** `diamond_lower_at(d_in, d_out, j, sigma)`

**Inputs:** `d_in`, `d_out`: sizes. `j`: a Choi matrix. `sigma`: an input density matrix.

**Result:** one number, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

### diamond_lower_product

**In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.

**Call:** `diamond_lower_product(d_in, d_out, j, ket)`

**Inputs:** `d_in`, `d_out`: sizes. `j`: a Choi matrix. `ket`: a pure input state, a vector of `d_in` complex numbers.

**Result:** one number, no unit.

**It fails when:** an input is out of range, has the wrong size or is not finite. The error class is `ricemath_invalid_input`.

## Release notes

- v0.1.2: first release of the R package.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-diamond/issues).

## Technical notes

To run the tests, install `testthat` and run `tools/gate.sh`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## C number forms

The forms of this language come with its own task. These C exports are excluded:

`rm_diamond_pauli_diagonal_diamond_ratio`, `rm_diamond_pauli_diagonal_diamond_i64`, `rm_diamond_pauli_channel_diamond_ratio`, `rm_diamond_pauli_channel_diamond_i64`, `rm_diamond_qubit_ptm_diamond_ratio`, `rm_diamond_qubit_ptm_diamond_i64`, `rm_diamond_depolarizing_diamond_ratio`, `rm_diamond_depolarizing_diamond_i64`, `rm_diamond_unitary_diamond_from_phases_ratio`, `rm_diamond_unitary_diamond_from_phases_i64`, `rm_diamond_unitary_discrimination_from_phases_ratio`, `rm_diamond_unitary_discrimination_from_phases_i64`, `rm_diamond_weyl_channel_diamond_ratio`, `rm_diamond_weyl_channel_diamond_i64`, `rm_diamond_dephasing_diamond_ratio`, `rm_diamond_dephasing_diamond_i64`, `rm_diamond_unitary_diamond_copies_from_phases_ratio`, `rm_diamond_unitary_diamond_copies_from_phases_i64`, `rm_diamond_unitary_discrimination_copies_from_phases_ratio`, `rm_diamond_unitary_discrimination_copies_from_phases_i64`, `rm_diamond_copies_for_perfect_discrimination_ratio`, `rm_diamond_copies_for_perfect_discrimination_i64`, `rm_diamond_pauli_channel_discrimination_ratio`, `rm_diamond_pauli_channel_discrimination_i64`, `rm_diamond_depolarizing_discrimination_ratio`, `rm_diamond_depolarizing_discrimination_i64`, `rm_diamond_qubit_ptm_discrimination_ratio`, `rm_diamond_qubit_ptm_discrimination_i64`.
