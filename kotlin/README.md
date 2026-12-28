# diamond, for Kotlin

<!-- user-page -->

**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-diamond/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-diamond/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-diamond/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-diamond/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-diamond/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-diamond/blob/main/vb/README.md)

The package `com.ricemath.diamond.kotlin` gives a Kotlin program the diamond-norm distance between two quantum channels, and bounds on it. It works with systems of 16 levels or fewer.

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily.

The package is a thin layer over the Java package. It has named arguments, default arguments and results with field names. It does no calculation. It is for the desktop and server JVM, Java 22 or later. It is not for Android.

## Install

The package is not on a package index. Build it from the source folder. You need a Rust toolchain, a JDK 22 or later, and `kotlinc`.

```sh
git clone https://github.com/ricemath/ricemath-diamond
cd ricemath-diamond
cargo build --release -p ricemath-diamond-capi
mkdir -p out
javac --release 22 -d out java/src/main/java/com/ricemath/diamond/*.java
kotlinc -jvm-target 22 -d out -cp out kotlin/src/main/kotlin/com/ricemath/diamond/kotlin/*.kt
```

Run a program with `java --enable-native-access=ALL-UNNAMED -Dricemath.diamond.lib=$PWD/target/release/libricemath_diamond_capi.so`. Put `out` and the file `kotlin-stdlib.jar` of your Kotlin install on the class path. Set `ricemath.diamond.lib` to the full path of the C library file. On macOS the file ends in `.dylib`. On Windows the file is `ricemath_diamond_capi.dll`.

## Quick start

This program finds the trace norm of a matrix with the numbers 3 and -4 on its diagonal. A complex matrix is one array of pairs re, im, row by row.

```kotlin
import com.ricemath.diamond.kotlin.Diamond
import com.ricemath.diamond.kotlin.DiamondException

fun main() {
    val a = doubleArrayOf(3.0, 0.0, 0.0, 0.0, 0.0, 0.0, -4.0, 0.0)
    println("%.6f".format(java.util.Locale.ROOT, Diamond.traceNorm(d = 2, a = a)))
    try {
        Diamond.traceNorm(d = 17, a = DoubleArray(2))
    } catch (e: DiamondException) {
        println("${e.kind} ${e.field}")
    }
}
```

```text
7.000000
INVALID_INPUT d
```

## How to read an error

