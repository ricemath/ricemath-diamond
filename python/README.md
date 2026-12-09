# pyrmathdiamond

`pyrmathdiamond` calculates diamond-norm distances between quantum channels, and bounds on the diamond norm.
It also calculates the best success probability to tell two states or channels apart.
It is for engineers and scientists who compare quantum gates and noise models in Python.
It uses closed forms for unitary eigenphases, Pauli-diagonal formulas, Helstrom discrimination and the cyclic complex Jacobi method.

## Install

```sh
pip install pyrmathdiamond
```

Read the [install guide](https://github.com/ricemath/ricemath-diamond/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-diamond/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-diamond/blob/main/docs/python-notes.md).

- Python: CPython 3.11 or later (`requires-python = ">=3.11"`).
- Linux wheels: x86_64 and aarch64, for manylinux and musllinux.
- macOS wheels: x86_64 and arm64.
- Windows wheels: x86-64.

A wheel has no runtime dependency.
It holds a compiled module that contains the Rust code.

## Example

This example compares the identity channel with a T gate.
The phases are in radians.
The prior probability of each channel is 0.5.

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

The distance is the full diamond norm of the difference.
It has no factor of one half.

## What you can calculate

Each function below uses `f64`.
Add the suffix `_f32` to the name for the `f32` form.

- Unitary channels: `unitary_diamond_from_phases` (distance from eigenphases), `unitary_diamond_qubit` (distance of two qubit gates).
- Pauli and Weyl noise: `pauli_diagonal_diamond` (norm), `pauli_channel_diamond`, `qubit_ptm_diamond`, `depolarizing_diamond`, `dephasing_diamond`, `weyl_channel_diamond` (distances).
- General channels: `diamond_bounds` (norm bounds), `diamond_distance_bounds` (distance bounds), `diamond_lower_at`, `diamond_lower_product` (lower bounds at your input).
- Discrimination: `helstrom_success` (two states), `unitary_discrimination_from_phases`, `unitary_discrimination_qubit`, `pauli_channel_discrimination`, `depolarizing_discrimination`, `qubit_ptm_discrimination` (two channels).
- Many copies of a unitary: `unitary_diamond_copies_from_phases` (distance), `unitary_discrimination_copies_from_phases` (success), `copies_for_perfect_discrimination` (copy count).
- Channel matrices: `choi_from_kraus`, `choi_of_unitary`, `weyl_channel_choi` (Choi matrices), `choi_output_trace` (partial trace), `pauli_transfer_matrix`.
- Channel quality: `pauli_twirl` (Pauli probabilities), `average_gate_fidelity`, `process_fidelity`, `unitarity`.
- Matrices and states: `hermitian_eigenvalues`, `hermitian_eigen`, `psd_sqrt` (square root), `trace_norm`, `operator_norm`, `schatten_norm`, `state_fidelity`.

The [Python guide](https://github.com/ricemath/ricemath-diamond/blob/main/docs/python.md) gives the arguments and results of each function.

## Errors and number types

A failed calculation raises a subclass of `DiamondError`:

- `InvalidInputError`: an input is invalid. It is also a `ValueError`.
- `NoValueError`: the numeric method gives no value. It is also an `ArithmeticError`.
- `NullPointerError`: a required pointer of the native code was null.
- `PanicError`: the package caught a native panic.
- `UnknownError`: the package does not know the error kind.

`LibraryNotFoundError` is an `OSError`.
The package raises it when no compiled module is present and no shared library loads.
An argument of the wrong type or size can raise `TypeError`, `ValueError` or `OverflowError`.

Dimensions and counts are Python `int` values.
Real inputs are sequences of numbers.
Complex inputs are sequences that Python can convert to `complex`.
A matrix is a flat list in row-major order.
For an array result, you supply a writable list, and the function fills and returns it.
An `_f32` function rounds the inputs to binary32.
It returns the binary32 results as Python `float` or `complex` values.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-diamond/blob/main/docs/validation-report.json) covers 23 functions of the Rust crate, for `f32` and `f64`.
It compares them with numpy `float64` values and records the worst difference in `eps*scale` units.
Here `eps` is `2^-52` for `f64` and `2^-23` for `f32`.
The largest worst difference is 9.549 for `f64` and 7.634 for `f32`.
The largest limit of a function is 128 for `f64` and 64 for `f32`.
These limits apply to the test cases only, and are not general error guarantees.

## Rust core

The package calls the Rust crate [`ricemath-diamond`](https://crates.io/crates/ricemath-diamond).
The crate does every numerical calculation.

## Licence

`MIT OR Apache-2.0`
