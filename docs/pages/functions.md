# ricemath-diamond

**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily. A large number means that a test can tell them apart almost every time. A quantum computer maker uses it to ask: "How far is my real gate from the perfect gate?" The library also tells you the best chance to guess which of two machines you hold. For example, a perfect "do nothing" gate and a gate that flips the system are far apart: the library gives the largest distance, 2. You can use the library from several languages. It needs no other library and no memory allocation.

## Words to know

- **Quantum system:** a small object, such as one atom, that follows quantum rules. This library works with systems of 16 levels or fewer.
- **Qubit:** a quantum system with two levels. It is the quantum form of a bit.
- **Dimension:** the number of levels of a system. A qubit has dimension 2. The library calls it `d`. The largest allowed size is `MAX_DIM`, which is 16.
- **Channel:** a process that changes a quantum system. A gate, a noisy wire and a measurement error are channels.
- **Unitary:** a perfect, noise-free change of a system. A unitary is a square table of complex numbers.
- **Complex number:** a number with two parts, a real part and an imaginary part. The library type is `Complex`.
- **Matrix:** a square table of numbers. The library stores a matrix row by row in one flat list ("row-major").
- **Hermitian matrix:** a matrix that equals its own mirror image with the imaginary signs flipped. Its eigenvalues are real numbers.
- **Eigenvalue:** one of the special numbers that belong to a matrix. A matrix of size `d` has `d` of them.
- **Eigenphase:** the angle, in radians, of an eigenvalue of a unitary. A radian is an angle unit. A half turn is about 3.14159 radians.
- **Trace:** the sum of the numbers on the diagonal of a matrix.
- **Choi matrix:** one matrix that holds all of a channel. This library uses the form with no scaling: the trace of the Choi matrix of a channel equals the input dimension.
- **Kraus operators:** a list of small matrices that together describe a channel.
- **Pauli channel:** a channel that applies one of the four Pauli operations (I, X, Y, Z) at random. Each operation has a probability. The list order is I, X, Y, Z.
- **Depolarizing channel:** a channel that, with some weight, replaces the system with a fully mixed one.
- **Diamond norm:** the standard size of the difference between two channels. A value of 0 means equal channels. A value of 2 means channels that a test can always tell apart.
- **Prior:** your first guess, as a number from 0 to 1, of the chance that the first machine is the one you hold.
- **Success probability:** the best chance to name the right machine. It is a number from 0 to 1.
- **Lower bound and upper bound:** a number that the true answer cannot go below, and a number that it cannot go above.
- **Error:** the library gives an `Error` and no result when an input is bad (`InvalidInput`) or when a calculation does not finish (`NoValue`).

## Eigenvalues and norms

### hermitian_eigenvalues

**In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"

**Inputs:**
- `d`: the matrix size, a count from 1 to 16.
- `a`: the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian. Its unit is your unit.
- `values`: room for the result, at least `d` numbers.

**Result:** the eigenvalues in `values`, in rising order, in the unit of `a`.

**It fails when:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` is too short; or the calculation does not finish.

**Method:** Jacobi rotations on the lower triangle of the matrix.

### hermitian_eigen

**In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.

**Inputs:**
- `d`: the matrix size, a count from 1 to 16.
- `a`: the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian.
- `values`: room for at least `d` numbers.
- `vectors`: room for at least `d * d` complex numbers.

**Result:** the eigenvalues in `values`, in rising order. Column `k` of `vectors` is the direction for `values[k]`. The directions have length 1 and are at right angles.

**It fails when:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` or `vectors` is too short; or the calculation does not finish.

**Method:** Jacobi rotations on the lower triangle of the matrix, with the rotations collected for the vectors.

### psd_sqrt

**In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.

**Inputs:**
- `d`: the matrix size, a count from 1 to 16.
- `a`: the matrix, `d * d` complex numbers, row by row. Hermitian, with no eigenvalue below a small negative limit. Its unit is your unit.
- `out`: room for at least `d * d` complex numbers.

**Result:** the root matrix in `out`. Its unit is the square root of the unit of `a`. Very small eigenvalues count as zero.

**It fails when:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `out` is too short; an eigenvalue is clearly negative; or the calculation does not finish.

**Method:** takes the eigenvalues and directions, then roots each eigenvalue and rebuilds the matrix.

### trace_norm

**In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.

**Inputs:**
- `d`: the matrix size, a count from 1 to 16.
- `a`: the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian.

**Result:** one number, 0 or more, in the unit of `a`.

**It fails when:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish.

**Method:** sums the absolute values of the eigenvalues.

### operator_norm

**In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.

**Inputs:**
- `d`: the matrix size, a count from 1 to 16.
- `a`: the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian.

**Result:** one number, 0 or more, in the unit of `a`.

**It fails when:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish.

**Method:** takes the largest absolute value of the eigenvalues.

### helstrom_success

**In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.

**Inputs:**
- `d`: the state size, a count from 1 to 16.
- `prior`: the first guess for the first state, from 0 to 1.
- `rho`: the first state, `d * d` complex numbers, Hermitian, row by row.
- `sigma`: the second state, in the same form.

