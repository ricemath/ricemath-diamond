# pyrmathdiamond

**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily. A large number means that a test can tell them apart almost every time. A quantum computer maker uses it to ask: "How far is my real gate from the perfect gate?" The library also tells you the best chance to guess which of two machines you hold. For example, a perfect "do nothing" gate and a gate that flips the system are far apart: the library gives the largest distance, 2. You can use the library from several languages. It needs no other library and no memory allocation.

`pyrmathdiamond` gives you this in Python. You need no knowledge of Rust. The numbers come from compiled code, so the calls are fast. The package needs no other package.

## Install

```sh
pip install pyrmathdiamond
```

- Python: CPython 3.11 or later.
- Linux: x86_64 and aarch64 (manylinux and musllinux).
- macOS: x86_64 and arm64.
- Windows: x86-64.

A wheel (a ready-made install file) has no other package to install. Use this import line in your code:

```python
import pyrmathdiamond as diamond
```

The [install guide](https://github.com/ricemath/ricemath-diamond/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-diamond/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-diamond/blob/main/docs/python-notes.md) give more help. The [Python guide](https://github.com/ricemath/ricemath-diamond/blob/main/docs/python.md) holds the technical notes of the package.

## Quick start

This program compares the identity gate with a T gate. A T gate turns the phase of a qubit by an eighth of a full turn. The phases are in radians. The first guess (the prior) that you hold the identity gate is 0.5.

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

The distance is the full diamond norm of the difference. It has no factor of one half. A value of 0 means equal gates. A value of 2 means gates that a test tells apart every time.

This program shows an error. The trace norm needs a 2 by 2 matrix, which is 4 numbers, and the call gives 3.

```python
import pyrmathdiamond as diamond

try:
    diamond.trace_norm(2, [1.0, 0.0, 0.0])
except diamond.InvalidInputError as error:
    print("kind:", error.kind_name)
    print("argument:", error.name)
    print("position:", error.position)
    print("reason:", error.reason)
    print("is a ValueError:", isinstance(error, ValueError))
```

Output:

```text
kind: invalid_input
argument: a
position: 1
reason: has the wrong length
is a ValueError: True
```

## Functions

Each function below uses `float` (binary64). Add the suffix `_f32` to a name for the binary32 form. For example, `trace_norm_f32`. Each name in the index links to its section.

- Unitary channels (distance from eigenphases; distance of two qubit gates): [`unitary_diamond_from_phases`](#unitary_diamond_from_phases), [`unitary_diamond_qubit`](#unitary_diamond_qubit).
- Pauli and Weyl noise (norm and distances): [`pauli_diagonal_diamond`](#pauli_diagonal_diamond), [`pauli_channel_diamond`](#pauli_channel_diamond), [`qubit_ptm_diamond`](#qubit_ptm_diamond), [`depolarizing_diamond`](#depolarizing_diamond), [`dephasing_diamond`](#dephasing_diamond), [`weyl_channel_diamond`](#weyl_channel_diamond).
- General channels (norm bounds, distance bounds, lower bounds at your input): [`diamond_bounds`](#diamond_bounds), [`diamond_distance_bounds`](#diamond_distance_bounds), [`diamond_lower_at`](#diamond_lower_at), [`diamond_lower_product`](#diamond_lower_product).
- Discrimination (best success probability for two states or two channels): [`helstrom_success`](#helstrom_success), [`unitary_discrimination_from_phases`](#unitary_discrimination_from_phases), [`unitary_discrimination_qubit`](#unitary_discrimination_qubit), [`pauli_channel_discrimination`](#pauli_channel_discrimination), [`depolarizing_discrimination`](#depolarizing_discrimination), [`qubit_ptm_discrimination`](#qubit_ptm_discrimination).
- Many copies of a unitary (distance, success probability, copy count): [`unitary_diamond_copies_from_phases`](#unitary_diamond_copies_from_phases), [`unitary_discrimination_copies_from_phases`](#unitary_discrimination_copies_from_phases), [`copies_for_perfect_discrimination`](#copies_for_perfect_discrimination).
- Channel matrices (Choi matrices, partial trace, transfer matrix): [`choi_from_kraus`](#choi_from_kraus), [`choi_of_unitary`](#choi_of_unitary), [`weyl_channel_choi`](#weyl_channel_choi), [`choi_output_trace`](#choi_output_trace), [`pauli_transfer_matrix`](#pauli_transfer_matrix).
- Channel quality (Pauli probabilities and fidelities): [`pauli_twirl`](#pauli_twirl), [`average_gate_fidelity`](#average_gate_fidelity), [`process_fidelity`](#process_fidelity), [`unitarity`](#unitarity).
- Matrices and states (eigenvalues, square root, norms, fidelity): [`hermitian_eigenvalues`](#hermitian_eigenvalues), [`hermitian_eigen`](#hermitian_eigen), [`psd_sqrt`](#psd_sqrt), [`trace_norm`](#trace_norm), [`operator_norm`](#operator_norm), [`schatten_norm`](#schatten_norm), [`state_fidelity`](#state_fidelity).

Two functions, `diamond_bounds` and `diamond_distance_bounds`, return a `DiamondBounds` object. It is a frozen dataclass (a small record that you cannot change) with two fields:

- `lower`: `float`, a number that the true value cannot go below.
- `upper`: `float`, a number that the true value cannot go above.

A function that fills a list (for example `hermitian_eigenvalues`) fills the list that you give, and returns it.

### `pauli_diagonal_diamond`

- **In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.
- **Call:** `def pauli_diagonal_diamond(n: int, c: Reals) -> float`. The `_f32` form, `pauli_diagonal_diamond_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | the number of qubits, a count from 1 to 4 | a count from 1 to 4 |
  | `c` | `Reals` | none | `4^n` finite weights, with no unit, in the order I, X, Y, Z for each qubit (the first qubit is the most significant) | The weights can be negative |

- **Result:** `float`. The sum of the absolute values of the weights, with no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is outside 1 to 4; or `c` has a length other than `4^n` or a number that is not finite. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.pauli_diagonal_diamond(1, [0.0, 0.1, 0.0, 0.1])
print(f"{result:.6f}")
```

Output:

```text
0.200000
```

- **Method:** Sums the absolute values of the weights.

### `pauli_channel_diamond`

- **In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.
- **Call:** `def pauli_channel_diamond(n: int, p: Reals, q: Reals) -> float`. The `_f32` form, `pauli_channel_diamond_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | the number of qubits, a count from 1 to 4 | a count from 1 to 4 |
  | `p` | `Reals` | none | `4^n` probabilities of the first channel, each from 0 to 1, in the order I, X, Y, Z for each qubit | from 0 to 1 |
  | `q` | `Reals` | none | the probabilities of the second channel, in the same form | none |

- **Result:** `float`. The diamond distance, with no unit. It is the sum of `|p - q|` over all entries. The sums of `p` and `q` are not checked.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is outside 1 to 4; or `p` or `q` has a length other than `4^n`, a number that is not finite, or a number outside 0 to 1. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.pauli_channel_diamond(1, [1, 0, 0, 0], [0.9, 0.1, 0, 0])
print(f"{result:.6f}")
```

Output:

```text
0.200000
```

- **Method:** Sums the absolute differences of the probabilities.

### `qubit_ptm_diamond`

- **In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.
- **Call:** `def qubit_ptm_diamond(a: Reals, b: Reals) -> float`. The `_f32` form, `qubit_ptm_diamond_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `Reals` | none | three finite numbers for the X, Y and Z entries of the first channel, with no unit | The identity entry is always 1 |
  | `b` | `Reals` | none | three numbers for the second channel, in the same form | none |

- **Result:** `float`. The diamond distance, with no unit. The function does not check that the channels are physical.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `a` or `b` has a length other than 3 or a number that is not finite. The function checks `a` first. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.qubit_ptm_diamond([1.0, 1.0, 1.0], [0.9, 0.9, 1.0])
print(f"{result:.6f}")
```

Output:

```text
0.100000
```

- **Method:** Turns each channel into four Pauli probabilities and sums their absolute differences.

### `depolarizing_diamond`

- **In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.
- **Call:** `def depolarizing_diamond(d: int, p: float, q: float) -> float`. The `_f32` form, `depolarizing_diamond_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the system size, a count from 1 to 16 | a count from 1 to 16; It is the dimension, and not the number of qubits |
  | `p` | `float` | none | the weight of the first channel, a finite number with no unit | none |
  | `q` | `float` | none | the weight of the second channel, in the same form | none |

- **Result:** `float`. The diamond distance, with no unit. It is 0 when `d` is 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is outside 1 to 16; or `p` or `q` is not finite. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.depolarizing_diamond(2, 0.1, 0.2)
print(f"{result:.6f}")
```

Output:

```text
0.150000
```

- **Method:** The formula 2 times `|p - q|` times `(d^2 - 1)` over `d^2`.

### `hermitian_eigenvalues`

- **In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"
- **Call:** `def hermitian_eigenvalues(d: int, a: Cs, values: OutReals) -> OutReals`. The `_f32` form, `hermitian_eigenvalues_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the matrix size, a count from 1 to 16 | a count from 1 to 16 |
  | `a` | `Cs` | your unit | the matrix, `d * d` complex numbers, row by row | All numbers are finite. The matrix must be Hermitian. Its unit is your unit |
  | `values` | `OutReals` | none | room for the result, at least `d` numbers | none |

- **Result:** `OutReals`. The eigenvalues in `values`, in rising order, in the unit of `a`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` is too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the numeric method does not finish. Check that the input is a valid matrix of a sensible size, and try other values.

- **Example:**

```python
import pyrmathdiamond as diamond

a = [2, 1 - 1j, 1 + 1j, 3]
result = diamond.hermitian_eigenvalues(2, a, [0.0, 0.0])
print([round(x, 6) for x in result])
```

Output:

```text
[1.0, 4.0]
```

- **Method:** Jacobi rotations on the lower triangle of the matrix.

### `hermitian_eigen`

- **In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.
- **Call:** `def hermitian_eigen(d: int, a: Cs, values: OutReals, vectors: OutCs) -> tuple[OutReals, OutCs]`. The `_f32` form, `hermitian_eigen_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the matrix size, a count from 1 to 16 | a count from 1 to 16 |
  | `a` | `Cs` | none | the matrix, `d * d` complex numbers, row by row | All numbers are finite. The matrix must be Hermitian |
  | `values` | `OutReals` | none | room for at least `d` numbers | none |
  | `vectors` | `OutCs` | none | room for at least `d * d` complex numbers | none |

- **Result:** `tuple[OutReals, OutCs]`. The eigenvalues in `values`, in rising order. Column `k` of `vectors` is the direction for `values[k]`. The directions have length 1 and are at right angles.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` or `vectors` is too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the numeric method does not finish. Check that the input is a valid matrix of a sensible size, and try other values.

- **Example:**

```python
import pyrmathdiamond as diamond

a = [2, 0, 0, 3]
values, vectors = diamond.hermitian_eigen(2, a, [0.0, 0.0], [0j] * 4)
print([round(x, 6) for x in values])
print([complex(round(v.real, 6), round(v.imag, 6)) for v in vectors])
```

Output:

```text
[2.0, 3.0]
[(1+0j), 0j, 0j, (1+0j)]
```

- **Method:** Jacobi rotations on the lower triangle of the matrix, with the rotations collected for the vectors.

### `psd_sqrt`

- **In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.
- **Call:** `def psd_sqrt(d: int, a: Cs, out: OutCs) -> OutCs`. The `_f32` form, `psd_sqrt_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the matrix size, a count from 1 to 16 | a count from 1 to 16 |
  | `a` | `Cs` | your unit | the matrix, `d * d` complex numbers, row by row | Hermitian, with no eigenvalue below a small negative limit. Its unit is your unit |
  | `out` | `OutCs` | none | room for at least `d * d` complex numbers | none |

- **Result:** `OutCs`. The root matrix in `out`. Its unit is the square root of the unit of `a`. Very small eigenvalues count as zero.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `out` is too short; an eigenvalue is clearly negative. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the numeric method does not finish. Check that the input is a valid matrix of a sensible size, and try other values.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.psd_sqrt(2, [4, 0, 0, 9], [0j] * 4)
print([complex(round(v.real, 6), round(v.imag, 6)) for v in result])
```

Output:

```text
[(2+0j), 0j, 0j, (3+0j)]
```

- **Method:** Takes the eigenvalues and directions, then roots each eigenvalue and rebuilds the matrix.

### `trace_norm`

- **In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.
- **Call:** `def trace_norm(d: int, a: Cs) -> float`. The `_f32` form, `trace_norm_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the matrix size, a count from 1 to 16 | a count from 1 to 16 |
  | `a` | `Cs` | none | the matrix, `d * d` complex numbers, row by row | All numbers are finite. The matrix must be Hermitian |

- **Result:** `float`. One number, 0 or more, in the unit of `a`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the numeric method does not finish. Check that the input is a valid matrix of a sensible size, and try other values.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.trace_norm(2, [1, 0, 0, -2])
print(f"{result:.6f}")
```

Output:

```text
3.000000
```

- **Method:** Sums the absolute values of the eigenvalues.

### `operator_norm`

- **In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.
- **Call:** `def operator_norm(d: int, a: Cs) -> float`. The `_f32` form, `operator_norm_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the matrix size, a count from 1 to 16 | a count from 1 to 16 |
  | `a` | `Cs` | none | the matrix, `d * d` complex numbers, row by row | All numbers are finite. The matrix must be Hermitian |

- **Result:** `float`. One number, 0 or more, in the unit of `a`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the numeric method does not finish. Check that the input is a valid matrix of a sensible size, and try other values.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.operator_norm(2, [1, 0, 0, -2])
print(f"{result:.6f}")
```

Output:

```text
2.000000
```

- **Method:** Takes the largest absolute value of the eigenvalues.

### `helstrom_success`

- **In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.
- **Call:** `def helstrom_success(d: int, prior: float, rho: Cs, sigma: Cs) -> float`. The `_f32` form, `helstrom_success_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the state size, a count from 1 to 16 | a count from 1 to 16 |
  | `prior` | `float` | none | the first guess for the first state, from 0 to 1 | from 0 to 1 |
  | `rho` | `Cs` | none | the first state, `d * d` complex numbers, Hermitian, row by row | none |
  | `sigma` | `Cs` | none | the second state, in the same form | none |

- **Result:** `float`. The best success probability, a number from 0 to 1. Only the shape of the inputs is checked. You must give states with trace 1 and no negative eigenvalue.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is outside 1 to 16; `prior` is not finite or is outside 0 to 1; `rho` or `sigma` has the wrong length, a number that is not finite or is not Hermitian. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the numeric method does not finish. Check that the input is a valid matrix of a sensible size, and try other values.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.helstrom_success(2, 0.5, [1, 0, 0, 0], [0.5, 0, 0, 0.5])
print(f"{result:.6f}")
```

Output:

```text
0.750000
```

- **Method:** The Helstrom formula, one half of 1 plus the trace norm of the weighted difference of the states, with a limit of 1.

### `choi_from_kraus`

- **In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.
- **Call:** `def choi_from_kraus(d_in: int, d_out: int, kraus: Cs, out: OutCs) -> OutCs`. The `_f32` form, `choi_from_kraus_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d_in` | `int` | none | the input size, a count from 1 to 16 | a count from 1 to 16 |
  | `d_out` | `int` | none | the output size, a count from 1 to 16 | a count from 1 to 16; The product `d_in * d_out` is at most 16 |
  | `kraus` | `Cs` | none | one or more blocks, each of `d_out` rows and `d_in` columns, row by row, as complex numbers that are finite | none |
  | `out` | `OutCs` | none | room for at least `(d_in * d_out)^2` complex numbers | none |

- **Result:** `OutCs`. The Choi matrix in `out`, with no scaling. The function does not check that the channel keeps the trace.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d_in` or `d_out` is out of range, or the product is more than 16; `kraus` is empty, has a length that is not a whole number of blocks, or has a number that is not finite; or `out` is too short. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

kraus = [1, 0, 0, 1]
result = diamond.choi_from_kraus(2, 2, kraus, [0j] * 16)
print([x.real for x in result])
```

Output:

```text
[1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0]
```

- **Method:** Adds, for each Kraus block, the product of the block entries with the conjugate entries.

### `choi_of_unitary`

- **In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.
- **Call:** `def choi_of_unitary(d: int, u: Cs, out: OutCs) -> OutCs`. The `_f32` form, `choi_of_unitary_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the gate size, a count from 1 to 16, with `d * d` at most 16 | a count from 1 to 16 |
  | `u` | `Cs` | none | the unitary, `d * d` complex numbers, row by row, all finite | Each entry of `u` times its conjugate transpose, less the identity, must be within 2^-12 (about 0.000244) |
  | `out` | `OutCs` | none | room for at least `d^4` complex numbers | none |

- **Result:** `OutCs`. The Choi matrix in `out`, with no scaling. Its trace is `d`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is out of range, or `d * d` is more than 16; `u` has the wrong length, has a number that is not finite or is not unitary; or `out` is too short. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.choi_of_unitary(2, [0, 1, 1, 0], [0j] * 16)
print([x.real for x in result])
```

Output:

```text
[0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]
```

- **Method:** The Kraus form with one block, `u`.

### `choi_output_trace`

- **In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.
- **Call:** `def choi_output_trace(d_in: int, d_out: int, j: Cs, out: OutCs) -> OutCs`. The `_f32` form, `choi_output_trace_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d_in` | `int` | none | the input size, a count from 1 to 16 | a count from 1 to 16 |
  | `d_out` | `int` | none | the output size, a count from 1 to 16 | a count from 1 to 16; The product `d_in * d_out` is at most 16 |
  | `j` | `Cs` | none | the Choi matrix, `(d_in * d_out)^2` complex numbers that are finite, row by row | none |
  | `out` | `OutCs` | none | room for at least `d_in * d_in` complex numbers | none |

- **Result:** `OutCs`. A `d_in` by `d_in` matrix in `out`. It is the identity for a Choi matrix with no scaling of a channel that keeps the trace.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length or a number that is not finite; or `out` is too short. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

j = diamond.choi_of_unitary(2, [1, 0, 0, 1], [0j] * 16)
result = diamond.choi_output_trace(2, 2, j, [0j] * 4)
print([x.real for x in result])
```

Output:

```text
[1.0, 0.0, 0.0, 1.0]
```

- **Method:** Adds the entries of `j` that have the same output index.

### `diamond_bounds`

- **In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.
- **Call:** `def diamond_bounds(d_in: int, d_out: int, j: Cs) -> DiamondBounds`. The `_f32` form, `diamond_bounds_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d_in` | `int` | none | the input size, a count from 1 to 16 | a count from 1 to 16 |
  | `d_out` | `int` | none | the output size, a count from 1 to 16 | a count from 1 to 16; The product `d_in * d_out` is at most 16 |
  | `j` | `Cs` | none | the Choi matrix with no scaling, `(d_in * d_out)^2` complex numbers, Hermitian, row by row | none |

- **Result:** `DiamondBounds`. A `DiamondBounds` value with a `lower` and an `upper` number, with no unit. The two numbers can differ. The result is a `DiamondBounds` object with the fields `lower` and `upper`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length, a number that is not finite or is not Hermitian. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the numeric method does not finish. Check that the input is a valid matrix of a sensible size, and try other values.

- **Example:**

```python
import cmath
import math

import pyrmathdiamond as diamond

T = [1, 0, 0, cmath.exp(1j * math.pi / 4)]
ident = diamond.choi_of_unitary(2, [1, 0, 0, 1], [0j] * 16)
tgate = diamond.choi_of_unitary(2, T, [0j] * 16)
diff = [x - y for x, y in zip(ident, tgate)]
result = diamond.diamond_bounds(2, 2, diff)
print(f"{result.lower:.6f} {result.upper:.6f}")
```

Output:

```text
0.765367 0.765367
```

- **Method:** The lower limit is the trace norm of `j` over `d_in`; the upper limit is the largest eigenvalue of the output trace of the absolute value of `j`, and never below the lower limit.

### `diamond_distance_bounds`

- **In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.
- **Call:** `def diamond_distance_bounds(d_in: int, d_out: int, j1: Cs, j2: Cs) -> DiamondBounds`. The `_f32` form, `diamond_distance_bounds_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d_in` | `int` | none | the input size, a count from 1 to 16 | a count from 1 to 16 |
  | `d_out` | `int` | none | the output size, a count from 1 to 16 | a count from 1 to 16; The product `d_in * d_out` is at most 16 |
  | `j1` | `Cs` | none | the first Choi matrix with no scaling, Hermitian, `(d_in * d_out)^2` complex numbers | none |
  | `j2` | `Cs` | none | the second Choi matrix, in the same form | none |

- **Result:** `DiamondBounds`. A `DiamondBounds` value with a `lower` and an `upper` number, with no unit. Equal inputs give 0 and 0. The result is a `DiamondBounds` object with the fields `lower` and `upper`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d_in` or `d_out` is out of range, or the product is more than 16; `j1` or `j2` has the wrong length, a number that is not finite or is not Hermitian. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the numeric method does not finish. Check that the input is a valid matrix of a sensible size, and try other values.

- **Example:**

```python
import cmath
import math

import pyrmathdiamond as diamond

T = [1, 0, 0, cmath.exp(1j * math.pi / 4)]
ident = diamond.choi_of_unitary(2, [1, 0, 0, 1], [0j] * 16)
tgate = diamond.choi_of_unitary(2, T, [0j] * 16)
diff = [x - y for x, y in zip(ident, tgate)]
result = diamond.diamond_distance_bounds(2, 2, ident, tgate)
print(f"{result.lower:.6f} {result.upper:.6f}")
```

Output:

```text
0.765367 0.765367
```

- **Method:** The bounds of `diamond_bounds` for the difference `j1 - j2`.

### `schatten_norm`

- **In plain words:** Gives the size of a matrix as one number, for a power `p` that you choose. With `p = 1` it is the trace norm. With a large `p` it is close to the operator norm.
- **Call:** `def schatten_norm(d: int, a: Cs, p: float) -> float`. The `_f32` form, `schatten_norm_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the matrix size, a count from 1 to 16 | a count from 1 to 16 |
  | `a` | `Cs` | your unit | the matrix, `d * d` complex numbers, row by row | All numbers are finite. The matrix must be Hermitian. Its unit is your unit |
  | `p` | `float` | none | the power, a finite number, 1 or more | 1 or more; It has no unit |

- **Result:** `float`. The Schatten norm, a number from 0 up, in the unit of `a`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `p` is not finite or is below 1. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the numeric method does not finish. Check that the input is a valid matrix of a sensible size, and try other values.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.schatten_norm(2, [3, 0, 0, 4], 2.0)
print(f"{result:.6f}")
```

Output:

```text
5.000000
```

- **Method:** Jacobi rotations give the eigenvalues. The norm is the `p`-th root of the sum of the `p`-th powers of their absolute values.

### `state_fidelity`

- **In plain words:** Tells you how much two quantum states look alike. A value of 1 means equal states. A value of 0 means states that cannot be mixed up.
- **Call:** `def state_fidelity(d: int, rho: Cs, sigma: Cs) -> float`. The `_f32` form, `state_fidelity_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the state size, a count from 1 to 16 | a count from 1 to 16 |
  | `rho` | `Cs` | none | the first state, `d * d` complex numbers, Hermitian, row by row | Its trace is 1 and it has no negative eigenvalue |
  | `sigma` | `Cs` | none | the second state, in the same form | none |

- **Result:** `float`. The fidelity, a number from 0 to 1, with no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is outside 1 to 16; `rho` or `sigma` has the wrong length, has a number that is not finite, is not Hermitian, has a trace that is not near 1 or has a negative eigenvalue The function checks `rho` first. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the numeric method does not finish. Check that the input is a valid matrix of a sensible size, and try other values.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.state_fidelity(2, [1, 0, 0, 0], [0.5, 0, 0, 0.5])
print(f"{result:.6f}")
```

Output:

```text
0.500000
```

- **Method:** Uses the square root of `rho`, and the trace norm of the matrix that `sqrt(rho) sigma sqrt(rho)` gives.

### `weyl_channel_diamond`

- **In plain words:** Tells you how far apart two noisy channels are, when each channel applies one of `d * d` shift-and-phase operations at random. This is the form of a Pauli channel for a system of any size.
- **Call:** `def weyl_channel_diamond(d: int, p: Reals, q: Reals) -> float`. The `_f32` form, `weyl_channel_diamond_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the system size, a count from 1 to 16 | a count from 1 to 16; It is the dimension, and not the number of qubits |
  | `p` | `Reals` | none | `d * d` weights of the first channel, each from 0 to 1, with no unit | from 0 to 1; The weight of operation (`x`, `z`) is at index `x * d + z`. The sum must be 1; the function does not check it |
  | `q` | `Reals` | none | the weights of the second channel, in the same form | none |

- **Result:** `float`. The diamond distance, a number from 0 to 2, with no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is outside 1 to 16; `p` or `q` has the wrong length, or has a weight that is not finite or is outside 0 to 1. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.weyl_channel_diamond(2, [1, 0, 0, 0], [0.5, 0.5, 0, 0])
print(f"{result:.6f}")
```

Output:

```text
1.000000
```

- **Method:** An exact closed form for maps that are diagonal in the Weyl basis.

### `dephasing_diamond`

- **In plain words:** Tells you how far apart two dephasing channels are. A dephasing channel keeps the diagonal of a state and shrinks the rest, by a weight that you choose.
- **Call:** `def dephasing_diamond(d: int, p: float, q: float) -> float`. The `_f32` form, `dephasing_diamond_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the system size, a count from 1 to 16 | a count from 1 to 16; It is the dimension, and not the number of qubits |
  | `p` | `float` | none | the weight of the first channel, a finite number with no unit | none |
  | `q` | `float` | none | the weight of the second channel, in the same form | none |

- **Result:** `float`. The diamond distance, `2 |p - q| (d - 1) / d`, with no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is outside 1 to 16, or `p` or `q` is not finite. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.dephasing_diamond(2, 0.0, 1.0)
print(f"{result:.6f}")
```

Output:

```text
1.000000
```

- **Method:** The closed form `2 |p - q| (d - 1) / d`.

### `weyl_channel_choi`

- **In plain words:** Builds the Choi matrix of a channel that applies one of `d * d` shift-and-phase operations at random. Use it to feed the bounds functions.
- **Call:** `def weyl_channel_choi(d: int, p: Reals, out: OutCs) -> OutCs`. The `_f32` form, `weyl_channel_choi_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the system size, a count from 1 to 4 | a count from 1 to 4; It is the dimension, and not the number of qubits |
  | `p` | `Reals` | none | `d * d` weights, each from 0 to 1, with no unit | from 0 to 1; The weight of operation (`x`, `z`) is at index `x * d + z` |
  | `out` | `OutCs` | none | a writable list of at least `d^4` complex numbers | none |

- **Result:** `OutCs`. `out`, filled with the Choi matrix, row by row, with no scaling. Later entries stay as they were.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is outside 1 to 4; `p` has the wrong length, or has a weight that is not finite or is outside 0 to 1; or `out` is too short. The function checks the arguments in this order. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.weyl_channel_choi(2, [0.5, 0.5, 0, 0], [0j] * 16)
print([x.real for x in result])
```

Output:

```text
[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]
```

- **Method:** Sums the weights times the Choi matrices of the shift-and-phase operations.

### `pauli_twirl`

- **In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.
- **Call:** `def pauli_twirl(n: int, j: Cs, out: OutReals) -> OutReals`. The `_f32` form, `pauli_twirl_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | the number of qubits, 1 or 2 | 1 or 2 |
  | `j` | `Cs` | none | the Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers, where `d = 2^n` | none |
  | `out` | `OutReals` | none | room for at least `4^n` numbers | none |

- **Result:** `OutReals`. The probabilities in `out`, in the order I, X, Y, Z for each qubit. They have no unit. The function does not check that the channel is valid.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is not 1 or 2; `j` has the wrong length, a number that is not finite or is not Hermitian; or `out` is too short. Correct the argument that `error.name` names.

- **Example:**

```python
import math

import pyrmathdiamond as diamond

angle = 0.1
rz = [complex(math.cos(angle), -math.sin(angle)), 0, 0, complex(math.cos(angle), math.sin(angle))]
j = diamond.choi_of_unitary(2, rz, [0j] * 16)
result = diamond.pauli_twirl(1, j, [0.0] * 4)
print([round(x, 6) for x in result])
```

Output:

```text
[0.990033, 0.0, 0.0, 0.009967]
```

- **Method:** Projects the Choi matrix on each Pauli operation.

### `average_gate_fidelity`

- **In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.
- **Call:** `def average_gate_fidelity(d: int, j: Cs) -> float`. The `_f32` form, `average_gate_fidelity_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the system size, a count from 1 to 4 | a count from 1 to 4; It is the dimension, and not the number of qubits |
  | `j` | `Cs` | none | the Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers | none |

- **Result:** `float`. A number with no unit, up to 1. The function does not check that the channel is valid.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is outside 1 to 4; or `j` has the wrong length, a number that is not finite or is not Hermitian. Correct the argument that `error.name` names.

- **Example:**

```python
import math

import pyrmathdiamond as diamond

angle = 0.1
rz = [complex(math.cos(angle), -math.sin(angle)), 0, 0, complex(math.cos(angle), math.sin(angle))]
j = diamond.choi_of_unitary(2, rz, [0j] * 16)
result = diamond.average_gate_fidelity(2, j)
print(f"{result:.6f}")
```

Output:

```text
0.993356
```

- **Method:** Finds the process fidelity from the diagonal terms of `j`, then uses `(d * F + 1) / (d + 1)`.

### `pauli_transfer_matrix`

- **In plain words:** Writes a channel as a table that shows how it changes each Pauli direction (I, X, Y, Z). Use it to see the noise of a gate at a glance.
- **Call:** `def pauli_transfer_matrix(n: int, j: Cs, out: OutReals) -> OutReals`. The `_f32` form, `pauli_transfer_matrix_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | the number of qubits, 1 or 2 | 1 or 2 |
  | `j` | `Cs` | none | the Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers, where `d = 2^n` | The channel must keep the trace; the function does not check it |
  | `out` | `OutReals` | none | a writable list of at least `16^n` numbers | none |

- **Result:** `OutReals`. `out`, filled with the matrix row by row, with no unit. The order of rows and columns is I, X, Y, Z for each qubit. Later entries stay as they were.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is outside 1 to 2; `j` has the wrong length, has a number that is not finite or is not Hermitian; or `out` is too short. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

j = diamond.choi_of_unitary(2, [1, 0, 0, 1], [0j] * 16)
result = diamond.pauli_transfer_matrix(1, j, [0.0] * 16)
print(result)
```

Output:

```text
[1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
```

- **Method:** Takes the trace of each product of two Pauli operators with the Choi matrix, scaled by the size.

### `process_fidelity`

- **In plain words:** Tells you how close a channel is to doing nothing. A value of 1 means a perfect "do nothing" channel.
- **Call:** `def process_fidelity(d: int, j: Cs) -> float`. The `_f32` form, `process_fidelity_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the system size, a count from 1 to 4 | a count from 1 to 4; It is the dimension, and not the number of qubits |
  | `j` | `Cs` | none | the Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers | The channel must keep the trace; the function does not check it |

- **Result:** `float`. The process fidelity, a number with no unit. It is 1 for the identity channel.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `d` is outside 1 to 4, or `j` has the wrong length, has a number that is not finite or is not Hermitian. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

j = diamond.choi_of_unitary(2, [1, 0, 0, 1], [0j] * 16)
result = diamond.process_fidelity(2, j)
print(f"{result:.6f}")
```

Output:

```text
1.000000
```

- **Method:** The sum of the entries `J[(i d + i), (j d + j)]` divided by `d^2`.

### `unitarity`

- **In plain words:** Tells you how much a channel keeps a system pure. A value of 1 means a perfect gate. Noise makes the value smaller.
- **Call:** `def unitarity(n: int, j: Cs) -> float`. The `_f32` form, `unitarity_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | the number of qubits, 1 or 2 | 1 or 2 |
  | `j` | `Cs` | none | the Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers, where `d = 2^n` | The channel must keep the trace; the function does not check it |

- **Result:** `float`. The unitarity, a number with no unit. It is 1 for a unitary channel.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is outside 1 to 2, or `j` has the wrong length, has a number that is not finite or is not Hermitian. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

j = diamond.choi_of_unitary(2, [1, 0, 0, 1], [0j] * 16)
result = diamond.unitarity(1, j)
print(f"{result:.6f}")
```

Output:

```text
1.000000
```

- **Method:** The sum of the squares of the non-identity entries of the Pauli transfer matrix, divided by `d^2 - 1`.

### `unitary_diamond_from_phases`

- **In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.
- **Call:** `def unitary_diamond_from_phases(phases: Reals) -> float`. The `_f32` form, `unitary_diamond_from_phases_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `phases` | `Reals` | radians | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate | 1 to 16 finite angles; Their order and a common shift do not matter |

- **Result:** `float`. The diamond distance, a number from 0 to 2, with no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `phases` is empty, has more than 16 values, or has a value that is not finite. Correct the argument that `error.name` names.

- **Example:**

```python
import math

import pyrmathdiamond as diamond

result = diamond.unitary_diamond_from_phases([0.0, math.pi / 4])
print(f"{result:.6f}")
```

Output:

```text
0.765367
```

- **Method:** Finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

### `unitary_diamond_qubit`

- **In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.
- **Call:** `def unitary_diamond_qubit(u: Cs, v: Cs) -> float`. The `_f32` form, `unitary_diamond_qubit_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Cs` | none | the first gate, 4 complex numbers (a 2 by 2 matrix, row by row), finite and unitary within 2^-12 per entry | none |
  | `v` | `Cs` | none | the second gate, in the same form | none |

- **Result:** `float`. The diamond distance, a number from 0 to 2, with no unit. A global phase does not change it.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. The function checks `u` first. Correct the argument that `error.name` names.

- **Example:**

```python
import cmath
import math

import pyrmathdiamond as diamond

T = [1, 0, 0, cmath.exp(1j * math.pi / 4)]
result = diamond.unitary_diamond_qubit([1, 0, 0, 1], T)
print(f"{result:.6f}")
```

Output:

```text
0.765367
```

- **Method:** Forms `W`, the conjugate transpose of `u` times `v`, and uses the gap of its two eigenvalues, with a stable formula.

### `unitary_discrimination_from_phases`

- **In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.
- **Call:** `def unitary_discrimination_from_phases(prior: float, phases: Reals) -> float`. The `_f32` form, `unitary_discrimination_from_phases_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `prior` | `float` | none | the first guess for the first gate, a finite number from 0 to 1 | from 0 to 1 |
  | `phases` | `Reals` | radians | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate | 1 to 16 finite angles |

- **Result:** `float`. The best success probability, from 0 to 1. For equal gates, it is the larger of the prior and 1 minus the prior.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `prior` is not finite or is outside 0 to 1; or `phases` is empty, has more than 16 values, or has a value that is not finite. Correct the argument that `error.name` names.

- **Example:**

```python
import math

import pyrmathdiamond as diamond

result = diamond.unitary_discrimination_from_phases(0.5, [0.0, math.pi / 4])
print(f"{result:.6f}")
```

Output:

```text
0.691342
```

- **Method:** A formula from the prior and the sine of half of the shortest arc that holds the phases.

### `unitary_discrimination_qubit`

- **In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.
- **Call:** `def unitary_discrimination_qubit(prior: float, u: Cs, v: Cs) -> float`. The `_f32` form, `unitary_discrimination_qubit_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `prior` | `float` | none | the first guess for the first gate, a finite number from 0 to 1 | from 0 to 1 |
  | `u` | `Cs` | none | the first gate, 4 complex numbers (a 2 by 2 matrix, row by row), unitary within 2^-12 per entry | none |
  | `v` | `Cs` | none | the second gate, in the same form | none |

- **Result:** `float`. The best success probability, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `prior` is not finite or is outside 0 to 1; or `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. Correct the argument that `error.name` names.

- **Example:**

```python
import cmath
import math

import pyrmathdiamond as diamond

T = [1, 0, 0, cmath.exp(1j * math.pi / 4)]
result = diamond.unitary_discrimination_qubit(0.5, [1, 0, 0, 1], T)
print(f"{result:.6f}")
```

Output:

```text
0.691342
```

- **Method:** The same formula as for phases, with the half gap of the two eigenvalues of the conjugate of `u` times `v`.

### `unitary_diamond_copies_from_phases`

- **In plain words:** Tells you how far apart two gates are when you can use the gate several times at once. More copies make the gates easier to tell apart.
- **Call:** `def unitary_diamond_copies_from_phases(phases: Reals, copies: int) -> float`. The `_f32` form, `unitary_diamond_copies_from_phases_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `phases` | `Reals` | radians | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate | 1 to 16 finite angles |
  | `copies` | `int` | none | the number of uses, a whole number of 1 or more | 1 or more |

- **Result:** `float`. The diamond distance, a number from 0 to 2, with no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `phases` is empty, has more than 16 numbers or has a number that is not finite; or `copies` is 0. The function checks `phases` first. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.unitary_diamond_copies_from_phases([0.0, 0.5], 3)
print(f"{result:.6f}")
```

Output:

```text
1.363278
```

- **Method:** `2 sin(N a / 2)` when `N a` is below pi, and 2 otherwise. Here `N` is `copies`, and `a` is the shortest arc that holds the phases.

### `unitary_discrimination_copies_from_phases`

- **In plain words:** Gives the best chance to tell two gates apart when you use the gate several times at once.
- **Call:** `def unitary_discrimination_copies_from_phases(prior: float, phases: Reals, copies: int) -> float`. The `_f32` form, `unitary_discrimination_copies_from_phases_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `prior` | `float` | none | the first guess for the first gate, a finite number from 0 to 1 | from 0 to 1 |
  | `phases` | `Reals` | radians | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate | 1 to 16 finite angles |
  | `copies` | `int` | none | the number of uses, a whole number of 1 or more | 1 or more |

- **Result:** `float`. The success probability, a number from 0 to 1, with no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `prior` is not finite or is outside 0 to 1; `phases` is empty, has more than 16 numbers or has a number that is not finite; or `copies` is 0. The function checks the arguments in this order. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.unitary_discrimination_copies_from_phases(0.5, [0.0, 0.5], 3)
print(f"{result:.6f}")
```

Output:

```text
0.840819
```

- **Method:** The exact optimal probability, from the diamond distance for the copy count.

### `copies_for_perfect_discrimination`

- **In plain words:** Tells you how many uses of the gate you need to tell two gates apart without error.
- **Call:** `def copies_for_perfect_discrimination(phases: Reals) -> int`. The `_f32` form, `copies_for_perfect_discrimination_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `phases` | `Reals` | radians | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate | 1 to 16 finite angles |

- **Result:** `int`. The smallest number of copies `N` that tells the gates apart for sure. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `phases` is empty, has more than 16 numbers or has a number that is not finite. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the phases are all equal, or the count is too large for a 32-bit integer. Give phases that differ, or that spread more.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.copies_for_perfect_discrimination([0.0, 1.0])
print(result)
```

Output:

```text
4
```

- **Method:** The smallest `N` with `N a >= pi`, where `a` is the shortest arc that holds the phases.

### `pauli_channel_discrimination`

- **In plain words:** Gives the best chance to tell two Pauli channels apart.
- **Call:** `def pauli_channel_discrimination(prior: float, n: int, p: Reals, q: Reals) -> float`. The `_f32` form, `pauli_channel_discrimination_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `prior` | `float` | none | the first guess for the first channel, a finite number from 0 to 1 | from 0 to 1 |
  | `n` | `int` | none | the number of qubits, a count from 1 to 4 | a count from 1 to 4 |
  | `p` | `Reals` | none | `4^n` probabilities of the first channel, each from 0 to 1, in the order I, X, Y, Z for each qubit | from 0 to 1 |
  | `q` | `Reals` | none | the probabilities of the second channel, in the same form | none |

- **Result:** `float`. The success probability, a number from 0 to 1, with no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `prior` is not finite or is outside 0 to 1; `n` is outside 1 to 4; or `p` or `q` has the wrong length or a number outside 0 to 1. The function checks the arguments in this order. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.pauli_channel_discrimination(0.5, 1, [1, 0, 0, 0], [0.9, 0.1, 0, 0])
print(f"{result:.6f}")
```

Output:

```text
0.550000
```

- **Method:** `min(1, (1 + sum |w p_k - (1 - w) q_k|) / 2)`, where `w` is `prior`.

### `depolarizing_discrimination`

- **In plain words:** Gives the best chance to tell two depolarizing channels apart.
- **Call:** `def depolarizing_discrimination(prior: float, d: int, p: float, q: float) -> float`. The `_f32` form, `depolarizing_discrimination_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `prior` | `float` | none | the first guess for the first channel, a finite number from 0 to 1 | from 0 to 1 |
  | `d` | `int` | none | the system size, a count from 1 to 16 | a count from 1 to 16; It is the dimension, and not the number of qubits |
  | `p` | `float` | none | the weight of the first channel, a finite number with no unit | none |
  | `q` | `float` | none | the weight of the second channel, in the same form | none |

- **Result:** `float`. The success probability, a number from 0 to 1, with no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `prior` is not finite or is outside 0 to 1; `d` is outside 1 to 16; or `p` or `q` is not valid. The function checks the arguments in this order. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.depolarizing_discrimination(0.5, 2, 0.1, 0.2)
print(f"{result:.6f}")
```

Output:

```text
0.537500
```

- **Method:** The exact optimal probability for two depolarizing channels.

### `qubit_ptm_discrimination`

- **In plain words:** Gives the best chance to tell two one-qubit channels apart, when you know the X, Y and Z entries of each channel.
- **Call:** `def qubit_ptm_discrimination(prior: float, a: Reals, b: Reals) -> float`. The `_f32` form, `qubit_ptm_discrimination_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `prior` | `float` | none | the first guess for the first channel, a finite number from 0 to 1 | from 0 to 1 |
  | `a` | `Reals` | none | three finite numbers for the X, Y and Z entries of the first channel, with no unit | The identity entry is always 1 |
  | `b` | `Reals` | none | three numbers for the second channel, in the same form | none |

- **Result:** `float`. The success probability, a number from 0 to 1, with no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `prior` is not finite or is outside 0 to 1; or `a` or `b` has a length other than 3 or a number that is not finite. The function checks the arguments in this order. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathdiamond as diamond

result = diamond.qubit_ptm_discrimination(0.5, [1.0, 1.0, 1.0], [0.9, 0.9, 1.0])
print(f"{result:.6f}")
```

Output:

```text
0.525000
```

- **Method:** The exact optimal probability from the transfer-matrix diagonals of the two channels.

### `diamond_lower_at`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.
- **Call:** `def diamond_lower_at(d_in: int, d_out: int, j: Cs, sigma: Cs) -> float`. The `_f32` form, `diamond_lower_at_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d_in` | `int` | none | the input size, a count from 1 to 16 | a count from 1 to 16 |
  | `d_out` | `int` | none | the output size, a count from 1 to 16 | a count from 1 to 16; The product `d_in * d_out` is at most 16 |
  | `j` | `Cs` | none | the Hermitian Choi matrix of the difference, `(d_in * d_out)^2` complex numbers | none |
  | `sigma` | `Cs` | none | the input state, `d_in * d_in` complex numbers, Hermitian, with trace 1 within 2^-12 and no negative eigenvalue | none |

- **Result:** `float`. One number with no unit. It is a lower limit; it can be below the true value.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a size is out of range; `j` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; the trace of `sigma` is not 1 within 2^-12; `sigma` has a clearly negative eigenvalue. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the numeric method does not finish. Check that the input is a valid matrix of a sensible size, and try other values.

- **Example:**

```python
import cmath
import math

import pyrmathdiamond as diamond

T = [1, 0, 0, cmath.exp(1j * math.pi / 4)]
ident = diamond.choi_of_unitary(2, [1, 0, 0, 1], [0j] * 16)
tgate = diamond.choi_of_unitary(2, T, [0j] * 16)
diff = [x - y for x, y in zip(ident, tgate)]
result = diamond.diamond_lower_at(2, 2, diff, [0.5, 0, 0, 0.5])
print(f"{result:.6f}")
```

Output:

```text
0.765367
```

- **Method:** Takes the trace norm of the output of `j` with the square root of `sigma` on both sides of the input part.

### `diamond_lower_product`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.
- **Call:** `def diamond_lower_product(d_in: int, d_out: int, j: Cs, ket: Cs) -> float`. The `_f32` form, `diamond_lower_product_f32`, has the same arguments and rounds them to binary32 before it calculates.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d_in` | `int` | none | the input size, a count from 1 to 16 | a count from 1 to 16 |
  | `d_out` | `int` | none | the output size, a count from 1 to 16 | a count from 1 to 16; The product `d_in * d_out` is at most 16 |
  | `j` | `Cs` | none | the Hermitian Choi matrix of the difference, `(d_in * d_out)^2` complex numbers | none |
  | `ket` | `Cs` | none | `d_in` complex amplitudes, finite, with squared length 1 within 2^-12 | none |

- **Result:** `float`. One number with no unit. It is a lower limit; it can be below the true value.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a size is out of range; `j` has the wrong length, a number that is not finite or is not Hermitian; `ket` has the wrong length, a number that is not finite or a squared length that is not 1 within 2^-12. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`): the numeric method does not finish. Check that the input is a valid matrix of a sensible size, and try other values.

- **Example:**

```python
import cmath
import math

import pyrmathdiamond as diamond

T = [1, 0, 0, cmath.exp(1j * math.pi / 4)]
ident = diamond.choi_of_unitary(2, [1, 0, 0, 1], [0j] * 16)
tgate = diamond.choi_of_unitary(2, T, [0j] * 16)
diff = [x - y for x, y in zip(ident, tgate)]
result = diamond.diamond_lower_product(2, 2, diff, [1, 0])
print(f"{result:.6f}")
```

Output:

```text
0.000000
```

- **Method:** Forms the output matrix for the input `ket` and takes its trace norm.

## Errors

A failed call raises a subclass of `DiamondError`. The package has these classes:

- `InvalidInputError`: an input is invalid. It is also a `ValueError`.
- `NoValueError`: the numeric method gives no value. It is also an `ArithmeticError`.
- `NullPointerError`: the native code got a null pointer. It does not occur in normal use.
- `PanicError`: the native code stopped with a panic, and the package caught it.
- `UnknownError`: the package does not know the kind of error.
- `LibraryNotFoundError`: an `OSError`. The package raises it when no native code loads.

Each `DiamondError` has these attributes that you can read:

- `kind_name`: the kind of error, as text, for example `invalid_input`.
- `name`: the name of the argument that caused the error.
- `position`: the position of that argument, from 0, or `None`.
- `reason`: the cause, as text.
- `expected`, `found`, `index`, `expected_value` and `found_value`: numbers that give detail, or `None`.
- `kind`: the kind of error as a number. `status`: the full status code.

An argument of the wrong type can raise `TypeError`. A number that is too large for an integer can raise `OverflowError`.

```python
import pyrmathdiamond as diamond

try:
    diamond.helstrom_success(2, 1.5, [1, 0, 0, 0], [0, 0, 0, 1])
except diamond.InvalidInputError as error:
    print(error.kind_name, error.name, error.position)
except diamond.NoValueError as error:
    print("no value:", error.reason)
```

Output:

```text
invalid_input prior 1
```

## Number types

- Dimensions and counts are Python `int` values.
- Real inputs (`Reals`) are sequences of numbers, such as a `list` of `float` values.
- Complex inputs (`Cs`) are sequences that Python can turn into `complex` values. Plain numbers are fine.
- A matrix is a flat list, row by row (row-major). A matrix of size `d` has `d * d` entries.
- An output list (`OutReals` or `OutCs`) is a list that you supply and that you can change. The function fills it and returns it. A list that is longer than needed keeps its other entries.
- A function with the suffix `_f32` rounds its inputs to binary32 (single precision). It returns the results as Python `float` or `complex` values.
- Complex numbers use the Python form, for example `1 + 2j`.
- The largest system has 16 levels. For a channel, `d_in * d_out` is at most 16.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-diamond/blob/main/docs/validation-report.json) lists what was compared. It covers 23 functions of the Rust core, for both `f32` and `f64`. Each result was compared with an independent calculation in numpy `float64`. The report records the largest difference, in units of `eps*scale`. Here `eps` is `2^-52` for `f64` and `2^-23` for `f32`.

- The largest difference found is 9.549 for `f64` and 7.634 for `f32`.
- The largest limit of a function is 128 for `f64` and 64 for `f32`.

These limits apply to the test cases only. They are not general error guarantees.

## Release notes

- **Unreleased:** this page now explains each function, with its inputs, result, errors and an example.
- **0.1.1 (2026-12-11):** first Python release, on PyPI as `pyrmathdiamond`. It has Python bindings for the 23 functions of the crate root, with a checked example, and the Python guide `docs/python.md`.

The [full change log](https://github.com/ricemath/ricemath-diamond/blob/main/CHANGELOG.md) lists the changes of every language.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-diamond/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
