# ricemath.diamond, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)

`ricemath.diamond` finds how different two quantum channels are. It gives a number that says how easily a test can tell two channels apart. A channel is a process that changes a small quantum system, such as a gate or a noisy wire. A small number means that the channels look alike. A large number means that a test can tell them apart almost every time.

## Install

The package is in this repository and in no package registry. Build it from a checkout.

- **Supported:** Octave 8 or later on Linux with a C compiler, Rust and Python 3. MATLAB builds the same gateway with `mex`; it was not run, because no MATLAB licence was available.
- **Command (Octave, in the repository root):** `nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-diamond-capi`, then the `mkoctfile --mex` command in the Technical notes.
- **Import line:** `addpath('matlab/src', 'matlab/generated', 'target/matlab');`. Then call `ricemath.diamond.<name>(...)`.
- **Install as an Octave package:** `build_pkg` and `pkg install` (see the Technical notes).

## Quick start

A result and an error in one program:

```matlab
% EXAMPLE  Typical calls and the two-output error form of ricemath.diamond.
% Copyright (c) 2026 Kevin J. Rice

phases = ricemath.diamond.unitary_diamond_from_phases([0 pi / 4]);
fprintf('phases: %.12g\n', phases);
noise = ricemath.diamond.depolarizing_diamond(2, 0.1, 0.3);
fprintf('depolarizing: %.12g\n', noise);
a = [1 0 0 0 0 0 3 0];
values = ricemath.diamond.hermitian_eigenvalues(2, a);
fprintf('eigenvalues: %.12g %.12g\n', values);
norm = ricemath.diamond.trace_norm(2, a);
fprintf('trace norm: %.12g\n', norm);
noise32 = ricemath.diamond.depolarizing_discrimination(single(0.5), 2, 0.1, 0.3);
fprintf('single success: %.12g\n', noise32);
[unused, err] = ricemath.diamond.depolarizing_diamond(0, 0.1, 0.3);
fprintf('error: %.12g %s field=%s\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
phases: 0.76536686473
depolarizing: 0.3
eigenvalues: 1 3
trace norm: 4
single success: 0.574999988079
error: 257 invalid_input field=d
```

A call with one output raises an error. A call with two outputs returns the error as a value:

```octave
[~, err] = ricemath.diamond.trace_norm(0, [1 0]);
disp(err.identifier)
```

```text
ricemath:diamond:invalid_input
```

## Functions

All 37 functions are below. Click a name to go to its section.

