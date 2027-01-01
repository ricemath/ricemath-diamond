# pyrmathdiamond

**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-diamond/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-diamond/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-diamond/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-diamond/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-diamond/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-diamond/blob/main/vb/README.md)

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily. A large number means that a test can tell them apart almost every time. A quantum computer maker uses it to ask: "How far is my real gate from the perfect gate?" The library also tells you the best chance to guess which of two machines you hold. For example, a perfect "do nothing" gate and a gate that flips the system are far apart: the library gives the largest distance, 2. You can use the library from several languages. It needs no other library and no memory allocation.

## Install

```sh
pip install pyrmathdiamond
```

Then import the package:

```python
import pyrmathdiamond
```

- Python: CPython 3.11 or later.
- Linux: x86_64 and aarch64 (manylinux and musllinux).
- macOS: x86_64 and arm64.
- Windows: x86-64.

You do not need Rust. A wheel holds the compiled code and has no other dependency.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (see the list above) | Wheel (abi3, Python 3.11 or later) | On PyPI |
| Any other system that has Rust (for example FreeBSD, riscv64 or ppc64le) | Source package (`.tar.gz`) | Not on PyPI yet |
| Free-threaded Python 3.14t (Linux, macOS, Windows) | Wheel for free-threaded Python | Built by the release workflow; not on PyPI yet |
The [Python guide](https://github.com/ricemath/ricemath-diamond/blob/main/docs/python.md) has the build from source and the technical notes.
Read also the [install guide](https://github.com/ricemath/ricemath-diamond/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-diamond/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-diamond/blob/main/docs/python-notes.md).

## Quick start

This program compares the identity gate with a T gate. The phases are in radians. The prior probability of each gate is 0.5.

```python
import math

import pyrmathdiamond as diamond

phases = [0.0, math.pi / 4]
distance = diamond.unitary_diamond_from_phases(phases)
success = diamond.unitary_discrimination_from_phases(0.5, phases)
print(f"diamond distance: {distance:.12f}")
print(f"success probability: {success:.12f}")
```

Output:

```text
diamond distance: 0.765366864730
success probability: 0.691341716183
```

The distance is the full diamond norm of the difference. It has no factor of one half.

This program shows an error. A system size of 0 is not valid.

```python
import pyrmathdiamond as diamond

try:
    diamond.depolarizing_diamond(0, 0.1, 0.2)
except diamond.InvalidInputError as error:
    print(f"error name: {error.name}")
    print(f"reason: {error.reason}")
    print(f"position: {error.position}")
    print(isinstance(error, ValueError))
```

Output:

```text
error name: d
reason: must be in 1 ..= MAX_DIM
position: 0
True
```

## Functions

Each function below works on `float` (binary64). Add `_f32` to a name for the binary32 form.

Words to know:

- **Qubit:** a quantum system with two levels. A system with `d` levels has dimension `d`.
- **Channel:** a process that changes a quantum system, such as a gate or noise.
- **Unitary:** a perfect, noise-free gate. It is a square table of complex numbers.
- **Eigenvalue:** one of the special numbers of a matrix. A matrix of size `d` has `d` of them.
- **Eigenphase:** the angle, in radians, of an eigenvalue of a unitary. A half turn is about 3.14159 radians.
- **Choi matrix:** one matrix that holds a whole channel. Its trace equals the input dimension.
- **Kraus operators:** a list of small matrices that together describe a channel.
- **Pauli channel:** a channel that applies one of the four Pauli operations I, X, Y, Z at random.
- **Diamond norm:** the standard size of the difference between two channels. 0 means equal channels. 2 means channels that a test can always tell apart.
- **Prior:** your first guess, from 0 to 1, of the chance that the first channel is the one you hold.
- **Matrix:** a flat list in row-major order (row by row).

| Function | What it does |
| --- | --- |
| [`hermitian_eigenvalues`](#hermitian_eigenvalues) | Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. |
| [`hermitian_eigen`](#hermitian_eigen) | Finds the eigenvalues of a matrix and also the direction that goes with each one. |
| [`psd_sqrt`](#psd_sqrt) | Finds the square root of a matrix that has no negative eigenvalue. |
| [`trace_norm`](#trace_norm) | Gives the total size of a matrix: it adds the absolute values of all eigenvalues. |
| [`operator_norm`](#operator_norm) | Gives the largest size that a matrix can stretch anything by. |
| [`schatten_norm`](#schatten_norm) | Gives one size number for a matrix. |
| [`state_fidelity`](#state_fidelity) | Tells you how close two quantum states are. |
| [`helstrom_success`](#helstrom_success) | Tells you the best chance to name the right state when you hold one of two known states. |
| [`choi_from_kraus`](#choi_from_kraus) | Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. |
| [`choi_of_unitary`](#choi_of_unitary) | Gives the Choi matrix of one perfect gate. |
| [`choi_output_trace`](#choi_output_trace) | Sums out the output part of a Choi matrix. |
| [`weyl_channel_choi`](#weyl_channel_choi) | Builds the Choi matrix of a Weyl channel from its probabilities. |
| [`diamond_bounds`](#diamond_bounds) | Gives a lower and an upper limit for the diamond norm of one map. |
| [`diamond_distance_bounds`](#diamond_distance_bounds) | Gives a lower and an upper limit for how far apart two channels are. |
| [`diamond_lower_at`](#diamond_lower_at) | Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. |
| [`diamond_lower_product`](#diamond_lower_product) | Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. |
| [`unitary_diamond_from_phases`](#unitary_diamond_from_phases) | Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". |
| [`unitary_diamond_qubit`](#unitary_diamond_qubit) | Tells you how far apart two one-qubit gates are, from their matrices. |
| [`pauli_diagonal_diamond`](#pauli_diagonal_diamond) | Gives the exact diamond norm of a channel built from Pauli operations with weights. |
| [`pauli_channel_diamond`](#pauli_channel_diamond) | Tells you how far apart two Pauli channels are. |
| [`qubit_ptm_diamond`](#qubit_ptm_diamond) | Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. |
| [`depolarizing_diamond`](#depolarizing_diamond) | Tells you how far apart two depolarizing channels are. |
| [`weyl_channel_diamond`](#weyl_channel_diamond) | Tells you how far apart two Weyl channels are. |
| [`dephasing_diamond`](#dephasing_diamond) | Tells you how far apart two dephasing channels are. |
| [`unitary_discrimination_from_phases`](#unitary_discrimination_from_phases) | Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". |
| [`unitary_discrimination_qubit`](#unitary_discrimination_qubit) | Tells you the best chance to guess which of two one-qubit gates you hold. |
| [`pauli_channel_discrimination`](#pauli_channel_discrimination) | Tells you the best chance to guess which of two Pauli channels you hold. |
| [`depolarizing_discrimination`](#depolarizing_discrimination) | Tells you the best chance to guess which of two depolarizing channels you hold. |
| [`qubit_ptm_discrimination`](#qubit_ptm_discrimination) | Tells you the best chance to guess which of two one-qubit channels you hold, when you know the three diagonal entries of each channel. |
| [`unitary_diamond_copies_from_phases`](#unitary_diamond_copies_from_phases) | Tells you how far apart two perfect gates are when you may use the unknown gate several times side by side. |
| [`unitary_discrimination_copies_from_phases`](#unitary_discrimination_copies_from_phases) | Tells you the best chance to guess which of two perfect gates you hold when you may use the gate several times side by side. |
| [`copies_for_perfect_discrimination`](#copies_for_perfect_discrimination) | Tells you how many copies of an unknown perfect gate you need to tell it from another one with no error. |
| [`pauli_twirl`](#pauli_twirl) | Turns a channel into the Pauli channel that has the same average error. |
| [`pauli_transfer_matrix`](#pauli_transfer_matrix) | Gives the full table that tells how a channel changes each Pauli operation. |
| [`average_gate_fidelity`](#average_gate_fidelity) | Tells you how close a channel is to doing nothing, on average over all input states. |
| [`process_fidelity`](#process_fidelity) | Tells you how close a channel is to doing nothing, for the whole system and not for the average input. |
| [`unitarity`](#unitarity) | Tells you how close a channel is to a perfect gate. |

**Eigenvalues and norms**

Eigenvalues, matrix roots, norms and the best chance to tell two states apart.

### `hermitian_eigenvalues`

- **In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"
- **Call:** `hermitian_eigenvalues(d: int, a: Cs, values: OutReals) -> OutReals`. The `_f32` form is `hermitian_eigenvalues_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | count | The matrix size, a count from 1 to 16. | See the meaning. |
  | `a` | `Cs` | your unit | The matrix, `d * d` complex numbers, row by row. | All numbers are finite. The matrix must be Hermitian. Its unit is your unit. |
  | `values` | `OutReals` | your unit | A writable list that the function fills and returns. | At least the result, at least `d` numbers entries. |

- **Result:** type `OutReals`. The eigenvalues in `values`, in rising order, in the unit of `a`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` is too short. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
  - `NoValueError` (also an `ArithmeticError`): the numeric method gives no value. Cause: the iteration does not converge. What to correct: check the scale of the numbers in the input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  values = diamond.hermitian_eigenvalues(2, [2, 1, 1, 2], [0.0] * 2)
  print([round(v, 6) for v in values])
  ```

  Output:

  ```text
  [1.0, 3.0]
  ```

- **Method:** Jacobi rotations on the lower triangle of the matrix.

### `hermitian_eigen`

- **In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.
- **Call:** `hermitian_eigen(d: int, a: Cs, values: OutReals, vectors: OutCs) -> tuple[OutReals, OutCs]`. The `_f32` form is `hermitian_eigen_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | count | The matrix size, a count from 1 to 16. | See the meaning. |
  | `a` | `Cs` | your unit | The matrix, `d * d` complex numbers, row by row. | All numbers are finite. The matrix must be Hermitian. |
  | `values` | `OutReals` | your unit | A writable list that the function fills and returns. | At least `d` numbers entries. |
  | `vectors` | `OutCs` | none | A writable list that the function fills and returns. | At least `d * d` complex numbers entries. |

- **Result:** type `tuple[OutReals, OutCs]`. The eigenvalues in `values`, in rising order. Column `k` of `vectors` is the direction for `values[k]`. The directions have length 1 and are at right angles. The result is a tuple: the list `values` (`float`), then the list `vectors` (`complex`).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` or `vectors` is too short. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
  - `NoValueError` (also an `ArithmeticError`): the numeric method gives no value. Cause: the iteration does not converge. What to correct: check the scale of the numbers in the input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  values, vectors = diamond.hermitian_eigen(2, [2, 0, 0, 3], [0.0] * 2, [0j] * 4)
  print([round(v, 6) for v in values])
  print([round(abs(z), 6) for z in vectors])
  ```

  Output:

  ```text
  [2.0, 3.0]
  [1.0, 0.0, 0.0, 1.0]
  ```

- **Method:** Jacobi rotations on the lower triangle of the matrix, with the rotations collected for the vectors.

### `psd_sqrt`

- **In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.
- **Call:** `psd_sqrt(d: int, a: Cs, out: OutCs) -> OutCs`. The `_f32` form is `psd_sqrt_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | count | The matrix size, a count from 1 to 16. | See the meaning. |
  | `a` | `Cs` | your unit | The matrix, `d * d` complex numbers, row by row. | Hermitian, with no eigenvalue below a small negative limit. Its unit is your unit. |
  | `out` | `OutCs` | same as the result | A writable list that the function fills and returns. | At least `d * d` complex numbers entries. |

- **Result:** type `OutCs`. The root matrix in `out`. Its unit is the square root of the unit of `a`. Very small eigenvalues count as zero.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `out` is too short; an eigenvalue is clearly negative. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
  - `NoValueError` (also an `ArithmeticError`): the numeric method gives no value. Cause: the iteration does not converge. What to correct: check the scale of the numbers in the input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  root = diamond.psd_sqrt(2, [4, 0, 0, 9], [0j] * 4)
  print([round(z.real, 6) for z in root])
  ```

  Output:

  ```text
  [2.0, 0.0, 0.0, 3.0]
  ```

- **Method:** Takes the eigenvalues and directions, then roots each eigenvalue and rebuilds the matrix.

### `trace_norm`

- **In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.
- **Call:** `trace_norm(d: int, a: Cs) -> float`. The `_f32` form is `trace_norm_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | count | The matrix size, a count from 1 to 16. | See the meaning. |
  | `a` | `Cs` | your unit | The matrix, `d * d` complex numbers, row by row. | All numbers are finite. The matrix must be Hermitian. |

- **Result:** type `float`. One number, 0 or more, in the unit of `a`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
  - `NoValueError` (also an `ArithmeticError`): the numeric method gives no value. Cause: the iteration does not converge. What to correct: check the scale of the numbers in the input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(diamond.trace_norm(2, [2, 0, 0, -3]))
  ```

  Output:

  ```text
  5.0
  ```

- **Method:** Sums the absolute values of the eigenvalues.

### `operator_norm`

- **In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.
- **Call:** `operator_norm(d: int, a: Cs) -> float`. The `_f32` form is `operator_norm_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | count | The matrix size, a count from 1 to 16. | See the meaning. |
  | `a` | `Cs` | your unit | The matrix, `d * d` complex numbers, row by row. | All numbers are finite. The matrix must be Hermitian. |

- **Result:** type `float`. One number, 0 or more, in the unit of `a`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
  - `NoValueError` (also an `ArithmeticError`): the numeric method gives no value. Cause: the iteration does not converge. What to correct: check the scale of the numbers in the input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(diamond.operator_norm(2, [2, 0, 0, -3]))
  ```

  Output:

  ```text
  3.0
  ```

- **Method:** Takes the largest absolute value of the eigenvalues.

### `schatten_norm`

- **In plain words:** Gives one size number for a matrix. It takes the absolute value of each eigenvalue, raises it to the power `p`, adds the results and takes the `p`-th root. Use it when you need a size between the trace norm (`p` = 1) and the operator norm (a large `p`).
- **Call:** `schatten_norm(d: int, a: Cs, p: float) -> float`. The `_f32` form is `schatten_norm_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | count | The matrix size, a count from 1 to 16. | See the meaning. |
  | `a` | `Cs` | your unit | The matrix, `d * d` complex numbers, row by row, all finite. | The matrix must be Hermitian. |
  | `p` | `float` | none | The power, a finite number, 1 or more, with no unit. | See the meaning. |

- **Result:** type `float`. One number, 0 or more, in the unit of `a`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `p` is not finite or is below 1. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
  - `NoValueError` (also an `ArithmeticError`): the numeric method gives no value. Cause: the iteration does not converge. What to correct: check the scale of the numbers in the input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(f"{diamond.schatten_norm(2, [2, 0, 0, -3], 2.0):.6f}")
  ```

  Output:

  ```text
  3.605551
  ```

- **Method:** The `p`-th root of the sum of the `p`-th powers of the absolute eigenvalues, scaled by the largest one so that no value overflows.

### `state_fidelity`

- **In plain words:** Tells you how close two quantum states are. The result is 1 for equal states and 0 for states that a test can always tell apart. This is the squared form of the fidelity.
- **Call:** `state_fidelity(d: int, rho: Cs, sigma: Cs) -> float`. The `_f32` form is `state_fidelity_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | count | The matrix size, a count from 1 to 16. | See the meaning. |
  | `rho` | `Cs` | none | The first state, `d * d` complex numbers, row by row. | The matrix is Hermitian, has no negative eigenvalue and has trace 1 within 2^-12. |
  | `sigma` | `Cs` | none | The second state, in the same form. | See the meaning. |

- **Result:** type `float`. One number from 0 to 1, with no unit. Rounding can move it a little outside this range.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d` is outside 1 to 16; `rho` or `sigma` has the wrong length, a number that is not finite, is not Hermitian, has a trace that is not 1, or has a clearly negative eigenvalue. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
  - `NoValueError` (also an `ArithmeticError`): the numeric method gives no value. Cause: the iteration does not converge. What to correct: check the scale of the numbers in the input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(f"{diamond.state_fidelity(2, [1, 0, 0, 0], [0.5, 0, 0, 0.5]):.6f}")
  ```

  Output:

  ```text
  0.500000
  ```

- **Method:** The square of the trace of the square root of `sqrt(rho) * sigma * sqrt(rho)`.

### `helstrom_success`

- **In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.
- **Call:** `helstrom_success(d: int, prior: float, rho: Cs, sigma: Cs) -> float`. The `_f32` form is `helstrom_success_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | count | The state size, a count from 1 to 16. | See the meaning. |
  | `prior` | `float` | none | The first guess for the first state, from 0 to 1. | See the meaning. |
  | `rho` | `Cs` | none | The first state, `d * d` complex numbers, Hermitian, row by row. | See the meaning. |
  | `sigma` | `Cs` | none | The second state, in the same form. | See the meaning. |

- **Result:** type `float`. The best success probability, a number from 0 to 1. Only the shape of the inputs is checked. You must give states with trace 1 and no negative eigenvalue.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d` is outside 1 to 16; `prior` is not finite or is outside 0 to 1; `rho` or `sigma` has the wrong length, a number that is not finite or is not Hermitian. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
  - `NoValueError` (also an `ArithmeticError`): the numeric method gives no value. Cause: the iteration does not converge. What to correct: check the scale of the numbers in the input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(f"{diamond.helstrom_success(2, 0.5, [1, 0, 0, 0], [0.5, 0, 0, 0.5]):.6f}")
  ```

  Output:

  ```text
  0.750000
  ```

- **Method:** The Helstrom formula, one half of 1 plus the trace norm of the weighted difference of the states, with a limit of 1.

**Choi matrices**

A Choi matrix holds a whole channel in one matrix.

### `choi_from_kraus`

- **In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.
- **Call:** `choi_from_kraus(d_in: int, d_out: int, kraus: Cs, out: OutCs) -> OutCs`. The `_f32` form is `choi_from_kraus_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d_in` | `int` | count | The input size, a count from 1 to 16. | See the meaning. |
  | `d_out` | `int` | count | The output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
  | `kraus` | `Cs` | none | One or more blocks, each of `d_out` rows and `d_in` columns, row by row, as complex numbers that are finite. | See the meaning. |
  | `out` | `OutCs` | same as the result | A writable list that the function fills and returns. | At least `(d_in * d_out)^2` complex numbers entries. |

- **Result:** type `OutCs`. The Choi matrix in `out`, with no scaling. The function does not check that the channel keeps the trace.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d_in` or `d_out` is out of range, or the product is more than 16; `kraus` is empty, has a length that is not a whole number of blocks, or has a number that is not finite; or `out` is too short. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import math

  import pyrmathdiamond as diamond

  kraus = [math.sqrt(0.9), 0, 0, math.sqrt(0.9), 0, math.sqrt(0.1), math.sqrt(0.1), 0]
  j = diamond.choi_from_kraus(2, 2, kraus, [0j] * 16)
  print(f"trace: {sum(j[i].real for i in range(0, 16, 5)):.6f}")
  ```

  Output:

  ```text
  trace: 2.000000
  ```

- **Method:** Adds, for each Kraus block, the product of the block entries with the conjugate entries.

### `choi_of_unitary`

- **In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.
- **Call:** `choi_of_unitary(d: int, u: Cs, out: OutCs) -> OutCs`. The `_f32` form is `choi_of_unitary_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | count | The gate size, a count from 1 to 16, with `d * d` at most 16. | See the meaning. |
  | `u` | `Cs` | none | The unitary, `d * d` complex numbers, row by row, all finite. | Each entry of `u` times its conjugate transpose, less the identity, must be within 2^-12 (about 0.000244). |
  | `out` | `OutCs` | same as the result | A writable list that the function fills and returns. | At least `d^4` complex numbers entries. |

- **Result:** type `OutCs`. The Choi matrix in `out`, with no scaling. Its trace is `d`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d` is out of range, or `d * d` is more than 16; `u` has the wrong length, has a number that is not finite or is not unitary; or `out` is too short. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  j = diamond.choi_of_unitary(2, [0, 1, 1, 0], [0j] * 16)
  print(f"trace: {sum(j[i].real for i in range(0, 16, 5)):.6f}")
  ```

  Output:

  ```text
  trace: 2.000000
  ```

- **Method:** The Kraus form with one block, `u`.

### `choi_output_trace`

- **In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.
- **Call:** `choi_output_trace(d_in: int, d_out: int, j: Cs, out: OutCs) -> OutCs`. The `_f32` form is `choi_output_trace_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d_in` | `int` | count | The input size, a count from 1 to 16. | See the meaning. |
  | `d_out` | `int` | count | The output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
  | `j` | `Cs` | none | The Choi matrix, `(d_in * d_out)^2` complex numbers that are finite, row by row. | See the meaning. |
  | `out` | `OutCs` | same as the result | A writable list that the function fills and returns. | At least `d_in * d_in` complex numbers entries. |

- **Result:** type `OutCs`. A `d_in` by `d_in` matrix in `out`. It is the identity for a Choi matrix with no scaling of a channel that keeps the trace.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length or a number that is not finite; or `out` is too short. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  j = diamond.choi_of_unitary(2, [0, 1, 1, 0], [0j] * 16)
  reduced = diamond.choi_output_trace(2, 2, j, [0j] * 4)
  print([z.real for z in reduced])
  ```

  Output:

  ```text
  [1.0, 0.0, 0.0, 1.0]
  ```

- **Method:** Adds the entries of `j` that have the same output index.

### `weyl_channel_choi`

- **In plain words:** Builds the Choi matrix of a Weyl channel from its probabilities. Use it to feed a Weyl channel to the functions that take a Choi matrix.
- **Call:** `weyl_channel_choi(d: int, p: Reals, out: OutCs) -> OutCs`. The `_f32` form is `weyl_channel_choi_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | count | The system size, a count from 1 to 4. | See the meaning. |
  | `p` | `Reals` | none | `d * d` probabilities, each from 0 to 1, at index `x * d + z`. | See the meaning. |
  | `out` | `OutCs` | same as the result | A writable list that the function fills and returns. | At least `d^4` complex numbers entries. |

- **Result:** type `OutCs`. The Choi matrix in `out`, with no scaling, row by row.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d` is outside 1 to 4; `p` has a length other than `d * d`, a number that is not finite or a number outside 0 to 1; or `out` is too short. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  j = diamond.weyl_channel_choi(2, [0.9, 0.1, 0, 0], [0j] * 16)
  print(f"trace: {sum(j[i].real for i in range(0, 16, 5)):.6f}")
  ```

  Output:

  ```text
  trace: 2.000000
  ```

- **Method:** Adds, for each probability, the Choi matrix of the shift-and-phase operation, with that weight.

**Bounds on the diamond norm**

Limits for the diamond norm of any channel.

### `diamond_bounds`

- **In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.
- **Call:** `diamond_bounds(d_in: int, d_out: int, j: Cs) -> DiamondBounds`. The `_f32` form is `diamond_bounds_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d_in` | `int` | count | The input size, a count from 1 to 16. | See the meaning. |
  | `d_out` | `int` | count | The output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
  | `j` | `Cs` | none | The Choi matrix with no scaling, `(d_in * d_out)^2` complex numbers, Hermitian, row by row. | See the meaning. |

- **Result:** type `DiamondBounds`. A `DiamondBounds` value with a `lower` and an `upper` number, with no unit. The two numbers can differ. The fields are `lower` and `upper`, both `float`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length, a number that is not finite or is not Hermitian. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
  - `NoValueError` (also an `ArithmeticError`): the numeric method gives no value. Cause: the iteration does not converge. What to correct: check the scale of the numbers in the input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  ji = diamond.choi_of_unitary(2, [1, 0, 0, 1], [0j] * 16)
  jx = diamond.choi_of_unitary(2, [0, 1, 1, 0], [0j] * 16)
  diff = [a - b for a, b in zip(ji, jx)]
  bounds = diamond.diamond_bounds(2, 2, diff)
  print(f"{bounds.lower:.6f} {bounds.upper:.6f}")
  ```

  Output:

  ```text
  2.000000 2.000000
  ```

- **Method:** The lower limit is the trace norm of `j` over `d_in`; the upper limit is the largest eigenvalue of the output trace of the absolute value of `j`, and never below the lower limit.

### `diamond_distance_bounds`

- **In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.
- **Call:** `diamond_distance_bounds(d_in: int, d_out: int, j1: Cs, j2: Cs) -> DiamondBounds`. The `_f32` form is `diamond_distance_bounds_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d_in` | `int` | count | The input size, a count from 1 to 16. | See the meaning. |
  | `d_out` | `int` | count | The output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
  | `j1` | `Cs` | none | The first Choi matrix with no scaling, Hermitian, `(d_in * d_out)^2` complex numbers. | See the meaning. |
  | `j2` | `Cs` | none | The second Choi matrix, in the same form. | See the meaning. |

- **Result:** type `DiamondBounds`. A `DiamondBounds` value with a `lower` and an `upper` number, with no unit. Equal inputs give 0 and 0. The fields are `lower` and `upper`, both `float`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d_in` or `d_out` is out of range, or the product is more than 16; `j1` or `j2` has the wrong length, a number that is not finite or is not Hermitian. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
  - `NoValueError` (also an `ArithmeticError`): the numeric method gives no value. Cause: the iteration does not converge. What to correct: check the scale of the numbers in the input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  ji = diamond.choi_of_unitary(2, [1, 0, 0, 1], [0j] * 16)
  jx = diamond.choi_of_unitary(2, [0, 1, 1, 0], [0j] * 16)
  diff = [a - b for a, b in zip(ji, jx)]
  bounds = diamond.diamond_distance_bounds(2, 2, ji, jx)
  print(f"{bounds.lower:.6f} {bounds.upper:.6f}")
  ```

  Output:

  ```text
  2.000000 2.000000
  ```

- **Method:** The bounds of `diamond_bounds` for the difference `j1 - j2`.

### `diamond_lower_at`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.
- **Call:** `diamond_lower_at(d_in: int, d_out: int, j: Cs, sigma: Cs) -> float`. The `_f32` form is `diamond_lower_at_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d_in` | `int` | count | The input size, a count from 1 to 16. | See the meaning. |
  | `d_out` | `int` | count | The output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
  | `j` | `Cs` | none | The Hermitian Choi matrix of the difference, `(d_in * d_out)^2` complex numbers. | See the meaning. |
  | `sigma` | `Cs` | none | The input state, `d_in * d_in` complex numbers, Hermitian, with trace 1 within 2^-12 and no negative eigenvalue. | See the meaning. |

- **Result:** type `float`. One number with no unit. It is a lower limit; it can be below the true value.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: a size is out of range; `j` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; the trace of `sigma` is not 1 within 2^-12; `sigma` has a clearly negative eigenvalue. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
  - `NoValueError` (also an `ArithmeticError`): the numeric method gives no value. Cause: the iteration does not converge. What to correct: check the scale of the numbers in the input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  ji = diamond.choi_of_unitary(2, [1, 0, 0, 1], [0j] * 16)
  jx = diamond.choi_of_unitary(2, [0, 1, 1, 0], [0j] * 16)
  diff = [a - b for a, b in zip(ji, jx)]
  print(f"{diamond.diamond_lower_at(2, 2, diff, [0.5, 0, 0, 0.5]):.6f}")
  ```

  Output:

  ```text
  2.000000
  ```

- **Method:** Takes the trace norm of the output of `j` with the square root of `sigma` on both sides of the input part.

### `diamond_lower_product`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.
- **Call:** `diamond_lower_product(d_in: int, d_out: int, j: Cs, ket: Cs) -> float`. The `_f32` form is `diamond_lower_product_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d_in` | `int` | count | The input size, a count from 1 to 16. | See the meaning. |
  | `d_out` | `int` | count | The output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
  | `j` | `Cs` | none | The Hermitian Choi matrix of the difference, `(d_in * d_out)^2` complex numbers. | See the meaning. |
  | `ket` | `Cs` | none | `d_in` complex amplitudes, finite, with squared length 1 within 2^-12. | See the meaning. |

- **Result:** type `float`. One number with no unit. It is a lower limit; it can be below the true value.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: a size is out of range; `j` has the wrong length, a number that is not finite or is not Hermitian; `ket` has the wrong length, a number that is not finite or a squared length that is not 1 within 2^-12. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
  - `NoValueError` (also an `ArithmeticError`): the numeric method gives no value. Cause: the iteration does not converge. What to correct: check the scale of the numbers in the input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  ji = diamond.choi_of_unitary(2, [1, 0, 0, 1], [0j] * 16)
  jx = diamond.choi_of_unitary(2, [0, 1, 1, 0], [0j] * 16)
  diff = [a - b for a, b in zip(ji, jx)]
  print(f"{diamond.diamond_lower_product(2, 2, diff, [1, 0]):.6f}")
  ```

  Output:

  ```text
  2.000000
  ```

- **Method:** Forms the output matrix for the input `ket` and takes its trace norm.

**Exact distances**

Diamond distances for channels with a known form.

### `unitary_diamond_from_phases`

- **In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.
- **Call:** `unitary_diamond_from_phases(phases: Reals) -> float`. The `_f32` form is `unitary_diamond_from_phases_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `phases` | `Reals` | radians | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate. | Their order and a common shift do not matter. |

- **Result:** type `float`. The diamond distance, a number from 0 to 2, with no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `phases` is empty, has more than 16 values, or has a value that is not finite. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import math

  import pyrmathdiamond as diamond

  print(f"{diamond.unitary_diamond_from_phases([0.0, math.pi / 4]):.6f}")
  ```

  Output:

  ```text
  0.765367
  ```

- **Method:** Finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

### `unitary_diamond_qubit`

- **In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.
- **Call:** `unitary_diamond_qubit(u: Cs, v: Cs) -> float`. The `_f32` form is `unitary_diamond_qubit_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Cs` | none | The first gate, 4 complex numbers (a 2 by 2 matrix, row by row), finite and unitary within 2^-12 per entry. | See the meaning. |
  | `v` | `Cs` | none | The second gate, in the same form. | See the meaning. |

- **Result:** type `float`. The diamond distance, a number from 0 to 2, with no unit. A global phase does not change it.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. The function checks `u` first. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import cmath
  import math

  import pyrmathdiamond as diamond

  t_gate = [1, 0, 0, cmath.exp(1j * math.pi / 4)]
  print(f"{diamond.unitary_diamond_qubit([1, 0, 0, 1], t_gate):.6f}")
  ```

  Output:

  ```text
  0.765367
  ```

- **Method:** Forms `W`, the conjugate transpose of `u` times `v`, and uses the gap of its two eigenvalues, with a stable formula.

### `pauli_diagonal_diamond`

- **In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.
- **Call:** `pauli_diagonal_diamond(n: int, c: Reals) -> float`. The `_f32` form is `pauli_diagonal_diamond_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | count | The number of qubits, a count from 1 to 4. | See the meaning. |
  | `c` | `Reals` | none | `4^n` finite weights, with no unit, in the order I, X, Y, Z for each qubit (the first qubit is the most significant). | The weights can be negative. |

- **Result:** type `float`. The sum of the absolute values of the weights, with no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `n` is outside 1 to 4; or `c` has a length other than `4^n` or a number that is not finite. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(diamond.pauli_diagonal_diamond(1, [1.0, -0.5, 0.25, 0.25]))
  ```

  Output:

  ```text
  2.0
  ```

- **Method:** Sums the absolute values of the weights.

### `pauli_channel_diamond`

- **In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.
- **Call:** `pauli_channel_diamond(n: int, p: Reals, q: Reals) -> float`. The `_f32` form is `pauli_channel_diamond_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | count | The number of qubits, a count from 1 to 4. | See the meaning. |
  | `p` | `Reals` | none | `4^n` probabilities of the first channel, each from 0 to 1, in the order I, X, Y, Z for each qubit. | See the meaning. |
  | `q` | `Reals` | none | The probabilities of the second channel, in the same form. | See the meaning. |

- **Result:** type `float`. The diamond distance, with no unit. It is the sum of `|p - q|` over all entries. The sums of `p` and `q` are not checked.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `n` is outside 1 to 4; or `p` or `q` has a length other than `4^n`, a number that is not finite, or a number outside 0 to 1. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(f"{diamond.pauli_channel_diamond(1, [1, 0, 0, 0], [0.9, 0.1, 0, 0]):.6f}")
  ```

  Output:

  ```text
  0.200000
  ```

- **Method:** Sums the absolute differences of the probabilities.

### `qubit_ptm_diamond`

- **In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.
- **Call:** `qubit_ptm_diamond(a: Reals, b: Reals) -> float`. The `_f32` form is `qubit_ptm_diamond_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `Reals` | none | Three finite numbers for the X, Y and Z entries of the first channel, with no unit. | The identity entry is always 1. |
  | `b` | `Reals` | none | Three numbers for the second channel, in the same form. | See the meaning. |

- **Result:** type `float`. The diamond distance, with no unit. The function does not check that the channels are physical.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `a` or `b` has a length other than 3 or a number that is not finite. The function checks `a` first. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(f"{diamond.qubit_ptm_diamond([1, 1, 1], [0.5, 0.5, 0.5]):.6f}")
  ```

  Output:

  ```text
  0.750000
  ```

- **Method:** Turns each channel into four Pauli probabilities and sums their absolute differences.

### `depolarizing_diamond`

- **In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.
- **Call:** `depolarizing_diamond(d: int, p: float, q: float) -> float`. The `_f32` form is `depolarizing_diamond_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | count | The system size, a count from 1 to 16. | It is the dimension, and not the number of qubits. |
  | `p` | `float` | none | The weight of the first channel, a finite number with no unit. | See the meaning. |
  | `q` | `float` | none | The weight of the second channel, in the same form. | See the meaning. |

- **Result:** type `float`. The diamond distance, with no unit. It is 0 when `d` is 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d` is outside 1 to 16; or `p` or `q` is not finite. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(f"{diamond.depolarizing_diamond(2, 0.0, 0.2):.6f}")
  ```

  Output:

  ```text
  0.300000
  ```

- **Method:** The formula 2 times `|p - q|` times `(d^2 - 1)` over `d^2`.

### `weyl_channel_diamond`

- **In plain words:** Tells you how far apart two Weyl channels are. A Weyl channel applies one of `d * d` shift-and-phase operations at random, and it is the form of a Pauli channel for any system size. Use it for noise on a system with more than two levels.
- **Call:** `weyl_channel_diamond(d: int, p: Reals, q: Reals) -> float`. The `_f32` form is `weyl_channel_diamond_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | count | The system size, a count from 1 to 16. | It is the dimension, and not the number of qubits. |
  | `p` | `Reals` | none | `d * d` probabilities of the first channel, each from 0 to 1, at index `x * d + z`. | See the meaning. |
  | `q` | `Reals` | none | The probabilities of the second channel, in the same form. | See the meaning. |

- **Result:** type `float`. The diamond distance, from 0 to 2, with no unit. The sums of `p` and `q` are not checked.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d` is outside 1 to 16; or `p` or `q` has a length other than `d * d`, a number that is not finite, or a number outside 0 to 1. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(f"{diamond.weyl_channel_diamond(2, [1, 0, 0, 0], [0.9, 0.1, 0, 0]):.6f}")
  ```

  Output:

  ```text
  0.200000
  ```

- **Method:** The sum of the absolute differences of the probabilities.

### `dephasing_diamond`

- **In plain words:** Tells you how far apart two dephasing channels are. A dephasing channel keeps the diagonal of a state and shrinks the rest, with a weight that you choose.
- **Call:** `dephasing_diamond(d: int, p: float, q: float) -> float`. The `_f32` form is `dephasing_diamond_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | count | The system size, a count from 1 to 16. | It is the dimension, and not the number of qubits. |
  | `p` | `float` | none | The weight of the first channel, a finite number with no unit. | See the meaning. |
  | `q` | `float` | none | The weight of the second channel, in the same form. | See the meaning. |

- **Result:** type `float`. The diamond distance, with no unit. It is 0 when `d` is 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d` is outside 1 to 16; or `p` or `q` is not finite. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(f"{diamond.dephasing_diamond(2, 0.0, 0.2):.6f}")
  ```

  Output:

  ```text
  0.200000
  ```

- **Method:** The formula 2 times `|p - q|` times `(d - 1)` over `d`.

**Telling two channels apart**

The best chance to guess which of two channels you hold.

### `unitary_discrimination_from_phases`

- **In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.
- **Call:** `unitary_discrimination_from_phases(prior: float, phases: Reals) -> float`. The `_f32` form is `unitary_discrimination_from_phases_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `prior` | `float` | none | The first guess for the first gate, a finite number from 0 to 1. | See the meaning. |
  | `phases` | `Reals` | radians | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate. | See the meaning. |

- **Result:** type `float`. The best success probability, from 0 to 1. For equal gates, it is the larger of the prior and 1 minus the prior.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `prior` is not finite or is outside 0 to 1; or `phases` is empty, has more than 16 values, or has a value that is not finite. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import math

  import pyrmathdiamond as diamond

  print(f"{diamond.unitary_discrimination_from_phases(0.5, [0.0, math.pi / 4]):.6f}")
  ```

  Output:

  ```text
  0.691342
  ```

- **Method:** A formula from the prior and the sine of half of the shortest arc that holds the phases.

### `unitary_discrimination_qubit`

- **In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.
- **Call:** `unitary_discrimination_qubit(prior: float, u: Cs, v: Cs) -> float`. The `_f32` form is `unitary_discrimination_qubit_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `prior` | `float` | none | The first guess for the first gate, a finite number from 0 to 1. | See the meaning. |
  | `u` | `Cs` | none | The first gate, 4 complex numbers (a 2 by 2 matrix, row by row), unitary within 2^-12 per entry. | See the meaning. |
  | `v` | `Cs` | none | The second gate, in the same form. | See the meaning. |

- **Result:** type `float`. The best success probability, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `prior` is not finite or is outside 0 to 1; or `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import cmath
  import math

  import pyrmathdiamond as diamond

  t_gate = [1, 0, 0, cmath.exp(1j * math.pi / 4)]
  print(f"{diamond.unitary_discrimination_qubit(0.5, [1, 0, 0, 1], t_gate):.6f}")
  ```

  Output:

  ```text
  0.691342
  ```

- **Method:** The same formula as for phases, with the half gap of the two eigenvalues of the conjugate of `u` times `v`.

### `pauli_channel_discrimination`

- **In plain words:** Tells you the best chance to guess which of two Pauli channels you hold. Equal channels give the larger of the prior and 1 minus the prior.
- **Call:** `pauli_channel_discrimination(prior: float, n: int, p: Reals, q: Reals) -> float`. The `_f32` form is `pauli_channel_discrimination_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `prior` | `float` | none | The first guess for the first channel, a finite number from 0 to 1. | See the meaning. |
  | `n` | `int` | count | The number of qubits, a count from 1 to 4. | See the meaning. |
  | `p` | `Reals` | none | `4^n` probabilities of the first channel, each from 0 to 1, in the order I, X, Y, Z for each qubit. | See the meaning. |
  | `q` | `Reals` | none | The probabilities of the second channel, in the same form. | See the meaning. |

- **Result:** type `float`. The best success probability, from 0 to 1. The sums of `p` and `q` are not checked.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `prior` is not finite or is outside 0 to 1; `n` is outside 1 to 4; or `p` or `q` has a length other than `4^n`, a number that is not finite, or a number outside 0 to 1. The function checks them in this order. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(f"{diamond.pauli_channel_discrimination(0.5, 1, [1, 0, 0, 0], [0.9, 0.1, 0, 0]):.6f}")
  ```

  Output:

  ```text
  0.550000
  ```

- **Method:** The smaller of 1 and `(1 + sum |w * p_k - (1 - w) * q_k|) / 2`, where `w` is the prior.

### `depolarizing_discrimination`

- **In plain words:** Tells you the best chance to guess which of two depolarizing channels you hold.
- **Call:** `depolarizing_discrimination(prior: float, d: int, p: float, q: float) -> float`. The `_f32` form is `depolarizing_discrimination_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `prior` | `float` | none | The first guess for the first channel, a finite number from 0 to 1. | See the meaning. |
  | `d` | `int` | count | The system size, a count from 1 to 16. | It is the dimension, and not the number of qubits. |
  | `p` | `float` | none | The weight of the first channel, a finite number from 0 to 1. | See the meaning. |
  | `q` | `float` | none | The weight of the second channel, in the same form. | See the meaning. |

- **Result:** type `float`. The best success probability, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `prior` is not finite or is outside 0 to 1; `d` is outside 1 to 16; or `p` or `q` is not finite or is outside 0 to 1. The function checks them in this order. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(f"{diamond.depolarizing_discrimination(0.5, 2, 0.0, 0.2):.6f}")
  ```

  Output:

  ```text
  0.575000
  ```

- **Method:** The Pauli formula for the Pauli probabilities of the two depolarizing channels.

### `qubit_ptm_discrimination`

- **In plain words:** Tells you the best chance to guess which of two one-qubit channels you hold, when you know the three diagonal entries of each channel.
- **Call:** `qubit_ptm_discrimination(prior: float, a: Reals, b: Reals) -> float`. The `_f32` form is `qubit_ptm_discrimination_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `prior` | `float` | none | The first guess for the first channel, a finite number from 0 to 1. | See the meaning. |
  | `a` | `Reals` | none | Three finite numbers for the X, Y and Z entries of the first channel, with no unit. | The identity entry is always 1. |
  | `b` | `Reals` | none | Three numbers for the second channel, in the same form. | See the meaning. |

- **Result:** type `float`. The best success probability, from 0 to 1. The function does not check that the channels are physical.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `prior` is not finite or is outside 0 to 1; or `a` or `b` has a length other than 3 or a number that is not finite. The function checks `prior` first, then `a`. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(f"{diamond.qubit_ptm_discrimination(0.5, [1, 1, 1], [0.5, 0.5, 0.5]):.6f}")
  ```

  Output:

  ```text
  0.687500
  ```

- **Method:** Turns each channel into four Pauli probabilities and uses the formula of `pauli_channel_discrimination`.

**Many copies of a gate**

Distance and success when you use a perfect gate several times.

### `unitary_diamond_copies_from_phases`

- **In plain words:** Tells you how far apart two perfect gates are when you may use the unknown gate several times side by side. More copies make the gates easier to tell apart.
- **Call:** `unitary_diamond_copies_from_phases(phases: Reals, copies: int) -> float`. The `_f32` form is `unitary_diamond_copies_from_phases_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `phases` | `Reals` | radians | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate. | See the meaning. |
  | `copies` | `int` | count | The number of copies, a whole number, 1 or more. | See the meaning. |

- **Result:** type `float`. The diamond distance, a number from 0 to 2, with no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `phases` is empty, has more than 16 values, or has a value that is not finite; or `copies` is 0. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(f"{diamond.unitary_diamond_copies_from_phases([0.0, 0.5], 2):.6f}")
  ```

  Output:

  ```text
  0.958851
  ```

- **Method:** 2 times the sine of `copies * a / 2` for `copies * a` below a half turn, and 2 otherwise. Here `a` is the shortest arc that holds all phases.

### `unitary_discrimination_copies_from_phases`

- **In plain words:** Tells you the best chance to guess which of two perfect gates you hold when you may use the gate several times side by side.
- **Call:** `unitary_discrimination_copies_from_phases(prior: float, phases: Reals, copies: int) -> float`. The `_f32` form is `unitary_discrimination_copies_from_phases_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `prior` | `float` | none | The first guess for the first gate, a finite number from 0 to 1. | See the meaning. |
  | `phases` | `Reals` | radians | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate. | See the meaning. |
  | `copies` | `int` | count | The number of copies, a whole number, 1 or more. | See the meaning. |

- **Result:** type `float`. The best success probability, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `prior` is not finite or is outside 0 to 1; `phases` is empty, has more than 16 values, or has a value that is not finite; or `copies` is 0. The function checks them in this order. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(f"{diamond.unitary_discrimination_copies_from_phases(0.5, [0.0, 0.5], 2):.6f}")
  ```

  Output:

  ```text
  0.739713
  ```

- **Method:** The formula of `unitary_discrimination_from_phases` with the arc multiplied by `copies`.

### `copies_for_perfect_discrimination`

- **In plain words:** Tells you how many copies of an unknown perfect gate you need to tell it from another one with no error.
- **Call:** `copies_for_perfect_discrimination(phases: Reals) -> int`. The `_f32` form is `copies_for_perfect_discrimination_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `phases` | `Reals` | radians | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate. | See the meaning. |

- **Result:** type `int`. The number of copies, a whole number, with no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `phases` is empty, has more than 16 values, or has a value that is not finite. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import pyrmathdiamond as diamond

  print(diamond.copies_for_perfect_discrimination([0.0, 0.5]))
  ```

  Output:

  ```text
  7
  ```

- **Method:** The smallest whole number `N` with `N * a` at least a half turn, where `a` is the shortest arc that holds all phases.

**Twirling and gate fidelity**

Pauli probabilities and quality numbers of a channel.

### `pauli_twirl`

- **In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.
- **Call:** `pauli_twirl(n: int, j: Cs, out: OutReals) -> OutReals`. The `_f32` form is `pauli_twirl_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | count | The number of qubits, 1 or 2. | See the meaning. |
  | `j` | `Cs` | none | The Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers, where `d = 2^n`. | See the meaning. |
  | `out` | `OutReals` | same as the result | A writable list that the function fills and returns. | At least `4^n` numbers entries. |

- **Result:** type `OutReals`. The probabilities in `out`, in the order I, X, Y, Z for each qubit. They have no unit. The function does not check that the channel is valid.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `n` is not 1 or 2; `j` has the wrong length, a number that is not finite or is not Hermitian; or `out` is too short. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import math

  import pyrmathdiamond as diamond

  kraus = [math.sqrt(0.9), 0, 0, math.sqrt(0.9), 0, math.sqrt(0.1), math.sqrt(0.1), 0]
  j = diamond.choi_from_kraus(2, 2, kraus, [0j] * 16)
  print([round(v, 6) for v in diamond.pauli_twirl(1, j, [0.0] * 4)])
  ```

  Output:

  ```text
  [0.9, 0.1, 0.0, 0.0]
  ```

- **Method:** Projects the Choi matrix on each Pauli operation.

### `pauli_transfer_matrix`

- **In plain words:** Gives the full table that tells how a channel changes each Pauli operation. Use it to see how a channel acts on one or two qubits. The table has one row and one column for each Pauli operation.
- **Call:** `pauli_transfer_matrix(n: int, j: Cs, out: OutReals) -> OutReals`. The `_f32` form is `pauli_transfer_matrix_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | count | The number of qubits, 1 or 2. | See the meaning. |
  | `j` | `Cs` | none | The Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers, where `d = 2^n`. | See the meaning. |
  | `out` | `OutReals` | same as the result | A writable list that the function fills and returns. | At least `16^n` numbers entries. |

- **Result:** type `OutReals`. The table in `out`, row by row, in the order I, X, Y, Z for each qubit. The numbers have no unit. The function does not check that the channel is valid.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `n` is not 1 or 2; `j` has the wrong length, a number that is not finite or is not Hermitian; or `out` is too short. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import math

  import pyrmathdiamond as diamond

  kraus = [math.sqrt(0.9), 0, 0, math.sqrt(0.9), 0, math.sqrt(0.1), math.sqrt(0.1), 0]
  j = diamond.choi_from_kraus(2, 2, kraus, [0j] * 16)
  table = diamond.pauli_transfer_matrix(1, j, [0.0] * 16)
  print([round(table[i], 6) for i in range(0, 16, 5)])
  ```

  Output:

  ```text
  [1.0, 1.0, 0.8, 0.8]
  ```

- **Method:** Projects the Choi matrix on each pair of Pauli operations.

### `average_gate_fidelity`

- **In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.
- **Call:** `average_gate_fidelity(d: int, j: Cs) -> float`. The `_f32` form is `average_gate_fidelity_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | count | The system size, a count from 1 to 4. | It is the dimension, and not the number of qubits. |
  | `j` | `Cs` | none | The Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers. | See the meaning. |

- **Result:** type `float`. A number with no unit, up to 1. The function does not check that the channel is valid.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d` is outside 1 to 4; or `j` has the wrong length, a number that is not finite or is not Hermitian. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import math

  import pyrmathdiamond as diamond

  kraus = [math.sqrt(0.9), 0, 0, math.sqrt(0.9), 0, math.sqrt(0.1), math.sqrt(0.1), 0]
  j = diamond.choi_from_kraus(2, 2, kraus, [0j] * 16)
  print(f"{diamond.average_gate_fidelity(2, j):.6f}")
  ```

  Output:

  ```text
  0.933333
  ```

- **Method:** Finds the process fidelity from the diagonal terms of `j`, then uses `(d * F + 1) / (d + 1)`.

### `process_fidelity`

- **In plain words:** Tells you how close a channel is to doing nothing, for the whole system and not for the average input. A value of 1 means the channel is the identity.
- **Call:** `process_fidelity(d: int, j: Cs) -> float`. The `_f32` form is `process_fidelity_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | count | The system size, a count from 1 to 4. | It is the dimension, and not the number of qubits. |
  | `j` | `Cs` | none | The Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers. | See the meaning. |

- **Result:** type `float`. A number with no unit, up to 1. The function does not check that the channel keeps the trace.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `d` is outside 1 to 4; or `j` has the wrong length, a number that is not finite or is not Hermitian. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import math

  import pyrmathdiamond as diamond

  kraus = [math.sqrt(0.9), 0, 0, math.sqrt(0.9), 0, math.sqrt(0.1), math.sqrt(0.1), 0]
  j = diamond.choi_from_kraus(2, 2, kraus, [0j] * 16)
  print(f"{diamond.process_fidelity(2, j):.6f}")
  ```

  Output:

  ```text
  0.900000
  ```

- **Method:** The sum of the diagonal terms `J[(i, i), (j, j)]` of `j`, divided by `d^2`.

### `unitarity`

- **In plain words:** Tells you how close a channel is to a perfect gate. A perfect gate gives 1. Noise lowers the value.
- **Call:** `unitarity(n: int, j: Cs) -> float`. The `_f32` form is `unitarity_f32`. It takes the same arguments, rounds them to binary32 and returns binary32 values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | count | The number of qubits, 1 or 2. | See the meaning. |
  | `j` | `Cs` | none | The Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers, where `d = 2^n`. | See the meaning. |

- **Result:** type `float`. A number with no unit, from 0 to 1 for a valid channel. The function does not check that the channel keeps the trace.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not valid. Cause: `n` is not 1 or 2; or `j` has the wrong length, a number that is not finite or is not Hermitian. What to correct: read the `name` and `reason` attributes of the exception, and send a valid value for that input.
- **Example:**

  ```python
  import math

  import pyrmathdiamond as diamond

  kraus = [math.sqrt(0.9), 0, 0, math.sqrt(0.9), 0, math.sqrt(0.1), math.sqrt(0.1), 0]
  j = diamond.choi_from_kraus(2, 2, kraus, [0j] * 16)
  print(f"{diamond.unitarity(1, j):.6f}")
  ```

  Output:

  ```text
  0.760000
  ```

- **Method:** The sum of the squares of the Pauli transfer entries that do not touch the identity, divided by `d^2 - 1`.

## Errors

A failed calculation raises a subclass of `DiamondError`.
Each class and its built-in base class:

- `InvalidInputError`: an input is invalid. It is also a `ValueError`.
- `NoValueError`: the numeric method gives no value. It is also an `ArithmeticError`.
- `NullPointerError`: a required pointer of the native code was null.
- `PanicError`: the package caught a native panic.
- `UnknownError`: the package does not know the error kind.
- `LibraryNotFoundError`: no compiled module is present and no shared library loads. It is an `OSError`.

An argument of the wrong type or size can also raise `TypeError`, `ValueError` or `OverflowError`.

A `DiamondError` has these attributes:

- `name`: the name of the input that is not valid.
- `reason`: the text of the cause.
- `position`: the zero-based position of the argument, or `None`.
- `kind` and `kind_name`: the error kind as a number and as a name.
- `status`: the status code as an integer.
- `expected`, `found`, `index`, `expected_value` and `found_value`: numbers when the error has them, `None` otherwise.

This program catches an error and reads its attributes:

```python
import pyrmathdiamond as diamond

try:
    diamond.depolarizing_diamond(0, 0.1, 0.2)
except diamond.InvalidInputError as error:
    print(f"error name: {error.name}")
    print(f"reason: {error.reason}")
    print(f"position: {error.position}")
    print(isinstance(error, ValueError))
```

Output:

```text
error name: d
reason: must be in 1 ..= MAX_DIM
position: 0
True
```

## Number types

- Dimensions and counts are Python `int` values.
- Real inputs are sequences of numbers, such as a `list` of `float` values.
- Complex inputs are sequences that Python can convert to `complex`.
- A matrix is a flat list in row-major order.
- An output list is a writable list that you supply. The function fills it and returns it.
- An `_f32` function rounds the inputs to binary32. It returns the binary32 results as Python `float` or `complex` values.
- In the signatures, `Reals` is a sequence of `float` values and `Cs` is a sequence of `complex` values. `OutReals` and `OutCs` are writable lists of `float` and `complex` values.
- A result with two bounds is a `DiamondBounds` object with the fields `lower` and `upper`.

### Forms of one function

A function with real inputs has one name. The name looks at the types of its real arguments.

- All arguments are `float`: the plain form. The result has the same bits as the function of the
  compiled module.

  ```python
  import pyrmathdiamond as p

  print(p.depolarizing_diamond(2, 0.5, 0.25))
  ```

  Output:

  ```text
  0.375
  ```

- An `int` or a `fractions.Fraction` in the arguments, and no `float`: the ratio form. The library
  reads the numbers as exact ratios and rounds once. A `bool` is refused with `TypeError`. An integer
  that a float cannot hold, such as `2**53 + 1`, is an error (`InvalidInputError`).

  ```python
  from fractions import Fraction
  import pyrmathdiamond as p

  print(p.depolarizing_diamond(2, Fraction(1, 2), Fraction(1, 4)))
  print(p.depolarizing_diamond(2, 1, 0))
  ```

  Output:

  ```text
  0.375
  1.5
  ```

- An `int` beside a `float`: the plain form. Each `int` is checked, and an `int` that a float cannot
  hold is a `ValueError`.

  ```python
  import pyrmathdiamond as p

  print(p.depolarizing_diamond(2, 1, 0.5))
  ```

  Output:

  ```text
  0.75
  ```

- `numpy.float32` in all real arguments: the `f32` form. The package does not import numpy for this;
  it reads the type name.

  ```python
  import numpy
  import pyrmathdiamond as p

  print(p.depolarizing_diamond(2, numpy.float32(0.5), numpy.float32(0.25)))
  ```

  Output:

  ```text
  0.375
  ```

A result is a `float`, or an `int` for `copies_for_perfect_discrimination`. No function has an exact
`Fraction` result: the list `docs/number-forms.tsv` gives only rounded results here.
`NAME_f32` stays as a name for code that wants the `f32` form with `float` input.

These functions have no ratio or integer form in Python: the C forms for `unitary_discrimination_qubit`,
`helstrom_success` and `schatten_norm` take a complex matrix, and a complex matrix has no integer form.
The functions with `-` in the list (`hermitian_eigenvalues`, `trace_norm` and the others with complex
input or a result that is not one number) have no such form in any language. The `_batch` functions
(`depolarizing_diamond_batch`, `dephasing_diamond_batch`, `depolarizing_discrimination_batch`) are not
in the Python package: they need an output list for each call, which the binding does not carry with no
allocation by the library.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-diamond/blob/main/docs/validation-report.json) covers 23 functions of the Rust crate, for `f32` and `f64`.
It compares them with numpy `float64` values and records the worst difference in `eps*scale` units.
Here `eps` is `2^-52` for `f64` and `2^-23` for `f32`.
The largest worst difference is 9.549 for `f64` and 7.634 for `f32`.
The largest limit of a function is 128 for `f64` and 64 for `f32`.
These limits apply to the test cases only, and are not general error guarantees.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-diamond/blob/main/CHANGELOG.md) has all releases.

- Next release: this page explains each function with its inputs, result, errors, example and method.
- 0.1.1 (2026-12-11): the first release on PyPI. It has Python bindings for 23 functions in `float` and `_f32` forms, and a checked example.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-diamond/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