A call that the C library rejects throws `DiamondException`. It is an unchecked exception. `kind` is an `ErrorKind`: `INVALID_INPUT` (a bad argument), `NO_VALUE` (the input is valid but the calculation gives no value), `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. `field` names the argument and `reason` says why. The process goes on after an error.

## How to read a result with a standard deviation

No call of this library gives a standard deviation or a note. Each call gives the number, or a pair of bounds, and nothing else.

## Number types

Each function has a form for `Double` and a form for `Float`. A function with a pair of bounds returns `Bounds` with the fields `lower` and `upper`. `hermitianEigen` returns `Eigen` with the fields `values` and `vectors`. A count of copies is a `Long` from 0 to 4294967295. The default of `prior` is 0.5.

The library has no `bulk` call and no `batch` call now.

## Functions not called in this way

Every function of the C library has a Kotlin call, except these two. The kind of an error is `ErrorKind` and no status code reaches your program.

- `rm_diamond_error_kind`: the kind is read into `ErrorKind`.
- `rm_diamond_error_kind_name`: the name of the kind is the name of the `ErrorKind` value.

`Diamond.version()` gives the version of the C library.

## Table of functions

The `Float` form and the `Double` form share a line. Each function has the same inputs and result in both forms.

| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `pauliDiagonalDiamond` | `n` (qubits), `c` (real numbers, no unit) | one number, no unit |
| `pauliChannelDiamond` | `n` (qubits), `p`, `q` (probabilities, no unit) | one number, no unit |
| `qubitPtmDiamond` | `a`, `b` (real numbers, no unit) | one number, no unit |
| `depolarizingDiamond` | `d`, `p`, `q` (probabilities, no unit) | one number, no unit |
| `unitaryDiamondFromPhases` | `phases` (radians) | one number, 0 to 2, no unit |
| `unitaryDiamondQubit` | `u`, `v` (qubit unitaries, no unit) | one number, 0 to 2, no unit |
| `unitaryDiscriminationFromPhases` | `prior` (0 to 1, default 0.5), `phases` (radians) | probability, 0 to 1, no unit |
| `unitaryDiscriminationQubit` | `prior` (0 to 1, default 0.5), `u`, `v` (qubit unitaries) | probability, 0 to 1, no unit |
| `hermitianEigenvalues` | `d` (count, 1 to 16), `a` (Hermitian matrix, complex pairs) | `d` real numbers, in the unit of `a` |
| `hermitianEigen` | `d`, `a` as above | `Eigen`: `values` in the unit of `a`, `vectors` (complex matrix, no unit) |
| `psdSqrt` | `d`, `a` (positive semidefinite matrix) | complex matrix, in the square root of the unit of `a` |
| `traceNorm` | `d`, `a` (Hermitian matrix) | one number, 0 or more, in the unit of `a` |
| `operatorNorm` | `d`, `a` (Hermitian matrix) | one number, 0 or more, in the unit of `a` |
| `helstromSuccess` | `d`, `prior` (0 to 1, no unit, default 0.5), `rho`, `sigma` (states, no unit) | probability, 0 to 1, no unit |
| `choiFromKraus` | `dIn`, `dOut` (counts), `kraus` (complex matrices, no unit) | Choi matrix, complex, no unit |
| `choiOfUnitary` | `d`, `u` (unitary matrix, no unit) | Choi matrix, complex, no unit |
| `choiOutputTrace` | `dIn`, `dOut`, `j` (Choi matrix, no unit) | complex matrix, no unit |
| `diamondBounds` | `dIn`, `dOut`, `j` (Choi matrix, no unit) | `Bounds`: `lower` and `upper`, no unit |
| `diamondDistanceBounds` | `dIn`, `dOut`, `j1`, `j2` (Choi matrices, no unit) | `Bounds`: `lower` and `upper`, no unit |
| `diamondLowerAt` | `dIn`, `dOut`, `j`, `sigma` (Choi matrix and state, no unit) | one number, no unit |
| `diamondLowerProduct` | `dIn`, `dOut`, `j`, `ket` (Choi matrix and vector, no unit) | one number, no unit |
| `pauliTwirl` | `n` (qubits), `j` (Choi matrix, no unit) | Choi matrix, complex, no unit |
| `averageGateFidelity` | `d`, `j` (Choi matrix, no unit) | one number, 0 to 1, no unit |
| `schattenNorm` | `d`, `a` (matrix), `p` (order, 1 or more) | one number, 0 or more, in the unit of `a` |
| `stateFidelity` | `d`, `rho`, `sigma` (states, no unit) | one number, 0 to 1, no unit |
| `weylChannelDiamond` | `d`, `p`, `q` (probabilities, no unit) | one number, no unit |
| `dephasingDiamond` | `d`, `p`, `q` (probabilities, no unit) | one number, no unit |
| `weylChannelChoi` | `d`, `p` (probabilities, no unit) | Choi matrix, complex, no unit |
| `pauliTransferMatrix` | `n` (qubits), `j` (Choi matrix, no unit) | real matrix, no unit |
| `processFidelity` | `d`, `j` (Choi matrix, no unit) | one number, 0 to 1, no unit |
| `unitarity` | `n` (qubits), `j` (Choi matrix, no unit) | one number, no unit |
| `unitaryDiamondCopiesFromPhases` | `phases` (radians), `copies` (`Long`, 0 to 4294967295) | one number, no unit |
| `unitaryDiscriminationCopiesFromPhases` | `prior` (default 0.5), `phases` (radians), `copies` (`Long`) | probability, 0 to 1, no unit |
| `copiesForPerfectDiscrimination` | `phases` (radians) | a count of copies (`Long`) |
| `pauliChannelDiscrimination` | `prior` (default 0.5), `n` (qubits), `p`, `q` (probabilities) | probability, 0 to 1, no unit |
| `depolarizingDiscrimination` | `prior` (default 0.5), `d`, `p`, `q` (probabilities) | probability, 0 to 1, no unit |
| `qubitPtmDiscrimination` | `prior` (default 0.5), `a`, `b` (real numbers, no unit) | probability, 0 to 1, no unit |

## Functions

### hermitianEigenvalues

**Kotlin call:** `Diamond.hermitianEigenvalues(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### hermitianEigen

**Kotlin call:** `Diamond.hermitianEigen(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### psdSqrt

**Kotlin call:** `Diamond.psdSqrt(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### traceNorm

**Kotlin call:** `Diamond.traceNorm(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### operatorNorm

**Kotlin call:** `Diamond.operatorNorm(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### helstromSuccess

**Kotlin call:** `Diamond.helstromSuccess(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### choiFromKraus

**Kotlin call:** `Diamond.choiFromKraus(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### choiOfUnitary

**Kotlin call:** `Diamond.choiOfUnitary(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### choiOutputTrace

**Kotlin call:** `Diamond.choiOutputTrace(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### diamondBounds

**Kotlin call:** `Diamond.diamondBounds(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### diamondDistanceBounds

**Kotlin call:** `Diamond.diamondDistanceBounds(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### diamondLowerAt

**Kotlin call:** `Diamond.diamondLowerAt(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### diamondLowerProduct

**Kotlin call:** `Diamond.diamondLowerProduct(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### unitaryDiamondFromPhases

**Kotlin call:** `Diamond.unitaryDiamondFromPhases(...)`, with `DoubleArray` or with `FloatArray` arguments.

**In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.

**More detail:** Let `W = U^dagger V` be the gate ratio. Its eigenvalues lie on the [unit circle](https://en.wikipedia.org/wiki/Unit_circle), at the angles you give. Find the shortest arc `a` of the circle that holds all of them. When `a` is below a half turn, the distance is `2 sin(a / 2)`; else it is 2, the largest value. The order of the phases and a common shift do not change the result. The function reduces each phase modulo a full turn in the float type, so large phases lose digits, and `f64` is safer than `f32`.

**How it fits:** [unitary_diamond_qubit](#unitary_diamond_qubit) gives the same distance from two qubit matrices. [unitary_discrimination_from_phases](#unitary_discrimination_from_phases) turns the same arc into a success probability. For channels that are not unitary, use [diamond_distance_bounds](#diamond_distance_bounds).

**Inputs:**
- `phases`: 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate. Their order and a common shift do not matter.

**Result:** the diamond distance, a number from 0 to 2, with no unit.

**It fails when:** `phases` is empty, has more than 16 values, or has a value that is not finite.

**Method:** finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

**Sources:** [method](../methods/unitary.md#unitary_diamond_from_phases); Watrous (not read). Open gap: the cited work was not read, so there is no locator.

### unitaryDiamondQubit

**Kotlin call:** `Diamond.unitaryDiamondQubit(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### pauliDiagonalDiamond

**Kotlin call:** `Diamond.pauliDiagonalDiamond(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### pauliChannelDiamond

**Kotlin call:** `Diamond.pauliChannelDiamond(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### qubitPtmDiamond

**Kotlin call:** `Diamond.qubitPtmDiamond(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### depolarizingDiamond

**Kotlin call:** `Diamond.depolarizingDiamond(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### unitaryDiscriminationFromPhases

**Kotlin call:** `Diamond.unitaryDiscriminationFromPhases(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### unitaryDiscriminationQubit

**Kotlin call:** `Diamond.unitaryDiscriminationQubit(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### pauliTwirl

**Kotlin call:** `Diamond.pauliTwirl(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### averageGateFidelity

**Kotlin call:** `Diamond.averageGateFidelity(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

## Release notes

- 0.1.2: the first Kotlin package, a layer over the Java package. Every function of the C library, in `Double` and `Float` form.

## Help

The code is at https://github.com/ricemath/ricemath-diamond/tree/main/kotlin . Report a problem there.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.
The package `com.ricemath.diamond.kotlin` gives a Kotlin program the diamond-norm distance between two quantum channels, and bounds on it. It works with systems of 16 levels or fewer.

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily.

The package is a thin layer over the Java package. It has named arguments, default arguments and results with field names. It does no calculation. It is for the desktop and server JVM, Java 22 or later. It is not for Android.

## Install

The package is not on a package index. Build it from the source folder. You need a Rust toolchain, a JDK 22 or later, and `kotlinc`.

```sh
git clone https://github.com/ricemath/ricemath-diamond
cd ricemath-diamond
cargo build --release -p ricemath-diamond-capi
mkdir -p out
javac --release 22 -d out java/src/main/java/com/ricemath/diamond/*.java
kotlinc -jvm-target 22 -d out -cp out kotlin/src/main/kotlin/com/ricemath/diamond/kotlin/*.kt
```

Run a program with `java --enable-native-access=ALL-UNNAMED -Dricemath.diamond.lib=$PWD/target/release/libricemath_diamond_capi.so`. Put `out` and the file `kotlin-stdlib.jar` of your Kotlin install on the class path. Set `ricemath.diamond.lib` to the full path of the C library file. On macOS the file ends in `.dylib`. On Windows the file is `ricemath_diamond_capi.dll`.

## Quick start

This program finds the trace norm of a matrix with the numbers 3 and -4 on its diagonal. A complex matrix is one array of pairs re, im, row by row.

```kotlin
import com.ricemath.diamond.kotlin.Diamond
import com.ricemath.diamond.kotlin.DiamondException

fun main() {
    val a = doubleArrayOf(3.0, 0.0, 0.0, 0.0, 0.0, 0.0, -4.0, 0.0)
    println("%.6f".format(java.util.Locale.ROOT, Diamond.traceNorm(d = 2, a = a)))
    try {
        Diamond.traceNorm(d = 17, a = DoubleArray(2))
    } catch (e: DiamondException) {
        println("${e.kind} ${e.field}")
    }
}
```

```text
7.000000
INVALID_INPUT d
```

## How to read an error

A call that the C library rejects throws `DiamondException`. It is an unchecked exception. `kind` is an `ErrorKind`: `INVALID_INPUT` (a bad argument), `NO_VALUE` (the input is valid but the calculation gives no value), `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. `field` names the argument and `reason` says why. The process goes on after an error.

## How to read a result with a standard deviation

No call of this library gives a standard deviation or a note. Each call gives the number, or a pair of bounds, and nothing else.

## Number types

Each function has a form for `Double` and a form for `Float`. A function with a pair of bounds returns `Bounds` with the fields `lower` and `upper`. `hermitianEigen` returns `Eigen` with the fields `values` and `vectors`. A count of copies is a `Long` from 0 to 4294967295. The default of `prior` is 0.5.

The library has no `bulk` call and no `batch` call now.

## Functions not called in this way

Every function of the C library has a Kotlin call, except these two. The kind of an error is `ErrorKind` and no status code reaches your program.

- `rm_diamond_error_kind`: the kind is read into `ErrorKind`.
- `rm_diamond_error_kind_name`: the name of the kind is the name of the `ErrorKind` value.

`Diamond.version()` gives the version of the C library.

## Table of functions

The `Float` form and the `Double` form share a line. Each function has the same inputs and result in both forms.

| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `pauliDiagonalDiamond` | `n` (qubits), `c` (real numbers, no unit) | one number, no unit |
| `pauliChannelDiamond` | `n` (qubits), `p`, `q` (probabilities, no unit) | one number, no unit |
| `qubitPtmDiamond` | `a`, `b` (real numbers, no unit) | one number, no unit |
| `depolarizingDiamond` | `d`, `p`, `q` (probabilities, no unit) | one number, no unit |
| `unitaryDiamondFromPhases` | `phases` (radians) | one number, 0 to 2, no unit |
| `unitaryDiamondQubit` | `u`, `v` (qubit unitaries, no unit) | one number, 0 to 2, no unit |
| `unitaryDiscriminationFromPhases` | `prior` (0 to 1, default 0.5), `phases` (radians) | probability, 0 to 1, no unit |
| `unitaryDiscriminationQubit` | `prior` (0 to 1, default 0.5), `u`, `v` (qubit unitaries) | probability, 0 to 1, no unit |
| `hermitianEigenvalues` | `d` (count, 1 to 16), `a` (Hermitian matrix, complex pairs) | `d` real numbers, in the unit of `a` |
| `hermitianEigen` | `d`, `a` as above | `Eigen`: `values` in the unit of `a`, `vectors` (complex matrix, no unit) |
| `psdSqrt` | `d`, `a` (positive semidefinite matrix) | complex matrix, in the square root of the unit of `a` |
| `traceNorm` | `d`, `a` (Hermitian matrix) | one number, 0 or more, in the unit of `a` |
| `operatorNorm` | `d`, `a` (Hermitian matrix) | one number, 0 or more, in the unit of `a` |
| `helstromSuccess` | `d`, `prior` (0 to 1, no unit, default 0.5), `rho`, `sigma` (states, no unit) | probability, 0 to 1, no unit |
| `choiFromKraus` | `dIn`, `dOut` (counts), `kraus` (complex matrices, no unit) | Choi matrix, complex, no unit |
| `choiOfUnitary` | `d`, `u` (unitary matrix, no unit) | Choi matrix, complex, no unit |
| `choiOutputTrace` | `dIn`, `dOut`, `j` (Choi matrix, no unit) | complex matrix, no unit |
| `diamondBounds` | `dIn`, `dOut`, `j` (Choi matrix, no unit) | `Bounds`: `lower` and `upper`, no unit |
| `diamondDistanceBounds` | `dIn`, `dOut`, `j1`, `j2` (Choi matrices, no unit) | `Bounds`: `lower` and `upper`, no unit |
| `diamondLowerAt` | `dIn`, `dOut`, `j`, `sigma` (Choi matrix and state, no unit) | one number, no unit |
| `diamondLowerProduct` | `dIn`, `dOut`, `j`, `ket` (Choi matrix and vector, no unit) | one number, no unit |
| `pauliTwirl` | `n` (qubits), `j` (Choi matrix, no unit) | Choi matrix, complex, no unit |
| `averageGateFidelity` | `d`, `j` (Choi matrix, no unit) | one number, 0 to 1, no unit |
| `schattenNorm` | `d`, `a` (matrix), `p` (order, 1 or more) | one number, 0 or more, in the unit of `a` |
| `stateFidelity` | `d`, `rho`, `sigma` (states, no unit) | one number, 0 to 1, no unit |
| `weylChannelDiamond` | `d`, `p`, `q` (probabilities, no unit) | one number, no unit |
| `dephasingDiamond` | `d`, `p`, `q` (probabilities, no unit) | one number, no unit |
| `weylChannelChoi` | `d`, `p` (probabilities, no unit) | Choi matrix, complex, no unit |
| `pauliTransferMatrix` | `n` (qubits), `j` (Choi matrix, no unit) | real matrix, no unit |
| `processFidelity` | `d`, `j` (Choi matrix, no unit) | one number, 0 to 1, no unit |
| `unitarity` | `n` (qubits), `j` (Choi matrix, no unit) | one number, no unit |
| `unitaryDiamondCopiesFromPhases` | `phases` (radians), `copies` (`Long`, 0 to 4294967295) | one number, no unit |
| `unitaryDiscriminationCopiesFromPhases` | `prior` (default 0.5), `phases` (radians), `copies` (`Long`) | probability, 0 to 1, no unit |
| `copiesForPerfectDiscrimination` | `phases` (radians) | a count of copies (`Long`) |
| `pauliChannelDiscrimination` | `prior` (default 0.5), `n` (qubits), `p`, `q` (probabilities) | probability, 0 to 1, no unit |
| `depolarizingDiscrimination` | `prior` (default 0.5), `d`, `p`, `q` (probabilities) | probability, 0 to 1, no unit |
| `qubitPtmDiscrimination` | `prior` (default 0.5), `a`, `b` (real numbers, no unit) | probability, 0 to 1, no unit |

## Functions

### hermitianEigenvalues

**Kotlin call:** `Diamond.hermitianEigenvalues(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### hermitianEigen

**Kotlin call:** `Diamond.hermitianEigen(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### psdSqrt

**Kotlin call:** `Diamond.psdSqrt(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### traceNorm

**Kotlin call:** `Diamond.traceNorm(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### operatorNorm

**Kotlin call:** `Diamond.operatorNorm(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### helstromSuccess

**Kotlin call:** `Diamond.helstromSuccess(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### choiFromKraus

**Kotlin call:** `Diamond.choiFromKraus(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### choiOfUnitary

**Kotlin call:** `Diamond.choiOfUnitary(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### choiOutputTrace

**Kotlin call:** `Diamond.choiOutputTrace(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### diamondBounds

**Kotlin call:** `Diamond.diamondBounds(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### diamondDistanceBounds

**Kotlin call:** `Diamond.diamondDistanceBounds(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### diamondLowerAt

**Kotlin call:** `Diamond.diamondLowerAt(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### diamondLowerProduct

**Kotlin call:** `Diamond.diamondLowerProduct(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### unitaryDiamondFromPhases

**Kotlin call:** `Diamond.unitaryDiamondFromPhases(...)`, with `DoubleArray` or with `FloatArray` arguments.

**In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.

**More detail:** Let `W = U^dagger V` be the gate ratio. Its eigenvalues lie on the [unit circle](https://en.wikipedia.org/wiki/Unit_circle), at the angles you give. Find the shortest arc `a` of the circle that holds all of them. When `a` is below a half turn, the distance is `2 sin(a / 2)`; else it is 2, the largest value. The order of the phases and a common shift do not change the result. The function reduces each phase modulo a full turn in the float type, so large phases lose digits, and `f64` is safer than `f32`.

**How it fits:** [unitary_diamond_qubit](#unitary_diamond_qubit) gives the same distance from two qubit matrices. [unitary_discrimination_from_phases](#unitary_discrimination_from_phases) turns the same arc into a success probability. For channels that are not unitary, use [diamond_distance_bounds](#diamond_distance_bounds).

**Inputs:**
- `phases`: 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate. Their order and a common shift do not matter.

**Result:** the diamond distance, a number from 0 to 2, with no unit.

**It fails when:** `phases` is empty, has more than 16 values, or has a value that is not finite.

**Method:** finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

**Sources:** [method](../methods/unitary.md#unitary_diamond_from_phases); Watrous (not read). Open gap: the cited work was not read, so there is no locator.

### unitaryDiamondQubit

**Kotlin call:** `Diamond.unitaryDiamondQubit(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### pauliDiagonalDiamond

**Kotlin call:** `Diamond.pauliDiagonalDiamond(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### pauliChannelDiamond

**Kotlin call:** `Diamond.pauliChannelDiamond(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### qubitPtmDiamond

**Kotlin call:** `Diamond.qubitPtmDiamond(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### depolarizingDiamond

**Kotlin call:** `Diamond.depolarizingDiamond(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### unitaryDiscriminationFromPhases

**Kotlin call:** `Diamond.unitaryDiscriminationFromPhases(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### unitaryDiscriminationQubit

**Kotlin call:** `Diamond.unitaryDiscriminationQubit(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### pauliTwirl

**Kotlin call:** `Diamond.pauliTwirl(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

### averageGateFidelity

**Kotlin call:** `Diamond.averageGateFidelity(...)`, with `DoubleArray` or with `FloatArray` arguments.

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

## Release notes

- 0.1.2: the first Kotlin package, a layer over the Java package. Every function of the C library, in `Double` and `Float` form.

## Help

The code is at https://github.com/ricemath/ricemath-diamond/tree/main/kotlin . Report a problem there.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->


**Sources:** [method](../methods/twirl.md#average_gate_fidelity); Nielsen et al. (not read). Open gap: the cited work was not read, so there is no locator.

## Release notes

- 0.1.2: the first Kotlin package, a layer over the Java package. Every function of the C library, in `Double` and `Float` form.

## Help

The code is at https://github.com/ricemath/ricemath-diamond/tree/main/kotlin . Report a problem there.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.