- [`average_gate_fidelity`](#average_gate_fidelity)
- [`choi_from_kraus`](#choi_from_kraus)
- [`choi_of_unitary`](#choi_of_unitary)
- [`choi_output_trace`](#choi_output_trace)
- [`copies_for_perfect_discrimination`](#copies_for_perfect_discrimination)
- [`dephasing_diamond`](#dephasing_diamond)
- [`depolarizing_diamond`](#depolarizing_diamond)
- [`depolarizing_discrimination`](#depolarizing_discrimination)
- [`diamond_bounds`](#diamond_bounds)
- [`diamond_distance_bounds`](#diamond_distance_bounds)
- [`diamond_lower_at`](#diamond_lower_at)
- [`diamond_lower_product`](#diamond_lower_product)
- [`helstrom_success`](#helstrom_success)
- [`hermitian_eigen`](#hermitian_eigen)
- [`hermitian_eigenvalues`](#hermitian_eigenvalues)
- [`operator_norm`](#operator_norm)
- [`pauli_channel_diamond`](#pauli_channel_diamond)
- [`pauli_channel_discrimination`](#pauli_channel_discrimination)
- [`pauli_diagonal_diamond`](#pauli_diagonal_diamond)
- [`pauli_transfer_matrix`](#pauli_transfer_matrix)
- [`pauli_twirl`](#pauli_twirl)
- [`process_fidelity`](#process_fidelity)
- [`psd_sqrt`](#psd_sqrt)
- [`qubit_ptm_diamond`](#qubit_ptm_diamond)
- [`qubit_ptm_discrimination`](#qubit_ptm_discrimination)
- [`schatten_norm`](#schatten_norm)
- [`state_fidelity`](#state_fidelity)
- [`trace_norm`](#trace_norm)
- [`unitarity`](#unitarity)
- [`unitary_diamond_copies_from_phases`](#unitary_diamond_copies_from_phases)
- [`unitary_diamond_from_phases`](#unitary_diamond_from_phases)
- [`unitary_diamond_qubit`](#unitary_diamond_qubit)
- [`unitary_discrimination_copies_from_phases`](#unitary_discrimination_copies_from_phases)
- [`unitary_discrimination_from_phases`](#unitary_discrimination_from_phases)
- [`unitary_discrimination_qubit`](#unitary_discrimination_qubit)
- [`weyl_channel_choi`](#weyl_channel_choi)
- [`weyl_channel_diamond`](#weyl_channel_diamond)

### `average_gate_fidelity`

- **In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.
- **Call:** `ricemath.diamond.average_gate_fidelity(d, j)`. The second form `[out, err] = ricemath.diamond.average_gate_fidelity(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | real scalar | count | System dimension, integer 1..4. |
  | `j` | real vector, 2*d^4 numbers | none | Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: average gate fidelity. a number with no unit, up to 1. The function does not check that the channel is valid.
- **Errors:** `ricemath:diamond:invalid_input` when `d` is outside 1 to 4; or `j` has the wrong length, a number that is not finite or is not Hermitian. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.average_gate_fidelity(2, [1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0]);
disp(mat2str(out, 12))
```

```text
1
```

- **Method:** finds the process fidelity from the diagonal terms of `j`, then uses `(d * F + 1) / (d + 1)`.

### `choi_from_kraus`

- **In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.
- **Call:** `ricemath.diamond.choi_from_kraus(d_in, d_out, kraus)`. The second form `[out, err] = ricemath.diamond.choi_from_kraus(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d_in` | real scalar | count | Input dimension, integer 1..16; d_in*d_out at most 16. |
  | `d_out` | real scalar | count | Output dimension, integer 1..16. |
  | `kraus` | real vector, k*2*d_out*d_in numbers | none | Dimensionless finite complex operators, nonempty blocks of d_out*d_in entries; row-major range with interleaved real and imaginary numbers. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: `2*(d_in*d_out)^2` interleaved Choi entries. the Choi matrix in `out`, with no scaling. The function does not check that the channel keeps the trace.
- **Errors:** `ricemath:diamond:invalid_input` when `d_in` or `d_out` is out of range, or the product is more than 16; `kraus` is empty, has a length that is not a whole number of blocks, or has a number that is not finite; or `out` is too short. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.choi_from_kraus(2, 2, [1 0 0 0 0 0 1 0]);
disp(mat2str(out, 12))
```

```text
[1;0;0;0;0;0;1;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;1;0;0;0;0;0;1;0]
```

- **Method:** adds, for each Kraus block, the product of the block entries with the conjugate entries.

### `choi_of_unitary`

- **In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.
- **Call:** `ricemath.diamond.choi_of_unitary(d, u)`. The second form `[out, err] = ricemath.diamond.choi_of_unitary(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | real scalar | count | Dimension, integer 1..16 with d*d at most 16. |
  | `u` | real vector, 2*d*d numbers | none | Dimensionless finite unitary d*d complex entries, row-major range; interleaved real and imaginary numbers, unitarity tolerance 2^-12. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: `2*d^4` interleaved Choi entries. the Choi matrix in `out`, with no scaling. Its trace is `d`.
- **Errors:** `ricemath:diamond:invalid_input` when `d` is out of range, or `d * d` is more than 16; `u` has the wrong length, has a number that is not finite or is not unitary; or `out` is too short. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.choi_of_unitary(2, [1 0 0 0 0 0 -1 0]);
disp(mat2str(out, 12))
```

```text
[1;0;0;0;0;0;-1;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;-1;0;0;0;0;0;1;0]
```

- **Method:** the Kraus form with one block, `u`.

### `choi_output_trace`

- **In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.
- **Call:** `ricemath.diamond.choi_output_trace(d_in, d_out, j)`. The second form `[out, err] = ricemath.diamond.choi_output_trace(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d_in` | real scalar | count | Input dimension, integer 1..16; d_in*d_out at most 16. |
  | `d_out` | real scalar | count | Output dimension, integer 1..16. |
  | `j` | real vector, 2*(d_in*d_out)^2 numbers | none | Dimensionless finite (d_in*d_out)^2 complex entries, input-first row-major range; interleaved real and imaginary numbers, Hermiticity not required. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: `2*d_in^2` interleaved output-partial-trace entries. a `d_in` by `d_in` matrix in `out`. It is the identity for a Choi matrix with no scaling of a channel that keeps the trace.
- **Errors:** `ricemath:diamond:invalid_input` when `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length or a number that is not finite; or `out` is too short. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.choi_output_trace(2, 2, [1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0]);
disp(mat2str(out, 12))
```

```text
[1;0;0;0;0;0;1;0]
```

- **Method:** adds the entries of `j` that have the same output index.

### `copies_for_perfect_discrimination`

- **In plain words:** Gives integer copy count, in the selected floating class.
- **Call:** `ricemath.diamond.copies_for_perfect_discrimination(phases)`. The second form `[out, err] = ricemath.diamond.copies_for_perfect_discrimination(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `phases` | real vector, 1 to 16 numbers | radians | Range of 1..16 finite relative eigenphases in radians, any order. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: integer copy count, in the selected floating class. Positive integer channel-use count, at most 4294967295; #NUM! if none exists within that range.
- **Errors:** `ricemath:diamond:invalid_input` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.copies_for_perfect_discrimination([0 1]);
disp(mat2str(out, 12))
```

```text
4
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `dephasing_diamond`

- **In plain words:** Gives diamond distance.
- **Call:** `ricemath.diamond.dephasing_diamond(d, p, q)`. The second form `[out, err] = ricemath.diamond.dephasing_diamond(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | real scalar | count | Dimension, integer 1..16. |
  | `p` | real scalar | none | Finite dimensionless mixing weight; signed values accepted. |
  | `q` | real scalar | none | Finite dimensionless mixing weight; signed values accepted. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: diamond distance. Full dimensionless diamond distance.
- **Errors:** `ricemath:diamond:invalid_input` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.dephasing_diamond(2, 0.1, 0.3);
disp(mat2str(out, 12))
```

```text
0.2
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `depolarizing_diamond`

- **In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.
- **Call:** `ricemath.diamond.depolarizing_diamond(d, p, q)`. The second form `[out, err] = ricemath.diamond.depolarizing_diamond(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | real scalar | count | Dimension, integer 1..16. |
  | `p` | real scalar | none | Finite dimensionless mixing weight; signed values accepted. |
  | `q` | real scalar | none | Finite dimensionless mixing weight; signed values accepted. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: diamond distance. the diamond distance, with no unit. It is 0 when `d` is 1.
- **Errors:** `ricemath:diamond:invalid_input` when `d` is outside 1 to 16; or `p` or `q` is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.depolarizing_diamond(2, 0.1, 0.3);
disp(mat2str(out, 12))
```

```text
0.3
```

- **Method:** the formula 2 times `|p - q|` times `(d^2 - 1)` over `d^2`.

### `depolarizing_discrimination`

- **In plain words:** Gives success probability.
- **Call:** `ricemath.diamond.depolarizing_discrimination(prior, d, p, q)`. The second form `[out, err] = ricemath.diamond.depolarizing_discrimination(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `prior` | real scalar | none | Dimensionless finite prior in [0,1] for the first channel. |
  | `d` | real scalar | count | System dimension, integer 1..16. |
  | `p` | real scalar | none | Dimensionless finite mixing probability in [0,1]. |
  | `q` | real scalar | none | Dimensionless finite mixing probability in [0,1]. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: success probability. Dimensionless success probability in [0,1].
- **Errors:** `ricemath:diamond:invalid_input` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.depolarizing_discrimination(0.5, 2, 0.1, 0.3);
disp(mat2str(out, 12))
```

```text
0.575
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `diamond_bounds`

- **In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.
- **Call:** `ricemath.diamond.diamond_bounds(d_in, d_out, j)`. The second form `[out, err] = ricemath.diamond.diamond_bounds(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d_in` | real scalar | count | Input dimension, integer 1..16; d_in*d_out at most 16. |
  | `d_out` | real scalar | count | Output dimension, integer 1..16. |
  | `j` | real vector, 2*(d_in*d_out)^2 numbers | none | Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: `lower; upper` norm bounds. a `DiamondBounds` value with a `lower` and an `upper` number, with no unit. The two numbers can differ.
- **Errors:** `ricemath:diamond:invalid_input` when `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.diamond_bounds(2, 2, [1 0 0 0 0 0 -1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 -1 0 0 0 0 0 1 0]);
disp(mat2str(out, 12))
```

```text
[1;1]
```

- **Method:** the lower limit is the trace norm of `j` over `d_in`; the upper limit is the largest eigenvalue of the output trace of the absolute value of `j`, and never below the lower limit.

### `diamond_distance_bounds`

- **In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.
- **Call:** `ricemath.diamond.diamond_distance_bounds(d_in, d_out, j1, j2)`. The second form `[out, err] = ricemath.diamond.diamond_distance_bounds(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d_in` | real scalar | count | Input dimension, integer 1..16; d_in*d_out at most 16. |
  | `d_out` | real scalar | count | Output dimension, integer 1..16. |
  | `j1` | real vector, 2*(d_in*d_out)^2 numbers | none | Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range. |
  | `j2` | real vector, 2*(d_in*d_out)^2 numbers | none | Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: `lower; upper` distance bounds. a `DiamondBounds` value with a `lower` and an `upper` number, with no unit. Equal inputs give 0 and 0.
- **Errors:** `ricemath:diamond:invalid_input` when `d_in` or `d_out` is out of range, or the product is more than 16; `j1` or `j2` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.diamond_distance_bounds(2, 2, [1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0], [1 0 0 0 0 0 -1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 -1 0 0 0 0 0 1 0]);
disp(mat2str(out, 12))
```

```text
[2;2]
```

- **Method:** the bounds of `diamond_bounds` for the difference `j1 - j2`.

### `diamond_lower_at`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.
- **Call:** `ricemath.diamond.diamond_lower_at(d_in, d_out, j, sigma)`. The second form `[out, err] = ricemath.diamond.diamond_lower_at(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d_in` | real scalar | count | Input dimension, integer 1..16; d_in*d_out at most 16. |
  | `d_out` | real scalar | count | Output dimension, integer 1..16. |
  | `j` | real vector, 2*(d_in*d_out)^2 numbers | none | Finite Hermitian (d_in*d_out)^2 complex Choi entries, input-first row-major interleaved real/imaginary range. |
  | `sigma` | real vector, 2*d_in^2 numbers | none | Dimensionless d_in^2 finite Hermitian complex entries, interleaved range; trace 1 within 2^-12, eigenvalues at least -8*d_in*eps*max&#124;lambda&#124;. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: lower bound at the reference state. one number with no unit. It is a lower limit; it can be below the true value.
- **Errors:** `ricemath:diamond:invalid_input` when a size is out of range; `j` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; the trace of `sigma` is not 1 within 2^-12; `sigma` has a clearly negative eigenvalue; or the calculation does not finish. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.diamond_lower_at(2, 2, [1 0 0 0 0 0 -1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 -1 0 0 0 0 0 1 0], [0.5 0 0 0 0 0 0.5 0]);
disp(mat2str(out, 12))
```

```text
1
```

- **Method:** takes the trace norm of the output of `j` with the square root of `sigma` on both sides of the input part.

### `diamond_lower_product`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.
- **Call:** `ricemath.diamond.diamond_lower_product(d_in, d_out, j, ket)`. The second form `[out, err] = ricemath.diamond.diamond_lower_product(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d_in` | real scalar | count | Input dimension, integer 1..16; d_in*d_out at most 16. |
  | `d_out` | real scalar | count | Output dimension, integer 1..16. |
  | `j` | real vector, 2*(d_in*d_out)^2 numbers | none | Finite Hermitian (d_in*d_out)^2 complex Choi entries, input-first row-major interleaved real/imaginary range. |
  | `ket` | real vector, 2*d_in numbers | none | Dimensionless d_in finite complex entries, interleaved range; squared norm 1 within 2^-12. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: lower bound at the product input. one number with no unit. It is a lower limit; it can be below the true value.
- **Errors:** `ricemath:diamond:invalid_input` when a size is out of range; `j` has the wrong length, a number that is not finite or is not Hermitian; `ket` has the wrong length, a number that is not finite or a squared length that is not 1 within 2^-12; or the calculation does not finish. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.diamond_lower_product(2, 2, [1 0 0 0 0 0 -1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 -1 0 0 0 0 0 1 0], [1 0 0 0]);
disp(mat2str(out, 12))
```

```text
1
```

- **Method:** forms the output matrix for the input `ket` and takes its trace norm.

### `helstrom_success`

- **In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.
- **Call:** `ricemath.diamond.helstrom_success(d, prior, rho, sigma)`. The second form `[out, err] = ricemath.diamond.helstrom_success(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | real scalar | count | Dimension, integer 1..16. |
  | `prior` | real scalar | none | Dimensionless prior for rho, finite in [0,1]. |
  | `rho` | real vector, 2*d*d numbers | none | Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. |
  | `sigma` | real vector, 2*d*d numbers | none | Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: success probability. the best success probability, a number from 0 to 1. Only the shape of the inputs is checked. You must give states with trace 1 and no negative eigenvalue.
- **Errors:** `ricemath:diamond:invalid_input` when `d` is outside 1 to 16; `prior` is not finite or is outside 0 to 1; `rho` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.helstrom_success(2, 0.5, [1 0 0 0 0 0 0 0], [0.5 0 0 0 0 0 0.5 0]);
disp(mat2str(out, 12))
```

```text
0.75
```

- **Method:** the Helstrom formula, one half of 1 plus the trace norm of the weighted difference of the states, with a limit of 1.

### `hermitian_eigen`

- **In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.
- **Call:** `ricemath.diamond.hermitian_eigen(d, a)`. The second form `[out, err] = ricemath.diamond.hermitian_eigen(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | real scalar | count | Dimension, integer 1..16. |
  | `a` | real vector, 2*d*d numbers | unit of the matrix | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: `d` ascending eigenvalues, then `2*d*d` interleaved eigenvector entries. the eigenvalues in `values`, in rising order. Column `k` of `vectors` is the direction for `values[k]`. The directions have length 1 and are at right angles.
- **Errors:** `ricemath:diamond:invalid_input` when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` or `vectors` is too short; or the calculation does not finish. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.hermitian_eigen(2, [1 0 0 0 0 0 3 0]);
disp(mat2str(out, 12))
```

```text
[1;3;1;0;0;0;0;0;1;0]
```

- **Method:** Jacobi rotations on the lower triangle of the matrix, with the rotations collected for the vectors.

### `hermitian_eigenvalues`

- **In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"
- **Call:** `ricemath.diamond.hermitian_eigenvalues(d, a)`. The second form `[out, err] = ricemath.diamond.hermitian_eigenvalues(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | real scalar | count | Dimension, integer 1..16. |
  | `a` | real vector, 2*d*d numbers | unit of the matrix | Finite Hermitian d*d complex entries, row-major range of interleaved real and imaginary numbers; only the lower triangle and real diagonal are used after validation. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: `d` ascending eigenvalues. the eigenvalues in `values`, in rising order, in the unit of `a`.
- **Errors:** `ricemath:diamond:invalid_input` when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` is too short; or the calculation does not finish. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.hermitian_eigenvalues(2, [1 0 0 0 0 0 3 0]);
disp(mat2str(out, 12))
```

```text
[1;3]
```

- **Method:** Jacobi rotations on the lower triangle of the matrix.

### `operator_norm`

- **In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.
- **Call:** `ricemath.diamond.operator_norm(d, a)`. The second form `[out, err] = ricemath.diamond.operator_norm(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | real scalar | count | Dimension, integer 1..16. |
  | `a` | real vector, 2*d*d numbers | unit of the matrix | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: Hermitian operator norm. one number, 0 or more, in the unit of `a`.
- **Errors:** `ricemath:diamond:invalid_input` when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.operator_norm(2, [1 0 0 0 0 0 3 0]);
disp(mat2str(out, 12))
```

```text
3
```

- **Method:** takes the largest absolute value of the eigenvalues.

### `pauli_channel_diamond`

- **In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.
- **Call:** `ricemath.diamond.pauli_channel_diamond(n, p, q)`. The second form `[out, err] = ricemath.diamond.pauli_channel_diamond(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | real scalar | count | Qubit count, integer 1..4. |
  | `p` | real vector, 4^n numbers | none | 4^n Dimensionless probabilities in [0,1]; normalized sum is a precondition. Base-4 I,X,Y,Z; first qubit most significant. |
  | `q` | real vector, 4^n numbers | none | 4^n Dimensionless probabilities in [0,1]; normalized sum is a precondition. Same Pauli order as p. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: diamond distance. the diamond distance, with no unit. It is the sum of `|p - q|` over all entries. The sums of `p` and `q` are not checked.
- **Errors:** `ricemath:diamond:invalid_input` when `n` is outside 1 to 4; or `p` or `q` has a length other than `4^n`, a number that is not finite, or a number outside 0 to 1. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.pauli_channel_diamond(1, [1 0 0 0], [0.5 0.5 0 0]);
disp(mat2str(out, 12))
```

```text
1
```

- **Method:** sums the absolute differences of the probabilities.

### `pauli_channel_discrimination`

- **In plain words:** Gives success probability.
- **Call:** `ricemath.diamond.pauli_channel_discrimination(prior, n, p, q)`. The second form `[out, err] = ricemath.diamond.pauli_channel_discrimination(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `prior` | real scalar | none | Dimensionless finite prior in [0,1] for the first channel. |
  | `n` | real scalar | count | Qubit count, integer 1..4. |
  | `p` | real vector, 4^n numbers | none | Range of 4^n dimensionless probabilities in [0,1], normalized sum assumed; base-4 I,X,Y,Z, first qubit most significant. |
  | `q` | real vector, 4^n numbers | none | Range of 4^n dimensionless probabilities in [0,1], normalized sum assumed; base-4 I,X,Y,Z, first qubit most significant. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: success probability. Dimensionless success probability in [0,1].
- **Errors:** `ricemath:diamond:invalid_input` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.pauli_channel_discrimination(0.5, 1, [1 0 0 0], [0.5 0.5 0 0]);
disp(mat2str(out, 12))
```

```text
0.75
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `pauli_diagonal_diamond`

- **In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.
- **Call:** `ricemath.diamond.pauli_diagonal_diamond(n, c)`. The second form `[out, err] = ricemath.diamond.pauli_diagonal_diamond(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | real scalar | count | Qubit count, integer 1..4. |
  | `c` | real vector, 4^n numbers | none | 4^n finite dimensionless signed coefficients, base-4 I,X,Y,Z; first qubit most significant. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: diamond norm. the sum of the absolute values of the weights, with no unit.
- **Errors:** `ricemath:diamond:invalid_input` when `n` is outside 1 to 4; or `c` has a length other than `4^n` or a number that is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.pauli_diagonal_diamond(1, [1 0.9 0.9 0.8]);
disp(mat2str(out, 12))
```

```text
3.6
```

- **Method:** sums the absolute values of the weights.

### `pauli_transfer_matrix`

- **In plain words:** Gives `(4^n)^2` real row-major PTM entries.
- **Call:** `ricemath.diamond.pauli_transfer_matrix(n, j)`. The second form `[out, err] = ricemath.diamond.pauli_transfer_matrix(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | real scalar | count | Qubit count, integer 1..2. |
  | `j` | real vector, 2*16^n numbers | none | Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: `(4^n)^2` real row-major PTM entries. Dimensionless row-major column of 16^n entries, base-4 I,X,Y,Z with first qubit most significant.
- **Errors:** `ricemath:diamond:invalid_input` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.pauli_transfer_matrix(1, [1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0]);
disp(mat2str(out, 12))
```

```text
[1;0;0;0;0;1;0;0;0;0;1;0;0;0;0;1]
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `pauli_twirl`

- **In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.
- **Call:** `ricemath.diamond.pauli_twirl(n, j)`. The second form `[out, err] = ricemath.diamond.pauli_twirl(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | real scalar | count | Qubit count, integer 1..2. |
  | `j` | real vector, 2*16^n numbers | none | Finite Hermitian 16^n complex entries, input-first interleaved range; trace 2^n for channels. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: `4^n` real Pauli probabilities. the probabilities in `out`, in the order I, X, Y, Z for each qubit. They have no unit. The function does not check that the channel is valid.
- **Errors:** `ricemath:diamond:invalid_input` when `n` is not 1 or 2; `j` has the wrong length, a number that is not finite or is not Hermitian; or `out` is too short. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.pauli_twirl(1, [1 0 0 0 0 0 -1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 -1 0 0 0 0 0 1 0]);
disp(mat2str(out, 12))
```

```text
[0;0;0;1]
```

- **Method:** projects the Choi matrix on each Pauli operation.

### `process_fidelity`

- **In plain words:** Gives process fidelity.
- **Call:** `ricemath.diamond.process_fidelity(d, j)`. The second form `[out, err] = ricemath.diamond.process_fidelity(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | real scalar | count | System dimension, integer 1..4. |
  | `j` | real vector, 2*d^4 numbers | none | Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: process fidelity. Dimensionless process fidelity; positivity and trace preservation are assumed.
- **Errors:** `ricemath:diamond:invalid_input` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.process_fidelity(2, [1 0 0 0 0 0 -1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 -1 0 0 0 0 0 1 0]);
disp(mat2str(out, 12))
```

```text
0
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `psd_sqrt`

- **In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.
- **Call:** `ricemath.diamond.psd_sqrt(d, a)`. The second form `[out, err] = ricemath.diamond.psd_sqrt(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | real scalar | count | Dimension, integer 1..16. |
  | `a` | real vector, 2*d*d numbers | unit of the matrix | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. Eigenvalues below -8*d*eps*max&#124;lambda&#124; fail. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: `2*d*d` interleaved square-root entries. the root matrix in `out`. Its unit is the square root of the unit of `a`. Very small eigenvalues count as zero.
- **Errors:** `ricemath:diamond:invalid_input` when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `out` is too short; an eigenvalue is clearly negative; or the calculation does not finish. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.psd_sqrt(2, [4 0 0 0 0 0 9 0]);
disp(mat2str(out, 12))
```

```text
[2;0;0;0;0;0;3;0]
```

- **Method:** takes the eigenvalues and directions, then roots each eigenvalue and rebuilds the matrix.

### `qubit_ptm_diamond`

- **In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.
- **Call:** `ricemath.diamond.qubit_ptm_diamond(a, b)`. The second form `[out, err] = ricemath.diamond.qubit_ptm_diamond(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `a` | real vector, 3 numbers | none | Three finite dimensionless values in X,Y,Z order; positivity is not checked. |
  | `b` | real vector, 3 numbers | none | Three finite dimensionless values in X,Y,Z order; positivity is not checked. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: diamond distance. the diamond distance, with no unit. The function does not check that the channels are physical.
- **Errors:** `ricemath:diamond:invalid_input` when `a` or `b` has a length other than 3 or a number that is not finite. The function checks `a` first. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.qubit_ptm_diamond([0.9 0.9 0.8], [1 1 1]);
disp(mat2str(out, 12))
```

```text
0.2
```

- **Method:** turns each channel into four Pauli probabilities and sums their absolute differences.

### `qubit_ptm_discrimination`

- **In plain words:** Gives success probability.
- **Call:** `ricemath.diamond.qubit_ptm_discrimination(prior, a, b)`. The second form `[out, err] = ricemath.diamond.qubit_ptm_discrimination(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `prior` | real scalar | none | Dimensionless finite prior in [0,1] for the first channel. |
  | `a` | real vector, 3 numbers | none | Three finite dimensionless diagonal values in X,Y,Z order; complete positivity is assumed. |
  | `b` | real vector, 3 numbers | none | Three finite dimensionless diagonal values in X,Y,Z order; complete positivity is assumed. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: success probability. Dimensionless success probability in [0,1].
- **Errors:** `ricemath:diamond:invalid_input` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.qubit_ptm_discrimination(0.5, [0.9 0.9 0.8], [1 1 1]);
disp(mat2str(out, 12))
```

```text
0.55
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `schatten_norm`

- **In plain words:** Gives Hermitian Schatten p-norm.
- **Call:** `ricemath.diamond.schatten_norm(d, a, p)`. The second form `[out, err] = ricemath.diamond.schatten_norm(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | real scalar | count | Dimension, integer 1..16. |
  | `a` | real vector, 2*d*d numbers | unit of the matrix | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. |
  | `p` | real scalar | none | Dimensionless exponent, finite and at least 1. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: Hermitian Schatten p-norm. Nonnegative norm in units of a.
- **Errors:** `ricemath:diamond:invalid_input` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.schatten_norm(2, [1 0 0 0 0 0 3 0], 2);
disp(mat2str(out, 12))
```

```text
3.16227766017
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `state_fidelity`

- **In plain words:** Gives state fidelity.
- **Call:** `ricemath.diamond.state_fidelity(d, rho, sigma)`. The second form `[out, err] = ricemath.diamond.state_fidelity(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | real scalar | count | Dimension, integer 1..16. |
  | `rho` | real vector, 2*d*d numbers | none | Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. Positive semidefinite; trace within 1/4096 of 1. |
  | `sigma` | real vector, 2*d*d numbers | none | Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. Positive semidefinite; trace within 1/4096 of 1. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: state fidelity. Dimensionless squared fidelity in [0,1] up to rounding, without clamping.
- **Errors:** `ricemath:diamond:invalid_input` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.state_fidelity(2, [1 0 0 0 0 0 0 0], [0.5 0 0 0 0 0 0.5 0]);
disp(mat2str(out, 12))
```

```text
0.5
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `trace_norm`

- **In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.
- **Call:** `ricemath.diamond.trace_norm(d, a)`. The second form `[out, err] = ricemath.diamond.trace_norm(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | real scalar | count | Dimension, integer 1..16. |
  | `a` | real vector, 2*d*d numbers | unit of the matrix | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: Hermitian trace norm. one number, 0 or more, in the unit of `a`.
- **Errors:** `ricemath:diamond:invalid_input` when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.trace_norm(2, [1 0 0 0 0 0 3 0]);
disp(mat2str(out, 12))
```

```text
4
```

- **Method:** sums the absolute values of the eigenvalues.

### `unitarity`

- **In plain words:** Gives unitarity.
- **Call:** `ricemath.diamond.unitarity(n, j)`. The second form `[out, err] = ricemath.diamond.unitarity(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | real scalar | count | Qubit count, integer 1..2. |
  | `j` | real vector, 2*16^n numbers | none | Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: unitarity. Dimensionless unitarity, assuming a trace-preserving channel.
- **Errors:** `ricemath:diamond:invalid_input` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.unitarity(1, [1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0]);
disp(mat2str(out, 12))
```

```text
1
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `unitary_diamond_copies_from_phases`

- **In plain words:** Gives diamond distance.
- **Call:** `ricemath.diamond.unitary_diamond_copies_from_phases(phases, copies)`. The second form `[out, err] = ricemath.diamond.unitary_diamond_copies_from_phases(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `phases` | real vector, 1 to 16 numbers | radians | Range of 1..16 finite relative eigenphases in radians, any order. |
  | `copies` | real scalar | count | Positive integer channel-use count, 1..16777216 (wrapper limit). |

- **Result:** class `double`, or `single` when one input is `single`. Contents: diamond distance. Full dimensionless diamond distance in [0,2].
- **Errors:** `ricemath:diamond:invalid_input` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.unitary_diamond_copies_from_phases([0 1], 3);
disp(mat2str(out, 12))
```

```text
1.99498997321
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `unitary_diamond_from_phases`

- **In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.
- **Call:** `ricemath.diamond.unitary_diamond_from_phases(phases)`. The second form `[out, err] = ricemath.diamond.unitary_diamond_from_phases(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `phases` | real vector, 1 to 16 numbers | radians | Range of 1..16 finite relative eigenphases in radians, any order. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: diamond distance. the diamond distance, a number from 0 to 2, with no unit.
- **Errors:** `ricemath:diamond:invalid_input` when `phases` is empty, has more than 16 values, or has a value that is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.unitary_diamond_from_phases([0 1]);
disp(mat2str(out, 12))
```

```text
0.958851077208
```

- **Method:** finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

### `unitary_diamond_qubit`

- **In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.
- **Call:** `ricemath.diamond.unitary_diamond_qubit(u, v)`. The second form `[out, err] = ricemath.diamond.unitary_diamond_qubit(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `u` | real vector, 8 numbers | none | Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. |
  | `v` | real vector, 8 numbers | none | Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: diamond distance. the diamond distance, a number from 0 to 2, with no unit. A global phase does not change it.
- **Errors:** `ricemath:diamond:invalid_input` when `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. The function checks `u` first. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.unitary_diamond_qubit([1 0 0 0 0 0 1 0], [1 0 0 0 0 0 -1 0]);
disp(mat2str(out, 12))
```

```text
2
```

- **Method:** forms `W`, the conjugate transpose of `u` times `v`, and uses the gap of its two eigenvalues, with a stable formula.

### `unitary_discrimination_copies_from_phases`

- **In plain words:** Gives success probability.
- **Call:** `ricemath.diamond.unitary_discrimination_copies_from_phases(prior, phases, copies)`. The second form `[out, err] = ricemath.diamond.unitary_discrimination_copies_from_phases(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `prior` | real scalar | none | Dimensionless finite prior in [0,1] for the first channel. |
  | `phases` | real vector, 1 to 16 numbers | radians | Range of 1..16 finite relative eigenphases in radians, any order. |
  | `copies` | real scalar | count | Positive integer channel-use count, 1..16777216 (wrapper limit). |

- **Result:** class `double`, or `single` when one input is `single`. Contents: success probability. Dimensionless success probability in [0,1].
- **Errors:** `ricemath:diamond:invalid_input` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.unitary_discrimination_copies_from_phases(0.5, [0 1], 3);
disp(mat2str(out, 12))
```

```text
0.998747493302
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `unitary_discrimination_from_phases`

- **In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.
- **Call:** `ricemath.diamond.unitary_discrimination_from_phases(prior, phases)`. The second form `[out, err] = ricemath.diamond.unitary_discrimination_from_phases(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `prior` | real scalar | none | Dimensionless finite prior in [0,1] for the first channel. |
  | `phases` | real vector, 1 to 16 numbers | radians | Range of 1..16 finite relative eigenphases in radians, any order. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: success probability. the best success probability, from 0 to 1. For equal gates, it is the larger of the prior and 1 minus the prior.
- **Errors:** `ricemath:diamond:invalid_input` when `prior` is not finite or is outside 0 to 1; or `phases` is empty, has more than 16 values, or has a value that is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.unitary_discrimination_from_phases(0.5, [0 1]);
disp(mat2str(out, 12))
```

```text
0.739712769302
```

- **Method:** a formula from the prior and the sine of half of the shortest arc that holds the phases.

### `unitary_discrimination_qubit`

- **In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.
- **Call:** `ricemath.diamond.unitary_discrimination_qubit(prior, u, v)`. The second form `[out, err] = ricemath.diamond.unitary_discrimination_qubit(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `prior` | real scalar | none | Dimensionless finite prior in [0,1] for the first channel. |
  | `u` | real vector, 8 numbers | none | Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. |
  | `v` | real vector, 8 numbers | none | Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: success probability. the best success probability, from 0 to 1.
- **Errors:** `ricemath:diamond:invalid_input` when `prior` is not finite or is outside 0 to 1; or `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.unitary_discrimination_qubit(0.5, [1 0 0 0 0 0 1 0], [1 0 0 0 0 0 -1 0]);
disp(mat2str(out, 12))
```

```text
1
```

- **Method:** the same formula as for phases, with the half gap of the two eigenvalues of the conjugate of `u` times `v`.

### `weyl_channel_choi`

- **In plain words:** Gives `2*d^4` interleaved Choi entries.
- **Call:** `ricemath.diamond.weyl_channel_choi(d, p)`. The second form `[out, err] = ricemath.diamond.weyl_channel_choi(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | real scalar | count | Dimension, integer 1..4. |
  | `p` | real vector, d*d numbers | none | d*d finite dimensionless weights in [0,1], Weyl index x*d+z. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: `2*d^4` interleaved Choi entries. Dimensionless d^4 complex entries as an interleaved column.
- **Errors:** `ricemath:diamond:invalid_input` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.weyl_channel_choi(2, [0.7 0.1 0.1 0.1]);
disp(mat2str(out, 12))
```

```text
[0.8;0;0;0;0;0;0.6;-1.22464679915e-17;0;0;0.2;0;0;-1.22464679915e-17;0;0;0;0;0;1.22464679915e-17;0.2;0;0;0;0.6;1.22464679915e-17;0;0;0;0;0.8;0]
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `weyl_channel_diamond`

- **In plain words:** Gives diamond distance.
- **Call:** `ricemath.diamond.weyl_channel_diamond(d, p, q)`. The second form `[out, err] = ricemath.diamond.weyl_channel_diamond(...)` returns the error as a value.
- **Inputs:**

  | Name | Class and size | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | real scalar | count | Dimension, integer 1..16. |
  | `p` | real vector, d*d numbers | none | d*d Dimensionless probabilities in [0,1]; normalized sum is a precondition. Weyl index x*d+z. |
  | `q` | real vector, d*d numbers | none | d*d Dimensionless probabilities in [0,1]; normalized sum is a precondition. Weyl index x*d+z. |

- **Result:** class `double`, or `single` when one input is `single`. Contents: diamond distance. Full dimensionless diamond distance.
- **Errors:** `ricemath:diamond:invalid_input` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `ricemath:diamond:no_value` when the calculation does not finish.

- **Example:**

```octave
out = ricemath.diamond.weyl_channel_diamond(2, [0.7 0.1 0.1 0.1], [0.4 0.2 0.2 0.2]);
disp(mat2str(out, 12))
```

```text
0.6
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.


## Errors

- `out = ricemath.diamond.<name>(...)` raises an error. Its identifier is `ricemath:diamond:<kind_name>`. The kinds are `invalid_input` (a bad value or size), `no_value` (the calculation did not finish), `null_pointer`, `panic` and `unknown_error`.
- Catch it with `try ... catch err, disp(err.identifier), end`.
- `[out, err] = ricemath.diamond.<name>(...)` gives `out = []` and a struct `err` on failure. The fields are `status`, `code`, `kind_name`, `set`, `field`, `reason` and `message`. On success `err` is `[]`.
- `field` names the input that is wrong, for example `d`.

## Number types

- Inputs are full, real, nonsparse arrays. Complex arrays are rejected: give matrices as real vectors with interleaved real and imaginary numbers, row by row.
- Integer and logical inputs become `double`. Dimensions and counts must be whole numbers in range.
- If any input is `single`, the call uses the single-precision code and returns `single`. Otherwise the result is `double`.
- Most calls return a column vector, also for one number. Only `depolarizing_diamond`, `dephasing_diamond` and `depolarizing_discrimination` accept scalars over arrays of equal shape and return that shape.

## Differences between MATLAB and Octave

- Octave 8 or later is the tested host. The gate runs only Octave.
- Build with `mkoctfile --mex` in Octave and with `mex -R2017b` in MATLAB.
- MATLAB checks (`checkcode`) were not run.

## Accuracy

Each result is compared bit for bit with the result of the Rust library for the same input, in double and in single precision. The largest difference in these tests is 0 bits. The numbers themselves agree with independent high-precision calculations to within a small multiple of the machine epsilon; the Rust page of the library gives the figures.

## Release notes

- **Not in a package registry.** The MATLAB and Octave interface is in this repository only. Build it from a checkout.
- **Version 0.1.1** is the version that the interface reports. Newest first: this page now has a section for each function.
- The Rust crate has releases 0.1.0 (2026-12-07) and 0.1.1 (2026-12-08) on crates.io. They have no MATLAB and Octave part.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-diamond/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-diamond/issues).

## Technical notes

## Status

`ricemath.diamond` exposes all 37 numerical functions and `version` through one MEX gateway over the Rust C library. The binding and Octave package are not published. The package requires Octave 8 or later and a MEX built for that host. Building the package also requires Python 3.

## Build with Octave (repository root)

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-diamond-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_diamond_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_diamond_mex.mex
```

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
run('matlab/examples/example.m');
addpath('matlab/pkg');
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(pwd(), 'target/matlab/ricemath_diamond_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-diamond');
```

`build_pkg(out_dir, mex_file)` returns `ricemath-diamond-0.1.1.tar.gz` under the external output directory. It rejects paths inside the checkout, including symbolic links, and cleans its temporary staging folder on success or error. The archive contains the helper, MEX, generated `+ricemath/+diamond` wrappers, `DESCRIPTION`, `INDEX` generated from `python3 -I tools/matlab/gen_mex.py --list`, and both licences (`COPYING` duplicates the MIT licence for Octave). After installation, `pkg load` supplies paths without the checkout. Rebuild the MEX for each OS, architecture and Octave ABI. Uninstall with `pkg('uninstall', '-local', 'ricemath-diamond')`.

## Build with MATLAB (after building the C library)

```octave
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_diamond_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_diamond_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Adapt library filenames and system libraries on other platforms. The gateway uses the separate-complex API (`-R2017b`). The gate checks Octave only: MATLAB compilation and execution were not run because no licence is available. MATLAB `checkcode` remains an owner step under D54.

## API

Calls accept full, nonsparse real arrays. Any `single` argument selects the `_f32` C export and `single` output; otherwise output is `double`. Integer and logical inputs convert to `double`; dimensions and counts must be integral and in range. The table names f64 exports; every numerical export also has an `_f32` form. `version()` returns text.

`d`, `d_in`, `d_out` are dimensions up to 16; Choi matrices require `d_in*d_out <= 16`. `n` counts qubits (1 to 4; twirl and PTM use 1 or 2), `copies` is nonnegative, `prior` is the first alternative's probability, and phases are radians. Probability vectors `p`, `q`, coefficients `c` and three-entry PTM diagonals `a`, `b` are real. Other quantities are dimensionless.

Matrix, Kraus and ket buffers are real vectors with interleaved real/imaginary parts: `[1 0 0 0 0 0 3 0]` represents `diag([1 3])`. Native complex arrays are rejected. Matrices are row-major; eigenvectors are columns in row-major storage. Choi indexing is input first (`i*d_out + a`); Kraus buffers hold consecutive `d_out` by `d_in` blocks. Hermitian functions validate then read the lower triangle and real diagonal. See the [C guide](c-api.md) and [specifications](../spec/) for domains and physical assumptions.

Only `depolarizing_diamond`, `dephasing_diamond` and `depolarizing_discrimination` broadcast scalars over equally shaped real arrays, preserving that shape. Other calls accept scalar parameters and vector buffers and return column vectors, including scalar results. Distances use the full diamond norm, with no factor of one half. The table describes `out` contents: bounds are `[lower; upper]`, complex results interleave re/im.

| C export (f64) | MATLAB/Octave call (arguments in order) | Result contents |
|---|---|---|
| `rm_diamond_average_gate_fidelity` | `ricemath.diamond.average_gate_fidelity(d, j)` | average gate fidelity |
| `rm_diamond_choi_from_kraus` | `ricemath.diamond.choi_from_kraus(d_in, d_out, kraus)` | `2*(d_in*d_out)^2` interleaved Choi entries |
| `rm_diamond_choi_of_unitary` | `ricemath.diamond.choi_of_unitary(d, u)` | `2*d^4` interleaved Choi entries |
| `rm_diamond_choi_output_trace` | `ricemath.diamond.choi_output_trace(d_in, d_out, j)` | `2*d_in^2` interleaved output-partial-trace entries |
| `rm_diamond_copies_for_perfect_discrimination` | `ricemath.diamond.copies_for_perfect_discrimination(phases)` | integer copy count, in the selected floating class |
| `rm_diamond_dephasing_diamond` | `ricemath.diamond.dephasing_diamond(d, p, q)` | diamond distance |
| `rm_diamond_depolarizing_diamond` | `ricemath.diamond.depolarizing_diamond(d, p, q)` | diamond distance |
| `rm_diamond_depolarizing_discrimination` | `ricemath.diamond.depolarizing_discrimination(prior, d, p, q)` | success probability |
| `rm_diamond_diamond_bounds` | `ricemath.diamond.diamond_bounds(d_in, d_out, j)` | `lower; upper` norm bounds |
| `rm_diamond_diamond_distance_bounds` | `ricemath.diamond.diamond_distance_bounds(d_in, d_out, j1, j2)` | `lower; upper` distance bounds |
| `rm_diamond_diamond_lower_at` | `ricemath.diamond.diamond_lower_at(d_in, d_out, j, sigma)` | lower bound at the reference state |
| `rm_diamond_diamond_lower_product` | `ricemath.diamond.diamond_lower_product(d_in, d_out, j, ket)` | lower bound at the product input |
| `rm_diamond_helstrom_success` | `ricemath.diamond.helstrom_success(d, prior, rho, sigma)` | success probability |
| `rm_diamond_hermitian_eigen` | `ricemath.diamond.hermitian_eigen(d, a)` | `d` ascending eigenvalues, then `2*d*d` interleaved eigenvector entries |
| `rm_diamond_hermitian_eigenvalues` | `ricemath.diamond.hermitian_eigenvalues(d, a)` | `d` ascending eigenvalues |
| `rm_diamond_operator_norm` | `ricemath.diamond.operator_norm(d, a)` | Hermitian operator norm |
| `rm_diamond_pauli_channel_diamond` | `ricemath.diamond.pauli_channel_diamond(n, p, q)` | diamond distance |
| `rm_diamond_pauli_channel_discrimination` | `ricemath.diamond.pauli_channel_discrimination(prior, n, p, q)` | success probability |
| `rm_diamond_pauli_diagonal_diamond` | `ricemath.diamond.pauli_diagonal_diamond(n, c)` | diamond norm |
| `rm_diamond_pauli_transfer_matrix` | `ricemath.diamond.pauli_transfer_matrix(n, j)` | `(4^n)^2` real row-major PTM entries |
| `rm_diamond_pauli_twirl` | `ricemath.diamond.pauli_twirl(n, j)` | `4^n` real Pauli probabilities |
| `rm_diamond_process_fidelity` | `ricemath.diamond.process_fidelity(d, j)` | process fidelity |
| `rm_diamond_psd_sqrt` | `ricemath.diamond.psd_sqrt(d, a)` | `2*d*d` interleaved square-root entries |
| `rm_diamond_qubit_ptm_diamond` | `ricemath.diamond.qubit_ptm_diamond(a, b)` | diamond distance |
| `rm_diamond_qubit_ptm_discrimination` | `ricemath.diamond.qubit_ptm_discrimination(prior, a, b)` | success probability |
| `rm_diamond_schatten_norm` | `ricemath.diamond.schatten_norm(d, a, p)` | Hermitian Schatten p-norm |
| `rm_diamond_state_fidelity` | `ricemath.diamond.state_fidelity(d, rho, sigma)` | state fidelity |
| `rm_diamond_trace_norm` | `ricemath.diamond.trace_norm(d, a)` | Hermitian trace norm |
| `rm_diamond_unitarity` | `ricemath.diamond.unitarity(n, j)` | unitarity |
| `rm_diamond_unitary_diamond_copies_from_phases` | `ricemath.diamond.unitary_diamond_copies_from_phases(phases, copies)` | diamond distance |
| `rm_diamond_unitary_diamond_from_phases` | `ricemath.diamond.unitary_diamond_from_phases(phases)` | diamond distance |
| `rm_diamond_unitary_diamond_qubit` | `ricemath.diamond.unitary_diamond_qubit(u, v)` | diamond distance |
| `rm_diamond_unitary_discrimination_copies_from_phases` | `ricemath.diamond.unitary_discrimination_copies_from_phases(prior, phases, copies)` | success probability |
| `rm_diamond_unitary_discrimination_from_phases` | `ricemath.diamond.unitary_discrimination_from_phases(prior, phases)` | success probability |
| `rm_diamond_unitary_discrimination_qubit` | `ricemath.diamond.unitary_discrimination_qubit(prior, u, v)` | success probability |
| `rm_diamond_version` | `ricemath.diamond.version()` | version text |
| `rm_diamond_weyl_channel_choi` | `ricemath.diamond.weyl_channel_choi(d, p)` | `2*d^4` interleaved Choi entries |
| `rm_diamond_weyl_channel_diamond` | `ricemath.diamond.weyl_channel_diamond(d, p, q)` | diamond distance |


`out = ricemath.diamond.<name>(...)` raises a C/core failure as `ricemath:diamond:<kind_name>` with the Rust Display message. Kinds include `invalid_input`, `no_value`, `null_pointer`, `panic` and `unknown_error`. Gateway validation uses `invalid_input`.

`[out, err] = ricemath.diamond.<name>(...)` returns `[]` and an error detail struct on C/core failure; success returns `out` and `err = []`. Detail fields are `status`, `code` (same encoded C status), `kind_name`, `set`, `field`, `reason`, `message`. `field` names the core argument; the status encodes kind and C parameter position (see the C guide). Optional `expected`, `found`, `index` (`uint64`), `expected_value`, `found_value` (`double`) appear only for `set` bits 1, 2, 4, 8, 16 respectively. Gateway conversion and shape errors throw in both forms. A failing broadcast returns no partial result. The second output is always error detail; `hermitian_eigen` packs eigenvalues and eigenvectors together in `out`.

## Bits

The gateway delegates all numerical work to C exports calling Rust. Copying preserves f64 bits; f32 values round through binary32, including integer counts beyond its exact range. Transcendentals use the core's `libm`. Tests replay every generated fixture against Rust-runner bits in both precisions, including failure codes and details. Printed decimals are for display; compare bits with `typecast`. Fixtures are never hand edited.

## Lint and tests

`nice -n 10 tools/gate.sh` runs the offline gate and ends with `GATE GREEN` on success. MATLAB checks include `python3 -I tools/matlab/gen_mex.py --check`, `mh_style`, `mh_lint`, `mh_metric --ci`, gateway C compiler warnings and available C analysis tools, MEX compilation, and fixture replay. Exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>` on the smallest justified item.

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-diamond-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_DIAMOND_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs every `test_*.m` file's `%!test` blocks. `test_docs.m` checks script equality, exact output, API coverage, and a deliberate output mismatch that must name its line. `test_pkg.m` builds, installs and loads the archive in a child Octave process with temporary prefixes and package lists, removes checkout paths, calls a function, uninstalls, and checks the binding source tree stayed unchanged. `onCleanup` removes temporary folders. Both new tests run in under one minute.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