**Result:** the best success probability, a number from 0 to 1. Only the shape of the inputs is checked. You must give states with trace 1 and no negative eigenvalue.

**It fails when:** `d` is outside 1 to 16; `prior` is not finite or is outside 0 to 1; `rho` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish.

**Method:** the Helstrom formula, one half of 1 plus the trace norm of the weighted difference of the states, with a limit of 1.

## Choi matrices

### choi_from_kraus

**In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.

**Inputs:**
- `d_in`: the input size, a count from 1 to 16.
- `d_out`: the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16.
- `kraus`: one or more blocks, each of `d_out` rows and `d_in` columns, row by row, as complex numbers that are finite.
- `out`: room for at least `(d_in * d_out)^2` complex numbers.

**Result:** the Choi matrix in `out`, with no scaling. The function does not check that the channel keeps the trace.

**It fails when:** `d_in` or `d_out` is out of range, or the product is more than 16; `kraus` is empty, has a length that is not a whole number of blocks, or has a number that is not finite; or `out` is too short.

**Method:** adds, for each Kraus block, the product of the block entries with the conjugate entries.

### choi_of_unitary

**In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.

**Inputs:**
- `d`: the gate size, a count from 1 to 16, with `d * d` at most 16.
- `u`: the unitary, `d * d` complex numbers, row by row, all finite. Each entry of `u` times its conjugate transpose, less the identity, must be within 2^-12 (about 0.000244).
- `out`: room for at least `d^4` complex numbers.

**Result:** the Choi matrix in `out`, with no scaling. Its trace is `d`.

**It fails when:** `d` is out of range, or `d * d` is more than 16; `u` has the wrong length, has a number that is not finite or is not unitary; or `out` is too short.

**Method:** the Kraus form with one block, `u`.

### choi_output_trace

**In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.

**Inputs:**
- `d_in`: the input size, a count from 1 to 16.
- `d_out`: the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16.
- `j`: the Choi matrix, `(d_in * d_out)^2` complex numbers that are finite, row by row.
- `out`: room for at least `d_in * d_in` complex numbers.

**Result:** a `d_in` by `d_in` matrix in `out`. It is the identity for a Choi matrix with no scaling of a channel that keeps the trace.

**It fails when:** `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length or a number that is not finite; or `out` is too short.

**Method:** adds the entries of `j` that have the same output index.

## Bounds on the diamond norm

### diamond_bounds

**In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.

**Inputs:**
- `d_in`: the input size, a count from 1 to 16.
- `d_out`: the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16.
- `j`: the Choi matrix with no scaling, `(d_in * d_out)^2` complex numbers, Hermitian, row by row.

**Result:** a `DiamondBounds` value with a `lower` and an `upper` number, with no unit. The two numbers can differ.

**It fails when:** `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish.

**Method:** the lower limit is the trace norm of `j` over `d_in`; the upper limit is the largest eigenvalue of the output trace of the absolute value of `j`, and never below the lower limit.

### diamond_distance_bounds

**In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.

**Inputs:**
- `d_in`: the input size, a count from 1 to 16.
- `d_out`: the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16.
- `j1`: the first Choi matrix with no scaling, Hermitian, `(d_in * d_out)^2` complex numbers.
- `j2`: the second Choi matrix, in the same form.

**Result:** a `DiamondBounds` value with a `lower` and an `upper` number, with no unit. Equal inputs give 0 and 0.

**It fails when:** `d_in` or `d_out` is out of range, or the product is more than 16; `j1` or `j2` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish.

**Method:** the bounds of `diamond_bounds` for the difference `j1 - j2`.

### diamond_lower_at

**In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.

**Inputs:**
- `d_in`: the input size, a count from 1 to 16.
- `d_out`: the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16.
- `j`: the Hermitian Choi matrix of the difference, `(d_in * d_out)^2` complex numbers.
- `sigma`: the input state, `d_in * d_in` complex numbers, Hermitian, with trace 1 within 2^-12 and no negative eigenvalue.

**Result:** one number with no unit. It is a lower limit; it can be below the true value.

**It fails when:** a size is out of range; `j` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; the trace of `sigma` is not 1 within 2^-12; `sigma` has a clearly negative eigenvalue; or the calculation does not finish.

**Method:** takes the trace norm of the output of `j` with the square root of `sigma` on both sides of the input part.

### diamond_lower_product

**In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.

**Inputs:**
- `d_in`: the input size, a count from 1 to 16.
- `d_out`: the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16.
- `j`: the Hermitian Choi matrix of the difference, `(d_in * d_out)^2` complex numbers.
- `ket`: `d_in` complex amplitudes, finite, with squared length 1 within 2^-12.

**Result:** one number with no unit. It is a lower limit; it can be below the true value.

**It fails when:** a size is out of range; `j` has the wrong length, a number that is not finite or is not Hermitian; `ket` has the wrong length, a number that is not finite or a squared length that is not 1 within 2^-12; or the calculation does not finish.

**Method:** forms the output matrix for the input `ket` and takes its trace norm.

## Exact distances

