# ricemath-diamond

**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-diamond/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-diamond/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-diamond/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-diamond/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-diamond/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-diamond/blob/main/vb/README.md)

The R page, [r/README.md](https://github.com/ricemath/ricemath-diamond/blob/main/r/README.md), lists every function below with its R call, inputs, units and errors.

## In plain words

This library measures how different two quantum machines are (more exactly, two [quantum channels](https://en.wikipedia.org/wiki/Quantum_channel)). It also tells you your best chance to guess which of the two you hold.

**What you can do with it:**
- Find how far apart two perfect one-[qubit](https://en.wikipedia.org/wiki/Qubit) [gates](https://en.wikipedia.org/wiki/Quantum_logic_gate) are with [unitary_diamond_qubit](#unitary_diamond_qubit). For bigger gates, use [unitary_diamond_from_phases](#unitary_diamond_from_phases).
- Compare two noise models of the [Pauli](https://en.wikipedia.org/wiki/Pauli_matrices) kind or of the [depolarizing](https://en.wikipedia.org/wiki/Quantum_depolarizing_channel) kind with [pauli_channel_diamond](#pauli_channel_diamond), [qubit_ptm_diamond](#qubit_ptm_diamond) or [depolarizing_diamond](#depolarizing_diamond).
- Put the distance of any two channels between a lower and an upper limit. Build the [Choi matrices](https://en.wikipedia.org/wiki/Channel-state_duality) with [choi_from_kraus](#choi_from_kraus) or [choi_of_unitary](#choi_of_unitary), then call [diamond_distance_bounds](#diamond_distance_bounds).
- Get a quick, sure lower number for one input [state](https://en.wikipedia.org/wiki/Quantum_state) that you choose with [diamond_lower_at](#diamond_lower_at) or [diamond_lower_product](#diamond_lower_product).
- Find the best chance to guess which of two gates or two states you hold, given your first guess (the [prior](https://en.wikipedia.org/wiki/Prior_probability)), with [unitary_discrimination_qubit](#unitary_discrimination_qubit) or [helstrom_success](#helstrom_success).
- Sum up a noisy gate in one number (the average gate [fidelity](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states)), or in the chance of each Pauli error, with [average_gate_fidelity](#average_gate_fidelity) or [pauli_twirl](#pauli_twirl).
- Do the matrix work yourself: find [eigenvalues](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors) and eigenvectors, the [square root of a matrix](https://en.wikipedia.org/wiki/Square_root_of_a_matrix), and the [matrix norms](https://en.wikipedia.org/wiki/Matrix_norm), with [hermitian_eigenvalues](#hermitian_eigenvalues), [hermitian_eigen](#hermitian_eigen), [psd_sqrt](#psd_sqrt), [trace_norm](#trace_norm) and [operator_norm](#operator_norm).

**Who uses it:**
- A [quantum computer](https://en.wikipedia.org/wiki/Quantum_computing) engineer asks: "How far is my real gate from the perfect gate?"
- A researcher in [quantum error correction](https://en.wikipedia.org/wiki/Quantum_error_correction) compares two noise models and asks which one is worse.
- An experimenter plans a test to tell two devices apart and asks: "What is the best chance to be right?"
- A developer of control software for a small device needs a library that uses no memory allocation (<abbr title="the Rust mode that needs no operating system library">no_std</abbr>).

**Main topics:**
- [Quantum channel](https://en.wikipedia.org/wiki/Quantum_channel): a process that changes a quantum system. A gate, a noisy wire and a measurement error are channels.
- [Diamond norm](https://en.wikipedia.org/wiki/Diamond_norm): the standard size of the difference between two channels. It is 0 for equal channels, and the distance of two channels is at most 2.
- [Quantum state discrimination](https://en.wikipedia.org/wiki/Quantum_state_discrimination): the best chance to guess which of two known things you hold.
- [Choi matrix](https://en.wikipedia.org/wiki/Channel-state_duality): one matrix that holds a whole channel.
- [Pauli operations](https://en.wikipedia.org/wiki/Pauli_group): the four basic operations I, X, Y and Z. A Pauli channel applies them at random.
- [Quantum logic gate](https://en.wikipedia.org/wiki/Quantum_logic_gate): a perfect gate is a [unitary matrix](https://en.wikipedia.org/wiki/Unitary_matrix).
- [Jacobi eigenvalue algorithm](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm): the method that finds the [eigenvalues](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors) of a [Hermitian matrix](https://en.wikipedia.org/wiki/Hermitian_matrix) in this library.
- [Fidelity](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states): a score from 0 to 1 of how close two things are. The library gives it for a gate against "do nothing".

**A small example.** A T gate and the identity gate have the <abbr title="the angles of the eigenvalues of the gate ratio, as points on a circle">eigenphases</abbr> 0 and pi / 4 (in [radians](https://en.wikipedia.org/wiki/Radian)). The call `unitary_diamond_from_phases(&[0.0, core::f64::consts::FRAC_PI_4])` gives 0.7653668647301796, which is 2 sin(pi / 8). Two gates whose ratio has the eigenphases 0 and pi, such as the identity and a Pauli Z gate, give the largest distance, 2:

```rust
use ricemath_diamond::unitary_diamond_from_phases;
let distance = unitary_diamond_from_phases(&[0.0_f64, core::f64::consts::PI]).unwrap();
assert_eq!(distance, 2.0);
```

![A circle with two points and the arc between them; the straight line between the points is the distance](../images/diamond-phase-arc.svg)

The drawing shows how [unitary_diamond_from_phases](#unitary_diamond_from_phases) works. The library has no memory allocation, and its only dependency is the small math library `libm`. You can use it from several languages.

## COBOL

COBOL calls the C library with `CALL STATIC`, so every function here is there under its C name, such as `rm_diamond_schatten_norm`. The page [cobol/README.md](https://github.com/ricemath/ricemath-diamond/blob/main/cobol/README.md) shows each call. These functions are new on that page: `schatten_norm`, `state_fidelity`, `weyl_channel_diamond`, `weyl_channel_choi`, `dephasing_diamond`, `pauli_transfer_matrix`, `process_fidelity`, `unitarity`, `unitary_diamond_copies_from_phases`, `unitary_discrimination_copies_from_phases`, `copies_for_perfect_discrimination`, `pauli_channel_discrimination`, `depolarizing_discrimination` and `qubit_ptm_discrimination`. Angles are in radians and a distance is from 0 to 2. A bad input gives the status `RM-DIAMOND-INVALID-INPUT` and the name of the argument in `RM-DETAIL-FIELD`. Example: `rm_diamond_depolarizing_diamond` with `d` = 17 gives that status, the argument `d` and the reason `must be in 1 ..= MAX_DIM`.

## Words to know

- **[Quantum system](https://en.wikipedia.org/wiki/Quantum_mechanics):** a small object, such as one atom, that follows quantum rules. This library works with systems of 16 levels or fewer.
- **[Qubit](https://en.wikipedia.org/wiki/Qubit):** a quantum system with two levels. It is the quantum form of a [bit](https://en.wikipedia.org/wiki/Bit).
- **[Dimension](https://en.wikipedia.org/wiki/Dimension):** the number of levels of a system. A qubit has dimension 2. The library calls it `d`. The largest allowed size is `MAX_DIM`, which is 16.
- **[Channel](https://en.wikipedia.org/wiki/Quantum_channel):** a process that changes a quantum system. A gate, a noisy wire and a measurement error are channels.
- **[Unitary](https://en.wikipedia.org/wiki/Unitary_matrix):** a perfect, noise-free change of a system. A unitary is a square table of complex numbers.
- **[Complex number](https://en.wikipedia.org/wiki/Complex_number):** a number with two parts, a real part and an imaginary part. The library type is `Complex`.
- **[Matrix](https://en.wikipedia.org/wiki/Matrix_%28mathematics%29):** a square table of numbers. The library stores a matrix row by row in one flat list (["row-major"](https://en.wikipedia.org/wiki/Row-_and_column-major_order)).
- **[Hermitian matrix](https://en.wikipedia.org/wiki/Hermitian_matrix):** a matrix that equals its own mirror image with the imaginary signs flipped. Its eigenvalues are real numbers.
- **[Eigenvalue](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors):** one of the special numbers that belong to a matrix. A matrix of size `d` has `d` of them.
- **<abbr title="the angle of an eigenvalue of a unitary; every such eigenvalue has size 1 and lies on a circle">Eigenphase</abbr>:** the angle, in [radians](https://en.wikipedia.org/wiki/Radian), of an eigenvalue of a unitary. A radian is an angle unit. A half turn is about 3.14159 radians.
- **[Trace](https://en.wikipedia.org/wiki/Trace_%28linear_algebra%29):** the sum of the numbers on the diagonal of a matrix.
- **[Choi matrix](https://en.wikipedia.org/wiki/Channel-state_duality):** one matrix that holds all of a channel. This library uses the form with no scaling: the trace of the Choi matrix of a channel equals the input dimension.
- **[Kraus operators](https://en.wikipedia.org/wiki/Quantum_operation):** a list of small matrices that together describe a channel.
- **<abbr title="a channel that applies one of the four Pauli operations at random, each with its own probability">Pauli channel</abbr>:** a channel that applies one of the four [Pauli operations](https://en.wikipedia.org/wiki/Pauli_matrices) (I, X, Y, Z) at random. Each operation has a probability. The list order is I, X, Y, Z.
- **[Depolarizing channel](https://en.wikipedia.org/wiki/Quantum_depolarizing_channel):** a channel that, with some weight, replaces the system with a fully mixed one.
- **[Diamond norm](https://en.wikipedia.org/wiki/Diamond_norm):** the standard size of the difference between two channels. A value of 0 means equal channels. A value of 2 means channels that a test can always tell apart.
- **[Prior](https://en.wikipedia.org/wiki/Prior_probability):** your first guess, as a number from 0 to 1, of the chance that the first machine is the one you hold.
- **<abbr title="the chance that your best guess names the right machine">Success probability</abbr>:** the best chance to name the right machine. It is a number from 0 to 1.
- **[Lower bound and upper bound](https://en.wikipedia.org/wiki/Upper_and_lower_bounds):** a number that the true answer cannot go below, and a number that it cannot go above.
- **[Trace norm](https://en.wikipedia.org/wiki/Trace_distance):** the sum of the absolute values of the eigenvalues of a Hermitian matrix. The [operator norm](https://en.wikipedia.org/wiki/Operator_norm) is the largest absolute eigenvalue.
- **[Positive semidefinite](https://en.wikipedia.org/wiki/Definite_matrix):** a Hermitian matrix with no negative eigenvalue. Every quantum state is one.
- **[State (density matrix)](https://en.wikipedia.org/wiki/Density_matrix):** a Hermitian matrix with no negative eigenvalue and trace 1. It describes the state of a quantum system.
- **[Partial trace](https://en.wikipedia.org/wiki/Partial_trace):** a sum over one part of a bigger system. It leaves a matrix for the other part.
- **<abbr title="average a channel over random Pauli operations; what is left is a Pauli channel">Twirl</abbr>:** a step that turns a channel into a Pauli channel with the same average error.
- **Error:** the library gives an `Error` and no result when an input is bad (`InvalidInput`) or when a calculation does not finish (`NoValue`).

## How the parts fit together

![Seven rows that go from what you hold, through the functions to call, to what you get](../images/diamond-function-map.svg)

- **Two perfect gates.** The gates are unitary. Use [unitary_diamond_qubit](#unitary_diamond_qubit) for two qubit matrices. Use [unitary_diamond_from_phases](#unitary_diamond_from_phases) for any size, when you hold the eigenphases of the gate ratio. These give the exact distance. Use [unitary_discrimination_qubit](#unitary_discrimination_qubit) or [unitary_discrimination_from_phases](#unitary_discrimination_from_phases) when you also have a prior and want the best chance to guess.
- **Pauli noise.** The distance is exact. Choose the function by the form of your data: [pauli_channel_diamond](#pauli_channel_diamond) for probabilities, [pauli_diagonal_diamond](#pauli_diagonal_diamond) for weights that may be negative, [qubit_ptm_diamond](#qubit_ptm_diamond) for three transfer-matrix diagonal numbers, and [depolarizing_diamond](#depolarizing_diamond) for one depolarizing weight.
- **Any other channel.** Make the Choi matrix first, with [choi_from_kraus](#choi_from_kraus) or [choi_of_unitary](#choi_of_unitary). Check the trace with [choi_output_trace](#choi_output_trace) if you like. Then call [diamond_distance_bounds](#diamond_distance_bounds) for two channels, or [diamond_bounds](#diamond_bounds) for one map. If the gap between the two limits is too wide, raise the lower limit with [diamond_lower_at](#diamond_lower_at) or [diamond_lower_product](#diamond_lower_product).
- **Summary numbers from a Choi matrix.** [pauli_twirl](#pauli_twirl) gives Pauli error probabilities. Pass them to [pauli_channel_diamond](#pauli_channel_diamond) to compare twirled channels. [average_gate_fidelity](#average_gate_fidelity) gives one number for a gate.
- **Two states.** Use [helstrom_success](#helstrom_success) for the best chance to guess which state you hold.
- **Matrix tools.** The bound, norm and square-root functions share one eigenvalue solver. Call [hermitian_eigenvalues](#hermitian_eigenvalues), [hermitian_eigen](#hermitian_eigen), [psd_sqrt](#psd_sqrt), [trace_norm](#trace_norm) and [operator_norm](#operator_norm) yourself for your own matrices.
- **Use one instead of another.** Use an exact function when one fits. The bound functions work for every map, but they give two numbers and not one.

The crate has more functions in its modules, such as batch versions, versions with several gate copies and channels for dimension `d`. They are in the Rust documentation, and this page shows the 23 that sit at the crate root.

For a function named `name`, the plain call takes `f64`; `name_f32` takes `f32` and rounds each input one time. `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. A ratio call returns an exact `Fraction` when its list gives an exact formula; otherwise it converts inputs once and returns the plain function’s `f64` result. An integer that `f64` cannot hold, such as `9_007_199_254_740_993_i64`, is an error. For example, `depolarizing_diamond(2, 0.0_f64, 1.0)` returns `2.0`, and its ratio form with `0_i64` and `1_i64` also returns `2.0`. The complete list is in `docs/number-forms.tsv`.

## Eigenvalues and norms

### hermitian_eigenvalues

**In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"

**More detail:** An [eigenvalue](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors) of a matrix `A` is a number `x` for which some direction `v` obeys `A v = x v`. A Hermitian matrix has only real eigenvalues, so you can sort them. The function uses the cyclic complex [Jacobi method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm). It turns the matrix with many small rotations until the numbers off the diagonal are almost zero, and then it reads the eigenvalues from the diagonal. It stops after at most 64 sweeps, and it gives the error `NoValue` when the sweeps do not settle. After the input check, only the lower triangle and the real diagonal count.

**How it fits:** Call [hermitian_eigen](#hermitian_eigen) when you also need the directions. Call [psd_sqrt](#psd_sqrt) for a matrix square root. [trace_norm](#trace_norm) and [operator_norm](#operator_norm) run the same solver and give one number.

**Inputs:**
- `d`: the matrix size, a count from 1 to 16.
- `a`: the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian. Its unit is your unit.
- `values`: room for the result, at least `d` numbers.

**Result:** the eigenvalues in `values`, in rising order, in the unit of `a`.

**It fails when:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` is too short; or the calculation does not finish.

**Method:** Jacobi rotations on the lower triangle of the matrix.

**Sources:** [method](../methods/eigen.md#hermitian_eigenvalues); Golub et al. (not read). Open gap: the cited work was not read, so there is no locator.

### hermitian_eigen

**In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.

**More detail:** Each eigenvalue has an eigenvector: a direction that the matrix only stretches. For a Hermitian matrix these directions are at right angles, and the matrix equals the vectors times the eigenvalues times the vectors turned back (an [eigendecomposition](https://en.wikipedia.org/wiki/Eigendecomposition_of_a_matrix)). Column `k` of `vectors` goes with `values[k]`. The function uses the [Jacobi method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm) and collects the rotations in the vectors. A direction can carry a phase factor, and directions of equal eigenvalues are not unique. So compare the residual `A v - x v`, and not single entries.

**How it fits:** Use [hermitian_eigenvalues](#hermitian_eigenvalues) when you do not need the vectors. [psd_sqrt](#psd_sqrt) uses the eigenvalues and vectors to build a matrix root.

**Inputs:**
- `d`: the matrix size, a count from 1 to 16.
- `a`: the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian.
- `values`: room for at least `d` numbers.
- `vectors`: room for at least `d * d` complex numbers.

**Result:** the eigenvalues in `values`, in rising order. Column `k` of `vectors` is the direction for `values[k]`. The directions have length 1 and are at right angles.

**It fails when:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` or `vectors` is too short; or the calculation does not finish.

**Method:** Jacobi rotations on the lower triangle of the matrix, with the rotations collected for the vectors.

**Sources:** [method](../methods/eigen.md#hermitian_eigen); Golub et al. (not read). Open gap: the cited work was not read, so there is no locator.

### psd_sqrt

**In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.

**More detail:** A [positive semidefinite](https://en.wikipedia.org/wiki/Definite_matrix) matrix is a Hermitian matrix with no negative eigenvalue. It has one [square root](https://en.wikipedia.org/wiki/Square_root_of_a_matrix) `R` that is also positive semidefinite, with `R R = a`. The function finds the eigenvalues and directions of `a`, takes the square root of each eigenvalue, and rebuilds the matrix. Eigenvalues up to `8 d eps max|x|` in size count as zero, where `eps` is the machine epsilon of the float type. An eigenvalue below the negative of that limit is an error. The `f32` limit is larger than the `f64` limit, so use `f64` when small positive eigenvalues must stay.

**How it fits:** [hermitian_eigen](#hermitian_eigen) gives the full spectrum of the same matrix. [diamond_lower_at](#diamond_lower_at) uses the same eigenvalue limit for the root of its input state.

**Inputs:**
- `d`: the matrix size, a count from 1 to 16.
- `a`: the matrix, `d * d` complex numbers, row by row. Hermitian, with no eigenvalue below a small negative limit. Its unit is your unit.
- `out`: room for at least `d * d` complex numbers.

**Result:** the root matrix in `out`. Its unit is the square root of the unit of `a`. Very small eigenvalues count as zero.

**It fails when:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `out` is too short; an eigenvalue is clearly negative; or the calculation does not finish.

**Method:** takes the eigenvalues and directions, then roots each eigenvalue and rebuilds the matrix.

**Sources:** [method](../methods/eigen.md#psd_sqrt); Golub et al. (not read).

### trace_norm

**In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.

**More detail:** The trace norm of a Hermitian matrix is the sum of `|x|` over its eigenvalues `x`. It is not the trace: the trace adds the eigenvalues with their signs, and the trace norm does not. For two states `rho` and `sigma`, the trace norm of `rho - sigma` tells how far apart they are. The [trace distance](https://en.wikipedia.org/wiki/Trace_distance) is half of it. The function finds the eigenvalues with the Jacobi method and adds their absolute values. It accepts a matrix that is Hermitian within `64 eps` times its largest part.

**How it fits:** [operator_norm](#operator_norm) takes the largest absolute eigenvalue and not the sum. [helstrom_success](#helstrom_success) applies this norm to a weighted difference of two states. [diamond_bounds](#diamond_bounds) uses it for its lower limit.

**Inputs:**
- `d`: the matrix size, a count from 1 to 16.
- `a`: the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian.

**Result:** one number, 0 or more, in the unit of `a`.

**It fails when:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish.

**Method:** sums the absolute values of the eigenvalues.

**Sources:** [method](../methods/norms.md#trace_norm).

### operator_norm

**In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.

**More detail:** The [operator norm](https://en.wikipedia.org/wiki/Operator_norm) of a Hermitian matrix is the largest `|x|` over its eigenvalues `x`. It is the largest factor by which the matrix can stretch a vector of length 1. It is not the largest signed eigenvalue: the eigenvalues -5 and 3 give 5. The function finds the eigenvalues with the Jacobi method and takes the largest absolute value. The result has the unit of `a`.

**How it fits:** [trace_norm](#trace_norm) adds the absolute eigenvalues instead. [hermitian_eigenvalues](#hermitian_eigenvalues) gives the signed list.

**Inputs:**
- `d`: the matrix size, a count from 1 to 16.
- `a`: the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian.

**Result:** one number, 0 or more, in the unit of `a`.

**It fails when:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish.

**Method:** takes the largest absolute value of the eigenvalues.

**Sources:** [method](../methods/norms.md#operator_norm).

### helstrom_success

**In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.

**More detail:** You hold either the state `rho` with chance `w` (the prior), or the state `sigma` with chance `1 - w`. The best measurement names the right state with the chance `(1 + t) / 2`, where `t` is the trace norm of `w rho - (1 - w) sigma`. This is the Helstrom formula of [quantum state discrimination](https://en.wikipedia.org/wiki/Quantum_state_discrimination). The code limits the result to 1. Equal states give the larger of `w` and `1 - w`, as the best guess. The function checks only the shape and the Hermitian form of the inputs, so you must give real states: trace 1 and no negative eigenvalue.

**How it fits:** It calls the same norm as [trace_norm](#trace_norm). To tell two perfect gates apart, use [unitary_discrimination_qubit](#unitary_discrimination_qubit) or [unitary_discrimination_from_phases](#unitary_discrimination_from_phases).

**Inputs:**
- `d`: the state size, a count from 1 to 16.
- `prior`: the first guess for the first state, from 0 to 1.
- `rho`: the first state, `d * d` complex numbers, Hermitian, row by row.
- `sigma`: the second state, in the same form.

**Result:** the best success probability, a number from 0 to 1. Only the shape of the inputs is checked. You must give states with trace 1 and no negative eigenvalue.

**It fails when:** `d` is outside 1 to 16; `prior` is not finite or is outside 0 to 1; `rho` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish.

**Method:** the Helstrom formula, one half of 1 plus the trace norm of the weighted difference of the states, with a limit of 1.

**Sources:** [method](../methods/norms.md#helstrom_success); Helstrom (not read). Open gap: the cited work was not read, so there is no locator.

## Choi matrices

### choi_from_kraus

**In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.

**More detail:** A channel can be written with [Kraus operators](https://en.wikipedia.org/wiki/Quantum_operation) `K_m`: a state `rho` becomes the sum of `K_m rho K_m^dagger`. The [Choi matrix](https://en.wikipedia.org/wiki/Channel-state_duality) holds the whole channel in one matrix, `J = sum of |i><j| x Phi(|i><j|)`. Here it has no scaling, and the input index comes first: the entry for input `i` and output `a` has the index `i d_out + a`. Each Kraus block has `d_out` rows and `d_in` columns. The result has `(d_in d_out)^2` entries.

**How it fits:** Use [choi_of_unitary](#choi_of_unitary) for a single unitary. [choi_output_trace](#choi_output_trace) checks that the channel keeps the trace. Pass the matrix to [diamond_bounds](#diamond_bounds), [pauli_twirl](#pauli_twirl) or [average_gate_fidelity](#average_gate_fidelity).

**Inputs:**
- `d_in`: the input size, a count from 1 to 16.
- `d_out`: the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16.
- `kraus`: one or more blocks, each of `d_out` rows and `d_in` columns, row by row, as complex numbers that are finite.
- `out`: room for at least `(d_in * d_out)^2` complex numbers.

**Result:** the Choi matrix in `out`, with no scaling. The function does not check that the channel keeps the trace.

**It fails when:** `d_in` or `d_out` is out of range, or the product is more than 16; `kraus` is empty, has a length that is not a whole number of blocks, or has a number that is not finite; or `out` is too short.

**Method:** adds, for each Kraus block, the product of the block entries with the conjugate entries.

**Sources:** [method](../methods/choi.md#choi_from_kraus); Watrous (not read).

### choi_of_unitary

**In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.

**More detail:** A perfect gate `u` changes a state `X` into `u X u^dagger`. This is the case of one Kraus operator, `u`. The [Choi matrix](https://en.wikipedia.org/wiki/Channel-state_duality) has the entry `u[a][i]` times the conjugate of `u[b][j]` at row `i d + a` and column `j d + b`. It has no scaling, so its trace is `d`. The function accepts `u` when every entry of `u` times its conjugate transpose, less the identity, is within `2^-12`.

**How it fits:** Use [choi_from_kraus](#choi_from_kraus) for a channel with several Kraus operators. Pass the result to [diamond_distance_bounds](#diamond_distance_bounds), [average_gate_fidelity](#average_gate_fidelity) or [pauli_twirl](#pauli_twirl). For two qubit gates, [unitary_diamond_qubit](#unitary_diamond_qubit) gives the exact distance with no Choi matrix.

**Inputs:**
- `d`: the gate size, a count from 1 to 16, with `d * d` at most 16.
- `u`: the unitary, `d * d` complex numbers, row by row, all finite. Each entry of `u` times its conjugate transpose, less the identity, must be within 2^-12 (about 0.000244).
- `out`: room for at least `d^4` complex numbers.

**Result:** the Choi matrix in `out`, with no scaling. Its trace is `d`.

**It fails when:** `d` is out of range, or `d * d` is more than 16; `u` has the wrong length, has a number that is not finite or is not unitary; or `out` is too short.

**Method:** the Kraus form with one block, `u`.

**Sources:** [method](../methods/choi.md#choi_of_unitary); Watrous (not read).

### choi_output_trace

**In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.

**More detail:** The [partial trace](https://en.wikipedia.org/wiki/Partial_trace) sums out one part of a bigger matrix. Here it sums out the output part of the Choi matrix `J`. A channel keeps the trace of every state exactly when this sum is the identity matrix, for a `J` with no scaling. So the function is a test of trace preservation. The entries need not be Hermitian. A Choi matrix that is scaled to trace 1 gives the identity divided by `d_in`, and not the identity.

**How it fits:** Make the Choi matrix first with [choi_from_kraus](#choi_from_kraus) or [choi_of_unitary](#choi_of_unitary).

**Inputs:**
- `d_in`: the input size, a count from 1 to 16.
- `d_out`: the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16.
- `j`: the Choi matrix, `(d_in * d_out)^2` complex numbers that are finite, row by row.
- `out`: room for at least `d_in * d_in` complex numbers.

**Result:** a `d_in` by `d_in` matrix in `out`. It is the identity for a Choi matrix with no scaling of a channel that keeps the trace.

**It fails when:** `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length or a number that is not finite; or `out` is too short.

**Method:** adds the entries of `j` that have the same output index.

**Sources:** [method](../methods/choi.md#choi_output_trace); Watrous (not read).

## Bounds on the diamond norm

### diamond_bounds

**In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.

**More detail:** The [diamond norm](https://en.wikipedia.org/wiki/Diamond_norm) of a map is the largest trace norm of its output when the map acts on a part of a bigger, entangled input. In general its exact value needs a [semidefinite program](https://en.wikipedia.org/wiki/Semidefinite_programming), and this library has no such solver. From the Choi matrix `J`, the function gives two numbers. The lower limit is the trace norm of `J` divided by `d_in`. The upper limit is the largest eigenvalue of the partial trace over the output of `|J|` (`J` with each eigenvalue made positive), and never below the lower limit. When the two numbers meet, they are the norm, as for every Pauli-diagonal map and every map with `d_in = 1`.

**How it fits:** Use [diamond_distance_bounds](#diamond_distance_bounds) to compare two channels. Use [diamond_lower_at](#diamond_lower_at) or [diamond_lower_product](#diamond_lower_product) to raise the lower limit for an input that you choose. For Pauli maps, [pauli_diagonal_diamond](#pauli_diagonal_diamond) gives the value directly.

![A number line with the lower limit, the true diamond norm and the upper limit; for a Pauli-diagonal map the limits meet](../images/diamond-bounds-line.svg)

**Inputs:**
- `d_in`: the input size, a count from 1 to 16.
- `d_out`: the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16.
- `j`: the Choi matrix with no scaling, `(d_in * d_out)^2` complex numbers, Hermitian, row by row.

**Result:** a `DiamondBounds` value with a `lower` and an `upper` number, with no unit. The two numbers can differ.

**It fails when:** `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish.

**Method:** the lower limit is the trace norm of `j` over `d_in`; the upper limit is the largest eigenvalue of the output trace of the absolute value of `j`, and never below the lower limit.

**Sources:** [method](../methods/bounds.md#diamond_bounds); Watrous (not read). Open gap: the cited work was not read, so there is no locator.

### diamond_distance_bounds

**In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.

**More detail:** For two channels, the [diamond norm](https://en.wikipedia.org/wiki/Diamond_norm) of their difference tells how well a test can tell them apart. The true distance of two channels is between 0 and 2. The function subtracts the two Choi matrices, `J = J1 - J2`, and gives the bounds of [diamond_bounds](#diamond_bounds) for `J`. Equal inputs give 0 and 0. The function does not check that the inputs are real channels. A gap between the limits is not an exact distance.

**How it fits:** Build the matrices with [choi_from_kraus](#choi_from_kraus) or [choi_of_unitary](#choi_of_unitary). For two qubit gates, [unitary_diamond_qubit](#unitary_diamond_qubit) gives the exact value. If the gap is too wide, [diamond_lower_at](#diamond_lower_at) can raise the lower limit.

**Inputs:**
- `d_in`: the input size, a count from 1 to 16.
- `d_out`: the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16.
- `j1`: the first Choi matrix with no scaling, Hermitian, `(d_in * d_out)^2` complex numbers.
- `j2`: the second Choi matrix, in the same form.

**Result:** a `DiamondBounds` value with a `lower` and an `upper` number, with no unit. Equal inputs give 0 and 0.

**It fails when:** `d_in` or `d_out` is out of range, or the product is more than 16; `j1` or `j2` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish.

**Method:** the bounds of `diamond_bounds` for the difference `j1 - j2`.

**Sources:** [method](../methods/bounds.md#diamond_distance_bounds); Watrous (not read). Open gap: the cited work was not read, so there is no locator.

### diamond_lower_at

**In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.

**More detail:** A test input of a channel can be entangled with a spare reference system, and the state `sigma` of the input part fixes it. The function applies the channel difference to the input that `sigma` fixes, and it gives the trace norm of the result. This number cannot be above the [diamond norm](https://en.wikipedia.org/wiki/Diamond_norm) for any `sigma`, and the best `sigma` gives the norm exactly. With `sigma = I / d_in`, it is the lower limit of [diamond_bounds](#diamond_bounds). The trace of `sigma` must be 1 within `2^-12`, and eigenvalues up to `8 d_in eps max|x|` in size count as zero.

**How it fits:** For a pure input with no reference system, use [diamond_lower_product](#diamond_lower_product). Use [diamond_bounds](#diamond_bounds) when you do not want to choose an input. [psd_sqrt](#psd_sqrt) uses the same eigenvalue limit.

**Inputs:**
- `d_in`: the input size, a count from 1 to 16.
- `d_out`: the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16.
- `j`: the Hermitian Choi matrix of the difference, `(d_in * d_out)^2` complex numbers.
- `sigma`: the input state, `d_in * d_in` complex numbers, Hermitian, with trace 1 within 2^-12 and no negative eigenvalue.

**Result:** one number with no unit. It is a lower limit; it can be below the true value.

**It fails when:** a size is out of range; `j` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; the trace of `sigma` is not 1 within 2^-12; `sigma` has a clearly negative eigenvalue; or the calculation does not finish.

**Method:** takes the trace norm of the output of `j` with the square root of `sigma` on both sides of the input part.

**Sources:** [method](../methods/witness.md#diamond_lower_at); Watrous (not read). Open gap: the cited work was not read, so there is no locator.

### diamond_lower_product

**In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.

**More detail:** The input here is a pure state `phi`, given by its amplitudes, with no reference system. The channel acts on it, and the function gives the trace norm of the output. The output matrix has the entries `sum over i, k of phi_i times conj(phi_k) times J[(i d_out + a), (k d_out + b)]`. Any such number is a lower limit of the [diamond norm](https://en.wikipedia.org/wiki/Diamond_norm). The best product input need not reach the norm, because an entangled input can do better. The squared length of `ket` must be 1 within `2^-12`.

**How it fits:** Use [diamond_lower_at](#diamond_lower_at) when the input may be entangled with a reference system. Use [diamond_bounds](#diamond_bounds) for limits with no chosen input.

**Inputs:**
- `d_in`: the input size, a count from 1 to 16.
- `d_out`: the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16.
- `j`: the Hermitian Choi matrix of the difference, `(d_in * d_out)^2` complex numbers.
- `ket`: `d_in` complex amplitudes, finite, with squared length 1 within 2^-12.

**Result:** one number with no unit. It is a lower limit; it can be below the true value.

**It fails when:** a size is out of range; `j` has the wrong length, a number that is not finite or is not Hermitian; `ket` has the wrong length, a number that is not finite or a squared length that is not 1 within 2^-12; or the calculation does not finish.

**Method:** forms the output matrix for the input `ket` and takes its trace norm.

**Sources:** [method](../methods/witness.md#diamond_lower_product); Watrous (not read). Open gap: the cited work was not read, so there is no locator.

## Exact distances

### unitary_diamond_from_phases

**In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.

**More detail:** Let `W = U^dagger V` be the gate ratio. Its eigenvalues lie on the [unit circle](https://en.wikipedia.org/wiki/Unit_circle), at the angles you give. Find the shortest arc `a` of the circle that holds all of them. When `a` is below a half turn, the distance is `2 sin(a / 2)`; else it is 2, the largest value. The order of the phases and a common shift do not change the result. The function reduces each phase modulo a full turn in the float type, so large phases lose digits, and `f64` is safer than `f32`.

**How it fits:** [unitary_diamond_qubit](#unitary_diamond_qubit) gives the same distance from two qubit matrices. [unitary_discrimination_from_phases](#unitary_discrimination_from_phases) turns the same arc into a success probability. For channels that are not unitary, use [diamond_distance_bounds](#diamond_distance_bounds).

**Inputs:**
- `phases`: 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate. Their order and a common shift do not matter.

**Result:** the diamond distance, a number from 0 to 2, with no unit.

**It fails when:** `phases` is empty, has more than 16 values, or has a value that is not finite.

**Method:** finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

**Sources:** [method](../methods/unitary.md#unitary_diamond_from_phases); Watrous (not read). Open gap: the cited work was not read, so there is no locator.

### unitary_diamond_qubit

**In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.

**More detail:** For one qubit, `W = U^dagger V` has two eigenvalues. The distance is the gap between them, `|x1 - x2|`, and it is at most 2. The function reads the gap from the entries `w` of `W`: it is the square root of `|(w00 - w11)^2 + 4 w01 w10|`. This form stays accurate when `u` and `v` are almost equal. The form with the trace and determinant loses half of the digits there. A global phase of `u` or `v` does not change the result.

**How it fits:** [unitary_diamond_from_phases](#unitary_diamond_from_phases) gives the same value from the eigenphases, and it also works for larger gates. [unitary_discrimination_qubit](#unitary_discrimination_qubit) gives a success probability with a prior.

**Inputs:**
- `u`: the first gate, 4 complex numbers (a 2 by 2 matrix, row by row), finite and unitary within 2^-12 per entry.
- `v`: the second gate, in the same form.

**Result:** the diamond distance, a number from 0 to 2, with no unit. A global phase does not change it.

**It fails when:** `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. The function checks `u` first.

**Method:** forms `W`, the conjugate transpose of `u` times `v`, and uses the gap of its two eigenvalues, with a stable formula.

**Sources:** [method](../methods/unitary.md#unitary_diamond_qubit); Watrous (not read). Open gap: the cited work was not read, so there is no locator.

### pauli_diagonal_diamond

**In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.

**More detail:** The [Pauli strings](https://en.wikipedia.org/wiki/Pauli_group) are the `4^n` products of I, X, Y and Z over `n` qubits. A map of the form `X -> sum of c_P P X P^dagger` with one weight `c_P` for each string is Pauli-diagonal. Its diamond norm is exactly the sum of `|c_P|`, because the two limits of [diamond_bounds](#diamond_bounds) meet. The weights may be negative, as for the difference of two channels. The result is the full norm, with no factor of one half.

**How it fits:** [pauli_channel_diamond](#pauli_channel_diamond) does the same for two lists of probabilities. [diamond_bounds](#diamond_bounds) handles maps of any form.

**Inputs:**
- `n`: the number of qubits, a count from 1 to 4.
- `c`: `4^n` finite weights, with no unit, in the order I, X, Y, Z for each qubit (the first qubit is the most significant). The weights can be negative.

**Result:** the sum of the absolute values of the weights, with no unit.

**It fails when:** `n` is outside 1 to 4; or `c` has a length other than `4^n` or a number that is not finite.

**Method:** sums the absolute values of the weights.

**Sources:** [method](../methods/pauli.md#pauli_diagonal_diamond); Watrous (not read). Open gap: the cited work was not read, so there is no locator.

### pauli_channel_diamond

**In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.

**More detail:** A Pauli channel applies the Pauli string `P` with the probability `p_P`. Two such channels differ by a Pauli-diagonal map with the weights `p_P - q_P`. So their distance is the sum of `|p_P - q_P|`. The lists use base-4 order, one digit for each qubit with I, X, Y, Z as 0, 1, 2, 3, and the first qubit is the most significant. The function does not check that the probabilities add to 1.

**How it fits:** Use [pauli_diagonal_diamond](#pauli_diagonal_diamond) for signed weights and [qubit_ptm_diamond](#qubit_ptm_diamond) for transfer diagonals. [pauli_twirl](#pauli_twirl) makes the probabilities from a Choi matrix. For two depolarizing channels, [depolarizing_diamond](#depolarizing_diamond) is simpler.

**Inputs:**
- `n`: the number of qubits, a count from 1 to 4.
- `p`: `4^n` probabilities of the first channel, each from 0 to 1, in the order I, X, Y, Z for each qubit.
- `q`: the probabilities of the second channel, in the same form.

**Result:** the diamond distance, with no unit. It is the sum of `|p - q|` over all entries. The sums of `p` and `q` are not checked.

**It fails when:** `n` is outside 1 to 4; or `p` or `q` has a length other than `4^n`, a number that is not finite, or a number outside 0 to 1.

**Method:** sums the absolute differences of the probabilities.

**Sources:** [method](../methods/pauli.md#pauli_channel_diamond); Watrous (not read). Open gap: the cited work was not read, so there is no locator.

### qubit_ptm_diamond

**In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.

**More detail:** The <abbr title="a table that shows how a channel changes the Pauli operations X, Y and Z">Pauli transfer matrix</abbr> of a qubit Pauli channel is diagonal, with the entries `(1, lx, ly, lz)`. The function turns each diagonal into four probabilities. For example, `p_I = (1 + lx + ly + lz) / 4` and `p_X = (1 + lx - ly - lz) / 4`. Then it sums the absolute differences of the two channels, as [pauli_channel_diamond](#pauli_channel_diamond) does. The function does not check that the probabilities are valid.

**How it fits:** [pauli_channel_diamond](#pauli_channel_diamond) takes the four probabilities directly. [depolarizing_diamond](#depolarizing_diamond) covers uniform mixing in any supported dimension.

**Inputs:**
- `a`: three finite numbers for the X, Y and Z entries of the first channel, with no unit. The identity entry is always 1.
- `b`: three numbers for the second channel, in the same form.

**Result:** the diamond distance, with no unit. The function does not check that the channels are physical.

**It fails when:** `a` or `b` has a length other than 3 or a number that is not finite. The function checks `a` first.

**Method:** turns each channel into four Pauli probabilities and sums their absolute differences.

**Sources:** [method](../methods/pauli.md#qubit_ptm_diamond); Watrous (not read). Open gap: the cited work was not read, so there is no locator.

### depolarizing_diamond

**In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.

**More detail:** The [depolarizing channel](https://en.wikipedia.org/wiki/Quantum_depolarizing_channel) maps a state `rho` to `(1 - p) rho + p Tr(rho) I / d`. So it mixes the state with the fully mixed state `I / d`, by the weight `p`. The distance of two of them is `2 |p - q| (d^2 - 1) / d^2`. For `d = 2`, `p = 0` and `q = 0.1`, this is 0.15. The weights may be any finite numbers, and the function does not check that they are physical. `d = 1` gives 0.

**How it fits:** [qubit_ptm_diamond](#qubit_ptm_diamond) and [pauli_channel_diamond](#pauli_channel_diamond) handle other Pauli noise.

**Inputs:**
- `d`: the system size, a count from 1 to 16. It is the dimension, and not the number of qubits.
- `p`: the weight of the first channel, a finite number with no unit.
- `q`: the weight of the second channel, in the same form.

**Result:** the diamond distance, with no unit. It is 0 when `d` is 1.

**It fails when:** `d` is outside 1 to 16; or `p` or `q` is not finite.

**Method:** the formula 2 times `|p - q|` times `(d^2 - 1)` over `d^2`.

**Sources:** [method](../methods/pauli.md#depolarizing_diamond); Watrous (not read). Open gap: the cited work was not read, so there is no locator.

## Telling two channels apart

### unitary_discrimination_from_phases

**In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.

**More detail:** You hold the gate `U` with chance `w`, or the gate `V` with chance `1 - w`. The best chance to name the right one is `(1 + D) / 2`. Here `D` is the diamond norm of `w U - (1 - w) V`, as channels, and it equals the square root of `(1 - 2w)^2 + 4 w (1 - w) s^2`. The number `s` is `sin(a / 2)` for the shortest arc `a` that holds the phases, or 1 when `a` is a half turn or more. Equal gates give the larger of `w` and `1 - w`. This is [quantum state discrimination](https://en.wikipedia.org/wiki/Quantum_state_discrimination) for channels.

**How it fits:** [unitary_diamond_from_phases](#unitary_diamond_from_phases) gives the distance from the same arc. [unitary_discrimination_qubit](#unitary_discrimination_qubit) reads two qubit matrices. For two states, use [helstrom_success](#helstrom_success).

**Inputs:**
- `prior`: the first guess for the first gate, a finite number from 0 to 1.
- `phases`: 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate.

**Result:** the best success probability, from 0 to 1. For equal gates, it is the larger of the prior and 1 minus the prior.

**It fails when:** `prior` is not finite or is outside 0 to 1; or `phases` is empty, has more than 16 values, or has a value that is not finite.

**Method:** a formula from the prior and the sine of half of the shortest arc that holds the phases.

**Sources:** [method](../methods/discrim.md#unitary_discrimination_from_phases); Helstrom (not read). Open gap: the cited work was not read, so there is no locator.

### unitary_discrimination_qubit

**In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.

**More detail:** This is the same formula as for phases: `(1 + sqrt((1 - 2w)^2 + 4 w (1 - w) s^2)) / 2`, with the limit 1. Here `s` is half of the gap between the two eigenvalues of `U^dagger V`, and at most 1. A global phase does not change a channel. Equal gates give the larger of `w` and `1 - w`, also for the priors 0 and 1. The result is a probability, and not a diamond distance.

**How it fits:** [unitary_discrimination_from_phases](#unitary_discrimination_from_phases) takes eigenphases, and it also covers larger gates. [unitary_diamond_qubit](#unitary_diamond_qubit) gives the distance and not a probability.

**Inputs:**
- `prior`: the first guess for the first gate, a finite number from 0 to 1.
- `u`: the first gate, 4 complex numbers (a 2 by 2 matrix, row by row), unitary within 2^-12 per entry.
- `v`: the second gate, in the same form.

**Result:** the best success probability, from 0 to 1.

**It fails when:** `prior` is not finite or is outside 0 to 1; or `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12.

**Method:** the same formula as for phases, with the half gap of the two eigenvalues of the conjugate of `u` times `v`.

**Sources:** [method](../methods/discrim.md#unitary_discrimination_qubit); Helstrom (not read). Open gap: the cited work was not read, so there is no locator.

## Twirling and gate fidelity

### pauli_twirl

**In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.

**More detail:** To <abbr title="average a channel over random Pauli operations; what is left is a Pauli channel">twirl</abbr> a channel is to average it over the [Pauli group](https://en.wikipedia.org/wiki/Pauli_group). This keeps only the diagonal of the channel's Pauli transfer matrix. What is left is a Pauli channel with the same average error. Its probability for the string `P` is the matrix element of `J` between the vector of `P` and itself, divided by `d^2`, with `d = 2^n`. The function works for 1 or 2 qubits. It does not check that the channel is valid.

**How it fits:** Pass two such lists to [pauli_channel_diamond](#pauli_channel_diamond) to compare two twirled channels. [average_gate_fidelity](#average_gate_fidelity) gives one summary number instead. Build the Choi matrix with [choi_from_kraus](#choi_from_kraus) or [choi_of_unitary](#choi_of_unitary).

**Inputs:**
- `n`: the number of qubits, 1 or 2.
- `j`: the Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers, where `d = 2^n`.
- `out`: room for at least `4^n` numbers.

**Result:** the probabilities in `out`, in the order I, X, Y, Z for each qubit. They have no unit. The function does not check that the channel is valid.

**It fails when:** `n` is not 1 or 2; `j` has the wrong length, a number that is not finite or is not Hermitian; or `out` is too short.

**Method:** projects the Choi matrix on each Pauli operation.

**Sources:** [method](../methods/twirl.md#pauli_twirl); Nielsen et al. (not read). Open gap: the cited work was not read, so there is no locator.

### average_gate_fidelity

**In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.

**More detail:** The [fidelity](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states) of two states is 1 when they are equal. The average gate fidelity is this score for a channel against doing nothing, averaged over all pure input states. The function first finds the process fidelity `F`, the sum of the real parts of the entries `J[(i d + i), (k d + k)]`, divided by `d^2`. Then it gives `(d F + 1) / (d + 1)`. A channel with no error gives 1. Here `d` is the dimension and not the number of qubits, from 1 to 4, and the formula holds for a channel that keeps the trace.

**How it fits:** [pauli_twirl](#pauli_twirl) gives the chance of each Pauli error. [diamond_distance_bounds](#diamond_distance_bounds) bounds the worst-case distance of two channels. Build the Choi matrix with [choi_of_unitary](#choi_of_unitary) or [choi_from_kraus](#choi_from_kraus).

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


**Sources:** [method](../methods/twirl.md#average_gate_fidelity); Nielsen et al. (not read). Open gap: the cited work was not read, so there is no locator.