### unitary_diamond_from_phases

**In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.

**Inputs:**
- `phases`: 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate. Their order and a common shift do not matter.

**Result:** the diamond distance, a number from 0 to 2, with no unit.

**It fails when:** `phases` is empty, has more than 16 values, or has a value that is not finite.

**Method:** finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

### unitary_diamond_qubit

**In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.

**Inputs:**
- `u`: the first gate, 4 complex numbers (a 2 by 2 matrix, row by row), finite and unitary within 2^-12 per entry.
- `v`: the second gate, in the same form.

**Result:** the diamond distance, a number from 0 to 2, with no unit. A global phase does not change it.

**It fails when:** `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. The function checks `u` first.

**Method:** forms `W`, the conjugate transpose of `u` times `v`, and uses the gap of its two eigenvalues, with a stable formula.

### pauli_diagonal_diamond

**In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.

**Inputs:**
- `n`: the number of qubits, a count from 1 to 4.
- `c`: `4^n` finite weights, with no unit, in the order I, X, Y, Z for each qubit (the first qubit is the most significant). The weights can be negative.

**Result:** the sum of the absolute values of the weights, with no unit.

**It fails when:** `n` is outside 1 to 4; or `c` has a length other than `4^n` or a number that is not finite.

**Method:** sums the absolute values of the weights.

### pauli_channel_diamond

**In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.

**Inputs:**
- `n`: the number of qubits, a count from 1 to 4.
- `p`: `4^n` probabilities of the first channel, each from 0 to 1, in the order I, X, Y, Z for each qubit.
- `q`: the probabilities of the second channel, in the same form.

**Result:** the diamond distance, with no unit. It is the sum of `|p - q|` over all entries. The sums of `p` and `q` are not checked.

**It fails when:** `n` is outside 1 to 4; or `p` or `q` has a length other than `4^n`, a number that is not finite, or a number outside 0 to 1.

**Method:** sums the absolute differences of the probabilities.

### qubit_ptm_diamond

**In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.

**Inputs:**
- `a`: three finite numbers for the X, Y and Z entries of the first channel, with no unit. The identity entry is always 1.
- `b`: three numbers for the second channel, in the same form.

**Result:** the diamond distance, with no unit. The function does not check that the channels are physical.

**It fails when:** `a` or `b` has a length other than 3 or a number that is not finite. The function checks `a` first.

**Method:** turns each channel into four Pauli probabilities and sums their absolute differences.

### depolarizing_diamond

**In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.

**Inputs:**
- `d`: the system size, a count from 1 to 16. It is the dimension, and not the number of qubits.
- `p`: the weight of the first channel, a finite number with no unit.
- `q`: the weight of the second channel, in the same form.

**Result:** the diamond distance, with no unit. It is 0 when `d` is 1.

**It fails when:** `d` is outside 1 to 16; or `p` or `q` is not finite.

**Method:** the formula 2 times `|p - q|` times `(d^2 - 1)` over `d^2`.

## Telling two channels apart

### unitary_discrimination_from_phases

**In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.

**Inputs:**
- `prior`: the first guess for the first gate, a finite number from 0 to 1.
- `phases`: 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate.

**Result:** the best success probability, from 0 to 1. For equal gates, it is the larger of the prior and 1 minus the prior.

**It fails when:** `prior` is not finite or is outside 0 to 1; or `phases` is empty, has more than 16 values, or has a value that is not finite.

**Method:** a formula from the prior and the sine of half of the shortest arc that holds the phases.

### unitary_discrimination_qubit

**In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.

**Inputs:**
- `prior`: the first guess for the first gate, a finite number from 0 to 1.
- `u`: the first gate, 4 complex numbers (a 2 by 2 matrix, row by row), unitary within 2^-12 per entry.
- `v`: the second gate, in the same form.

**Result:** the best success probability, from 0 to 1.

**It fails when:** `prior` is not finite or is outside 0 to 1; or `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12.

**Method:** the same formula as for phases, with the half gap of the two eigenvalues of the conjugate of `u` times `v`.

## Twirling and gate fidelity

### pauli_twirl

**In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.

**Inputs:**
- `n`: the number of qubits, 1 or 2.
- `j`: the Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers, where `d = 2^n`.
- `out`: room for at least `4^n` numbers.

**Result:** the probabilities in `out`, in the order I, X, Y, Z for each qubit. They have no unit. The function does not check that the channel is valid.

**It fails when:** `n` is not 1 or 2; `j` has the wrong length, a number that is not finite or is not Hermitian; or `out` is too short.

**Method:** projects the Choi matrix on each Pauli operation.

### average_gate_fidelity

**In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.

**Inputs:**
- `d`: the system size, a count from 1 to 4. It is the dimension, and not the number of qubits.
- `j`: the Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers.

**Result:** a number with no unit, up to 1. The function does not check that the channel is valid.

**It fails when:** `d` is outside 1 to 4; or `j` has the wrong length, a number that is not finite or is not Hermitian.

**Method:** finds the process fidelity from the diagonal terms of `j`, then uses `(d * F + 1) / (d + 1)`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
