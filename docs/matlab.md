# ricemath.diamond, for MATLAB and Octave

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-diamond/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-diamond/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)
>>>>>>> 737b90cabf639381d794df8c54bc399666b52b49

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily. A large number means that a test can tell them apart almost every time. A quantum computer maker uses it to ask: "How far is my real gate from the perfect gate?" The library also tells you the best chance to guess which of two machines you hold. For example, a perfect "do nothing" gate and a gate that flips the system are far apart: the library gives the largest distance, 2. You can use the library from several languages. It needs no other library and no memory allocation.

This page is for the package `ricemath.diamond` in MATLAB and Octave. It has 37 functions and `version`.

## Install

The package is in this repository and in no package registry. Build it from a checkout. It needs Octave 8 or later, or MATLAB with the separate-complex API (`-R2017b`). The build also needs Rust, a C compiler and Python 3. The gate tests Linux with Octave. Adapt the library names on other systems.

### Octave (from the repository root)

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-diamond-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_diamond_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_diamond_mex.mex
```

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To install it as an Octave package, build the archive and install it. `build_pkg` writes `ricemath-diamond-0.1.2.tar.gz` in a folder outside the checkout:

```octave
addpath('matlab/pkg');
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(pwd(), 'target/matlab/ricemath_diamond_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-diamond');
```

Uninstall with `pkg('uninstall', '-local', 'ricemath-diamond')`. Build the MEX again for each operating system, processor type and Octave version.

### MATLAB (after building the C library)

```octave
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_diamond_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_diamond_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

### Import

Every function is in the package `ricemath.diamond`. Call it with its full name, for example `ricemath.diamond.trace_norm(2, a)`. MATLAB has no import line for a package function. After `pkg load ricemath-diamond` the call works in Octave without the checkout.

### What differs between MATLAB and Octave

- The build tool is `mex -R2017b` in MATLAB and `mkoctfile --mex` in Octave.
- The Octave package (`pkg install`) has no MATLAB form. In MATLAB you use `addpath`.
- The tests run on Octave only. The MATLAB build and run were not tried, because no MATLAB licence is available to the project. Treat MATLAB as built to the same C interface but not tested.
- The error identifiers, the error struct and the results are the same in both.

## Quick start

This program gets a result, and shows the two-output error form at its end:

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

This program catches an error. The identifier names the kind of error:

```matlab
try
  ricemath.diamond.trace_norm(0, [1 0]);
catch err
  fprintf('%s\n', err.identifier);
end
```

Printed result:

```text
ricemath:diamond:invalid_input
```

## Functions

Calls accept full, nonsparse real arrays. Any `single` argument selects the `_f32` C export and `single` output; otherwise output is `double`. Integer and logical inputs convert to `double`; dimensions and counts must be integral and in range. The table names f64 exports; every numerical export also has an `_f32` form. `version()` returns text.

`d`, `d_in`, `d_out` are dimensions up to 16; Choi matrices require `d_in*d_out <= 16`. `n` counts qubits (1 to 4; twirl and PTM use 1 or 2), `copies` is nonnegative, `prior` is the first alternative's probability, and phases are radians. Probability vectors `p`, `q`, coefficients `c` and three-entry PTM diagonals `a`, `b` are real. Other quantities are dimensionless.

Matrix, Kraus and ket buffers are real vectors with interleaved real/imaginary parts: `[1 0 0 0 0 0 3 0]` represents `diag([1 3])`. Native complex arrays are rejected. Matrices are row-major; eigenvectors are columns in row-major storage. Choi indexing is input first (`i*d_out + a`); Kraus buffers hold consecutive `d_out` by `d_in` blocks. Hermitian functions validate then read the lower triangle and real diagonal. See the [C guide](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) and [specifications](https://github.com/ricemath/ricemath-diamond/blob/main/spec/) for domains and physical assumptions.

Only `depolarizing_diamond`, `dephasing_diamond` and `depolarizing_discrimination` broadcast scalars over equally shaped real arrays, preserving that shape. Other calls accept scalar parameters and vector buffers and return column vectors, including scalar results. Distances use the full diamond norm, with no factor of one half. The table describes `out` contents: bounds are `[lower; upper]`, complex results interleave re/im.

Each name below links to its section. The column "Result contents" says what is in the output.

| Function | MATLAB and Octave call | Result contents |
|---|---|---|
| [`average_gate_fidelity`](#average_gate_fidelity) | `ricemath.diamond.average_gate_fidelity(d, j)` | average gate fidelity |
| [`choi_from_kraus`](#choi_from_kraus) | `ricemath.diamond.choi_from_kraus(d_in, d_out, kraus)` | `2*(d_in*d_out)^2` interleaved Choi entries |
| [`choi_of_unitary`](#choi_of_unitary) | `ricemath.diamond.choi_of_unitary(d, u)` | `2*d^4` interleaved Choi entries |
| [`choi_output_trace`](#choi_output_trace) | `ricemath.diamond.choi_output_trace(d_in, d_out, j)` | `2*d_in^2` interleaved output-partial-trace entries |
| [`copies_for_perfect_discrimination`](#copies_for_perfect_discrimination) | `ricemath.diamond.copies_for_perfect_discrimination(phases)` | integer copy count, in the selected floating class |
| [`dephasing_diamond`](#dephasing_diamond) | `ricemath.diamond.dephasing_diamond(d, p, q)` | diamond distance |
| [`depolarizing_diamond`](#depolarizing_diamond) | `ricemath.diamond.depolarizing_diamond(d, p, q)` | diamond distance |
| [`depolarizing_discrimination`](#depolarizing_discrimination) | `ricemath.diamond.depolarizing_discrimination(prior, d, p, q)` | success probability |
| [`diamond_bounds`](#diamond_bounds) | `ricemath.diamond.diamond_bounds(d_in, d_out, j)` | `lower; upper` norm bounds |
| [`diamond_distance_bounds`](#diamond_distance_bounds) | `ricemath.diamond.diamond_distance_bounds(d_in, d_out, j1, j2)` | `lower; upper` distance bounds |
| [`diamond_lower_at`](#diamond_lower_at) | `ricemath.diamond.diamond_lower_at(d_in, d_out, j, sigma)` | lower bound at the reference state |
| [`diamond_lower_product`](#diamond_lower_product) | `ricemath.diamond.diamond_lower_product(d_in, d_out, j, ket)` | lower bound at the product input |
| [`helstrom_success`](#helstrom_success) | `ricemath.diamond.helstrom_success(d, prior, rho, sigma)` | success probability |
| [`hermitian_eigen`](#hermitian_eigen) | `ricemath.diamond.hermitian_eigen(d, a)` | `d` ascending eigenvalues, then `2*d*d` interleaved eigenvector entries |
| [`hermitian_eigenvalues`](#hermitian_eigenvalues) | `ricemath.diamond.hermitian_eigenvalues(d, a)` | `d` ascending eigenvalues |
| [`operator_norm`](#operator_norm) | `ricemath.diamond.operator_norm(d, a)` | Hermitian operator norm |
| [`pauli_channel_diamond`](#pauli_channel_diamond) | `ricemath.diamond.pauli_channel_diamond(n, p, q)` | diamond distance |
| [`pauli_channel_discrimination`](#pauli_channel_discrimination) | `ricemath.diamond.pauli_channel_discrimination(prior, n, p, q)` | success probability |
| [`pauli_diagonal_diamond`](#pauli_diagonal_diamond) | `ricemath.diamond.pauli_diagonal_diamond(n, c)` | diamond norm |
| [`pauli_transfer_matrix`](#pauli_transfer_matrix) | `ricemath.diamond.pauli_transfer_matrix(n, j)` | `(4^n)^2` real row-major PTM entries |
| [`pauli_twirl`](#pauli_twirl) | `ricemath.diamond.pauli_twirl(n, j)` | `4^n` real Pauli probabilities |
| [`process_fidelity`](#process_fidelity) | `ricemath.diamond.process_fidelity(d, j)` | process fidelity |
| [`psd_sqrt`](#psd_sqrt) | `ricemath.diamond.psd_sqrt(d, a)` | `2*d*d` interleaved square-root entries |
| [`qubit_ptm_diamond`](#qubit_ptm_diamond) | `ricemath.diamond.qubit_ptm_diamond(a, b)` | diamond distance |
| [`qubit_ptm_discrimination`](#qubit_ptm_discrimination) | `ricemath.diamond.qubit_ptm_discrimination(prior, a, b)` | success probability |
| [`schatten_norm`](#schatten_norm) | `ricemath.diamond.schatten_norm(d, a, p)` | Hermitian Schatten p-norm |
| [`state_fidelity`](#state_fidelity) | `ricemath.diamond.state_fidelity(d, rho, sigma)` | state fidelity |
| [`trace_norm`](#trace_norm) | `ricemath.diamond.trace_norm(d, a)` | Hermitian trace norm |
| [`unitarity`](#unitarity) | `ricemath.diamond.unitarity(n, j)` | unitarity |
| [`unitary_diamond_copies_from_phases`](#unitary_diamond_copies_from_phases) | `ricemath.diamond.unitary_diamond_copies_from_phases(phases, copies)` | diamond distance |
| [`unitary_diamond_from_phases`](#unitary_diamond_from_phases) | `ricemath.diamond.unitary_diamond_from_phases(phases)` | diamond distance |
| [`unitary_diamond_qubit`](#unitary_diamond_qubit) | `ricemath.diamond.unitary_diamond_qubit(u, v)` | diamond distance |
| [`unitary_discrimination_copies_from_phases`](#unitary_discrimination_copies_from_phases) | `ricemath.diamond.unitary_discrimination_copies_from_phases(prior, phases, copies)` | success probability |
| [`unitary_discrimination_from_phases`](#unitary_discrimination_from_phases) | `ricemath.diamond.unitary_discrimination_from_phases(prior, phases)` | success probability |
| [`unitary_discrimination_qubit`](#unitary_discrimination_qubit) | `ricemath.diamond.unitary_discrimination_qubit(prior, u, v)` | success probability |
| [`version`](#version) | `ricemath.diamond.version()` | version text |
| [`weyl_channel_choi`](#weyl_channel_choi) | `ricemath.diamond.weyl_channel_choi(d, p)` | `2*d^4` interleaved Choi entries |
| [`weyl_channel_diamond`](#weyl_channel_diamond) | `ricemath.diamond.weyl_channel_diamond(d, p, q)` | diamond distance |

### `average_gate_fidelity`

- **In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.
- **Call:** `out = ricemath.diamond.average_gate_fidelity(d, j)`, or `[out, err] = ricemath.diamond.average_gate_fidelity(d, j)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | real scalar | none | the system size, a count from 1 to 4. It is the dimension, and not the number of qubits. | System dimension, integer 1..4. |
| `j` | real vector of interleaved re/im pairs, 32 numbers in the example | none | the Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers. | Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: average gate fidelity. a number with no unit, up to 1. The function does not check that the channel is valid.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `d` is outside 1 to 4; or `j` has the wrong length, a number that is not finite or is not Hermitian. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.average_gate_fidelity(2, [1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
```

- **Method:** finds the process fidelity from the diagonal terms of `j`, then uses `(d * F + 1) / (d + 1)`.

### `choi_from_kraus`

- **In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.
- **Call:** `out = ricemath.diamond.choi_from_kraus(d_in, d_out, kraus)`, or `[out, err] = ricemath.diamond.choi_from_kraus(d_in, d_out, kraus)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d_in` | real scalar | none | the input size, a count from 1 to 16. | Input dimension, integer 1..16; d_in*d_out at most 16. |
| `d_out` | real scalar | none | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16. | Output dimension, integer 1..16. |
| `kraus` | real vector of interleaved re/im pairs, 8 numbers in the example | none | one or more blocks, each of `d_out` rows and `d_in` columns, row by row, as complex numbers that are finite. | Dimensionless finite complex operators, nonempty blocks of d_out*d_in entries; row-major range with interleaved real and imaginary numbers. |

- **Result:** class `double` (class `single` when any input is `single`), size 32 by 1 in the example. Contents: `2*(d_in*d_out)^2` interleaved Choi entries. the Choi matrix, with no scaling. The function does not check that the channel keeps the trace.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `d_in` or `d_out` is out of range, or the product is more than 16; or `kraus` is empty, has a length that is not a whole number of blocks, or has a number that is not finite. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.choi_from_kraus(2, 2, [1 0 0 0 0 0 1 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
0
0
0
0
0
1
0
0
0
0
0
0
0
0
0
0
0
0
0
0
0
0
0
1
0
0
0
0
0
1
0
```

- **Method:** adds, for each Kraus block, the product of the block entries with the conjugate entries.

### `choi_of_unitary`

- **In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.
- **Call:** `out = ricemath.diamond.choi_of_unitary(d, u)`, or `[out, err] = ricemath.diamond.choi_of_unitary(d, u)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | real scalar | none | the gate size, a count from 1 to 16, with `d * d` at most 16. | Dimension, integer 1..16 with d*d at most 16. |
| `u` | real vector of interleaved re/im pairs, 8 numbers in the example | none | the unitary, `d * d` complex numbers, row by row, all finite. Each entry of `u` times its conjugate transpose, less the identity, must be within 2^-12 (about 0.000244). | Dimensionless finite unitary d*d complex entries, row-major range; interleaved real and imaginary numbers, unitarity tolerance 2^-12. |

- **Result:** class `double` (class `single` when any input is `single`), size 32 by 1 in the example. Contents: `2*d^4` interleaved Choi entries. the Choi matrix, with no scaling. Its trace is `d`.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `d` is out of range, or `d * d` is more than 16; or `u` has the wrong length, has a number that is not finite or is not unitary. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.choi_of_unitary(2, [1 0 0 0 0 0 1 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
0
0
0
0
0
1
0
0
0
0
0
0
0
0
0
0
0
0
0
0
0
0
0
1
0
0
0
0
0
1
0
```

- **Method:** the Kraus form with one block, `u`.

### `choi_output_trace`

- **In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.
- **Call:** `out = ricemath.diamond.choi_output_trace(d_in, d_out, j)`, or `[out, err] = ricemath.diamond.choi_output_trace(d_in, d_out, j)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d_in` | real scalar | none | the input size, a count from 1 to 16. | Input dimension, integer 1..16; d_in*d_out at most 16. |
| `d_out` | real scalar | none | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16. | Output dimension, integer 1..16. |
| `j` | real vector of interleaved re/im pairs, 32 numbers in the example | none | the Choi matrix, `(d_in * d_out)^2` complex numbers that are finite, row by row. | Dimensionless finite (d_in*d_out)^2 complex entries, input-first row-major range; interleaved real and imaginary numbers, Hermiticity not required. |

- **Result:** class `double` (class `single` when any input is `single`), size 8 by 1 in the example. Contents: `2*d_in^2` interleaved output-partial-trace entries. a `d_in` by `d_in` matrix. It is the identity for a Choi matrix with no scaling of a channel that keeps the trace.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `d_in` or `d_out` is out of range, or the product is more than 16; or `j` has the wrong length or a number that is not finite. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.choi_output_trace(2, 2, [1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
0
0
0
0
0
1
0
```

- **Method:** adds the entries of `j` that have the same output index.

### `copies_for_perfect_discrimination`

- **In plain words:** Counts how many uses of a unitary you need to tell it from the identity with no error. Use it to plan a test.
- **Call:** `out = ricemath.diamond.copies_for_perfect_discrimination(phases)`, or `[out, err] = ricemath.diamond.copies_for_perfect_discrimination(phases)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `phases` | real vector, 2 numbers in the example | radians | Range of 1..16 finite relative eigenphases in radians, any order. | Range of 1..16 finite relative eigenphases in radians, any order. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: integer copy count, in the selected floating class. a whole number, 1 or more.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a dimension or count is outside its limits; a range has the wrong size; a number is not finite; a probability is outside 0 to 1; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.copies_for_perfect_discrimination([0 3.141592653589793]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
```

- **Method:** the smallest count for which the repeated eigenphases spread over a half turn.

### `dephasing_diamond`

- **In plain words:** Gives the distance between two dephasing channels. A dephasing channel mixes in a random phase flip with a weight. Use it to compare two levels of phase noise.
- **Call:** `out = ricemath.diamond.dephasing_diamond(d, p, q)`, or `[out, err] = ricemath.diamond.dephasing_diamond(d, p, q)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | real scalar | none | Dimension, integer 1..16. | Dimension, integer 1..16. |
| `p` | real scalar | none | Finite dimensionless mixing weight; signed values accepted. | Finite dimensionless mixing weight; signed values accepted. |
| `q` | real scalar | none | Finite dimensionless mixing weight; signed values accepted. | Finite dimensionless mixing weight; signed values accepted. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: diamond distance. one number from 0 to 2, with no unit.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a dimension or count is outside its limits; a range has the wrong size; a number is not finite; a probability is outside 0 to 1; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.dephasing_diamond(2, 0.1, 0.3);
fprintf('%.12g\n', out);
```

Printed result:

```text
0.2
```

- **Method:** the closed formula `2 |p - q| (d - 1) / d`.

### `depolarizing_diamond`

- **In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.
- **Call:** `out = ricemath.diamond.depolarizing_diamond(d, p, q)`, or `[out, err] = ricemath.diamond.depolarizing_diamond(d, p, q)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | real scalar | none | the system size, a count from 1 to 16. It is the dimension, and not the number of qubits. | Dimension, integer 1..16. |
| `p` | real scalar | none | the weight of the first channel, a finite number with no unit. | Finite dimensionless mixing weight; signed values accepted. |
| `q` | real scalar | none | the weight of the second channel, in the same form. | Finite dimensionless mixing weight; signed values accepted. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: diamond distance. the diamond distance, with no unit. It is 0 when `d` is 1.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `d` is outside 1 to 16; or `p` or `q` is not finite. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.depolarizing_diamond(2, 0.1, 0.3);
fprintf('%.12g\n', out);
```

Printed result:

```text
0.3
```

- **Method:** the formula 2 times `|p - q|` times `(d^2 - 1)` over `d^2`.

### `depolarizing_discrimination`

- **In plain words:** Gives the best chance to name the right one of two depolarizing channels. You give your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.
- **Call:** `out = ricemath.diamond.depolarizing_discrimination(prior, d, p, q)`, or `[out, err] = ricemath.diamond.depolarizing_discrimination(prior, d, p, q)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `prior` | real scalar | none | Dimensionless finite prior in [0,1] for the first channel. | Dimensionless finite prior in [0,1] for the first channel. |
| `d` | real scalar | none | System dimension, integer 1..16. | System dimension, integer 1..16. |
| `p` | real scalar | none | Dimensionless finite mixing probability in [0,1]. | Dimensionless finite mixing probability in [0,1]. |
| `q` | real scalar | none | Dimensionless finite mixing probability in [0,1]. | Dimensionless finite mixing probability in [0,1]. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: success probability. the success probability, a number from 0 to 1.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a dimension or count is outside its limits; a range has the wrong size; a number is not finite; a probability is outside 0 to 1; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.depolarizing_discrimination(0.5, 2, 0.1, 0.3);
fprintf('%.12g\n', out);
```

Printed result:

```text
0.575
```

- **Method:** the Helstrom bound with the diamond distance of the two channels.

### `diamond_bounds`

- **In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.
- **Call:** `out = ricemath.diamond.diamond_bounds(d_in, d_out, j)`, or `[out, err] = ricemath.diamond.diamond_bounds(d_in, d_out, j)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d_in` | real scalar | none | the input size, a count from 1 to 16. | Input dimension, integer 1..16; d_in*d_out at most 16. |
| `d_out` | real scalar | none | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16. | Output dimension, integer 1..16. |
| `j` | real vector of interleaved re/im pairs, 32 numbers in the example | none | the Choi matrix with no scaling, `(d_in * d_out)^2` complex numbers, Hermitian, row by row. | Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range. |

- **Result:** class `double` (class `single` when any input is `single`), size 2 by 1 in the example. Contents: `lower; upper` norm bounds. a `DiamondBounds` value with a `lower` and an `upper` number, with no unit. The two numbers can differ.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.diamond_bounds(2, 2, [1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
1
```

- **Method:** the lower limit is the trace norm of `j` over `d_in`; the upper limit is the largest eigenvalue of the output trace of the absolute value of `j`, and never below the lower limit.

### `diamond_distance_bounds`

- **In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.
- **Call:** `out = ricemath.diamond.diamond_distance_bounds(d_in, d_out, j1, j2)`, or `[out, err] = ricemath.diamond.diamond_distance_bounds(d_in, d_out, j1, j2)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d_in` | real scalar | none | the input size, a count from 1 to 16. | Input dimension, integer 1..16; d_in*d_out at most 16. |
| `d_out` | real scalar | none | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16. | Output dimension, integer 1..16. |
| `j1` | real vector of interleaved re/im pairs, 32 numbers in the example | none | the first Choi matrix with no scaling, Hermitian, `(d_in * d_out)^2` complex numbers. | Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range. |
| `j2` | real vector of interleaved re/im pairs, 32 numbers in the example | none | the second Choi matrix, in the same form. | Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range. |

- **Result:** class `double` (class `single` when any input is `single`), size 2 by 1 in the example. Contents: `lower; upper` distance bounds. a `DiamondBounds` value with a `lower` and an `upper` number, with no unit. Equal inputs give 0 and 0.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `d_in` or `d_out` is out of range, or the product is more than 16; `j1` or `j2` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.diamond_distance_bounds(2, 2, [1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0], [0.5 0 0 0 0 0 0 0 0 0 0.5 0 0 0 0 0 0 0 0 0 0.5 0 0 0 0 0 0 0 0 0 0.5 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1.5
1.5
```

- **Method:** the bounds of `diamond_bounds` for the difference `j1 - j2`.

### `diamond_lower_at`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.
- **Call:** `out = ricemath.diamond.diamond_lower_at(d_in, d_out, j, sigma)`, or `[out, err] = ricemath.diamond.diamond_lower_at(d_in, d_out, j, sigma)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d_in` | real scalar | none | the input size, a count from 1 to 16. | Input dimension, integer 1..16; d_in*d_out at most 16. |
| `d_out` | real scalar | none | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16. | Output dimension, integer 1..16. |
| `j` | real vector of interleaved re/im pairs, 32 numbers in the example | none | the Hermitian Choi matrix of the difference, `(d_in * d_out)^2` complex numbers. | Finite Hermitian (d_in*d_out)^2 complex Choi entries, input-first row-major interleaved real/imaginary range. |
| `sigma` | real vector of interleaved re/im pairs, 8 numbers in the example | none | the input state, `d_in * d_in` complex numbers, Hermitian, with trace 1 within 2^-12 and no negative eigenvalue. | Dimensionless d_in^2 finite Hermitian complex entries, interleaved range; trace 1 within 2^-12, eigenvalues at least -8*d_in*eps*max&#124;lambda&#124;. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: lower bound at the reference state. one number with no unit. It is a lower limit; it can be below the true value.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a size is out of range; `j` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; the trace of `sigma` is not 1 within 2^-12; `sigma` has a clearly negative eigenvalue; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.diamond_lower_at(2, 2, [1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0], [0.5 0 0 0 0 0 0.5 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
```

- **Method:** takes the trace norm of the output of `j` with the square root of `sigma` on both sides of the input part.

### `diamond_lower_product`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.
- **Call:** `out = ricemath.diamond.diamond_lower_product(d_in, d_out, j, ket)`, or `[out, err] = ricemath.diamond.diamond_lower_product(d_in, d_out, j, ket)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d_in` | real scalar | none | the input size, a count from 1 to 16. | Input dimension, integer 1..16; d_in*d_out at most 16. |
| `d_out` | real scalar | none | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16. | Output dimension, integer 1..16. |
| `j` | real vector of interleaved re/im pairs, 32 numbers in the example | none | the Hermitian Choi matrix of the difference, `(d_in * d_out)^2` complex numbers. | Finite Hermitian (d_in*d_out)^2 complex Choi entries, input-first row-major interleaved real/imaginary range. |
| `ket` | real vector, 4 numbers in the example | none | `d_in` complex amplitudes, finite, with squared length 1 within 2^-12. | Dimensionless d_in finite complex entries, interleaved range; squared norm 1 within 2^-12. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: lower bound at the product input. one number with no unit. It is a lower limit; it can be below the true value.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a size is out of range; `j` has the wrong length, a number that is not finite or is not Hermitian; `ket` has the wrong length, a number that is not finite or a squared length that is not 1 within 2^-12; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.diamond_lower_product(2, 2, [1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0], [1 0 0 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
```

- **Method:** forms the output matrix for the input `ket` and takes its trace norm.

### `helstrom_success`

- **In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.
- **Call:** `out = ricemath.diamond.helstrom_success(d, prior, rho, sigma)`, or `[out, err] = ricemath.diamond.helstrom_success(d, prior, rho, sigma)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | real scalar | none | the state size, a count from 1 to 16. | Dimension, integer 1..16. |
| `prior` | real scalar | none | the first guess for the first state, from 0 to 1. | Dimensionless prior for rho, finite in [0,1]. |
| `rho` | real vector of interleaved re/im pairs, 8 numbers in the example | none | the first state, `d * d` complex numbers, Hermitian, row by row. | Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. |
| `sigma` | real vector of interleaved re/im pairs, 8 numbers in the example | none | the second state, in the same form. | Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: success probability. the best success probability, a number from 0 to 1. Only the shape of the inputs is checked. You must give states with trace 1 and no negative eigenvalue.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `d` is outside 1 to 16; `prior` is not finite or is outside 0 to 1; `rho` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.helstrom_success(2, 0.5, [1 0 0 0 0 0 0 0], [0.5 0 0 0 0 0 0.5 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
0.75
```

- **Method:** the Helstrom formula, one half of 1 plus the trace norm of the weighted difference of the states, with a limit of 1.

### `hermitian_eigen`

- **In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.
- **Call:** `out = ricemath.diamond.hermitian_eigen(d, a)`, or `[out, err] = ricemath.diamond.hermitian_eigen(d, a)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | real scalar | none | the matrix size, a count from 1 to 16. | Dimension, integer 1..16. |
| `a` | real vector of interleaved re/im pairs, 8 numbers in the example | your unit | the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian. | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. |

- **Result:** class `double` (class `single` when any input is `single`), size 10 by 1 in the example. Contents: `d` ascending eigenvalues, then `2*d*d` interleaved eigenvector entries. the eigenvalues, in rising order. Column `k` of `vectors` is the direction for `values[k]`. The directions have length 1 and are at right angles.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.hermitian_eigen(2, [1 0 0 0 0 0 3 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
3
1
0
0
0
0
0
1
0
```

- **Method:** Jacobi rotations on the lower triangle of the matrix, with the rotations collected for the vectors.

### `hermitian_eigenvalues`

- **In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"
- **Call:** `out = ricemath.diamond.hermitian_eigenvalues(d, a)`, or `[out, err] = ricemath.diamond.hermitian_eigenvalues(d, a)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | real scalar | none | the matrix size, a count from 1 to 16. | Dimension, integer 1..16. |
| `a` | real vector of interleaved re/im pairs, 8 numbers in the example | your unit | the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian. Its unit is your unit. | Finite Hermitian d*d complex entries, row-major range of interleaved real and imaginary numbers; only the lower triangle and real diagonal are used after validation. |

- **Result:** class `double` (class `single` when any input is `single`), size 2 by 1 in the example. Contents: `d` ascending eigenvalues. the eigenvalues, in rising order, in the unit of `a`.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.hermitian_eigenvalues(2, [1 0 0 0 0 0 3 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
3
```

- **Method:** Jacobi rotations on the lower triangle of the matrix.

### `operator_norm`

- **In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.
- **Call:** `out = ricemath.diamond.operator_norm(d, a)`, or `[out, err] = ricemath.diamond.operator_norm(d, a)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | real scalar | none | the matrix size, a count from 1 to 16. | Dimension, integer 1..16. |
| `a` | real vector of interleaved re/im pairs, 8 numbers in the example | your unit | the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian. | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: Hermitian operator norm. one number, 0 or more, in the unit of `a`.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.operator_norm(2, [1 0 0 0 0 0 3 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
3
```

- **Method:** takes the largest absolute value of the eigenvalues.

### `pauli_channel_diamond`

- **In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.
- **Call:** `out = ricemath.diamond.pauli_channel_diamond(n, p, q)`, or `[out, err] = ricemath.diamond.pauli_channel_diamond(n, p, q)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | real scalar | none | the number of qubits, a count from 1 to 4. | Qubit count, integer 1..4. |
| `p` | real vector, 4 numbers in the example | none | `4^n` probabilities of the first channel, each from 0 to 1, in the order I, X, Y, Z for each qubit. | 4^n Dimensionless probabilities in [0,1]; normalized sum is a precondition. Base-4 I,X,Y,Z; first qubit most significant. |
| `q` | real vector, 4 numbers in the example | none | the probabilities of the second channel, in the same form. | 4^n Dimensionless probabilities in [0,1]; normalized sum is a precondition. Same Pauli order as p. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: diamond distance. the diamond distance, with no unit. It is the sum of `|p - q|` over all entries. The sums of `p` and `q` are not checked.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `n` is outside 1 to 4; or `p` or `q` has a length other than `4^n`, a number that is not finite, or a number outside 0 to 1. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.pauli_channel_diamond(1, [1 0 0 0], [0.9 0.1 0 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
0.2
```

- **Method:** sums the absolute differences of the probabilities.

### `pauli_channel_discrimination`

- **In plain words:** Gives the best chance to name the right one of two Pauli channels. You give your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.
- **Call:** `out = ricemath.diamond.pauli_channel_discrimination(prior, n, p, q)`, or `[out, err] = ricemath.diamond.pauli_channel_discrimination(prior, n, p, q)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `prior` | real scalar | none | Dimensionless finite prior in [0,1] for the first channel. | Dimensionless finite prior in [0,1] for the first channel. |
| `n` | real scalar | none | Qubit count, integer 1..4. | Qubit count, integer 1..4. |
| `p` | real vector, 4 numbers in the example | none | Range of 4^n dimensionless probabilities in [0,1], normalized sum assumed; base-4 I,X,Y,Z, first qubit most significant. | Range of 4^n dimensionless probabilities in [0,1], normalized sum assumed; base-4 I,X,Y,Z, first qubit most significant. |
| `q` | real vector, 4 numbers in the example | none | Range of 4^n dimensionless probabilities in [0,1], normalized sum assumed; base-4 I,X,Y,Z, first qubit most significant. | Range of 4^n dimensionless probabilities in [0,1], normalized sum assumed; base-4 I,X,Y,Z, first qubit most significant. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: success probability. the success probability, a number from 0 to 1.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a dimension or count is outside its limits; a range has the wrong size; a number is not finite; a probability is outside 0 to 1; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.pauli_channel_discrimination(0.5, 1, [1 0 0 0], [0.9 0.1 0 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
0.55
```

- **Method:** the Helstrom bound with the diamond distance of the two channels.

### `pauli_diagonal_diamond`

- **In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.
- **Call:** `out = ricemath.diamond.pauli_diagonal_diamond(n, c)`, or `[out, err] = ricemath.diamond.pauli_diagonal_diamond(n, c)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | real scalar | none | the number of qubits, a count from 1 to 4. | Qubit count, integer 1..4. |
| `c` | real vector, 4 numbers in the example | none | `4^n` finite weights, with no unit, in the order I, X, Y, Z for each qubit (the first qubit is the most significant). The weights can be negative. | 4^n finite dimensionless signed coefficients, base-4 I,X,Y,Z; first qubit most significant. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: diamond norm. the sum of the absolute values of the weights, with no unit.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `n` is outside 1 to 4; or `c` has a length other than `4^n` or a number that is not finite. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.pauli_diagonal_diamond(1, [1 0.9 0.9 0.9]);
fprintf('%.12g\n', out);
```

Printed result:

```text
3.7
```

- **Method:** sums the absolute values of the weights.

### `pauli_transfer_matrix`

- **In plain words:** Writes a channel as a real table that shows what it does to the Pauli operators I, X, Y and Z. Use it when you want a real matrix and not a complex one.
- **Call:** `out = ricemath.diamond.pauli_transfer_matrix(n, j)`, or `[out, err] = ricemath.diamond.pauli_transfer_matrix(n, j)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | real scalar | none | Qubit count, integer 1..2. | Qubit count, integer 1..2. |
| `j` | real vector of interleaved re/im pairs, 32 numbers in the example | none | Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. | Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. |

- **Result:** class `double` (class `single` when any input is `single`), size 16 by 1 in the example. Contents: `(4^n)^2` real row-major PTM entries. a real table of `4^n` by `4^n` numbers, row by row.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a dimension or count is outside its limits; a range has the wrong size; a number is not finite; a probability is outside 0 to 1; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.pauli_transfer_matrix(1, [1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
0
0
0
0
1
0
0
0
0
1
0
0
0
0
1
```

- **Method:** the trace of each Pauli operator after the channel, scaled by the dimension.

### `pauli_twirl`

- **In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.
- **Call:** `out = ricemath.diamond.pauli_twirl(n, j)`, or `[out, err] = ricemath.diamond.pauli_twirl(n, j)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | real scalar | none | the number of qubits, 1 or 2. | Qubit count, integer 1..2. |
| `j` | real vector of interleaved re/im pairs, 32 numbers in the example | none | the Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers, where `d = 2^n`. | Finite Hermitian 16^n complex entries, input-first interleaved range; trace 2^n for channels. |

- **Result:** class `double` (class `single` when any input is `single`), size 4 by 1 in the example. Contents: `4^n` real Pauli probabilities. the probabilities, in the order I, X, Y, Z for each qubit. They have no unit. The function does not check that the channel is valid.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `n` is not 1 or 2; or `j` has the wrong length, a number that is not finite or is not Hermitian. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.pauli_twirl(1, [1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
0
0
0
```

- **Method:** projects the Choi matrix on each Pauli operation.

### `process_fidelity`

- **In plain words:** Tells how close a channel is to doing nothing. A result of 1 means that the channel changes nothing. A lower number means a larger change. Use it to rate a noisy gate that should do nothing.
- **Call:** `out = ricemath.diamond.process_fidelity(d, j)`, or `[out, err] = ricemath.diamond.process_fidelity(d, j)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | real scalar | none | System dimension, integer 1..4. | System dimension, integer 1..4. |
| `j` | real vector of interleaved re/im pairs, 32 numbers in the example | none | Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. | Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: process fidelity. one number from 0 to 1, with no unit.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a dimension or count is outside its limits; a range has the wrong size; a number is not finite; a probability is outside 0 to 1; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.process_fidelity(2, [1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
```

- **Method:** the overlap of the Choi matrix with the identity channel, divided by the square of the dimension.

### `psd_sqrt`

- **In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.
- **Call:** `out = ricemath.diamond.psd_sqrt(d, a)`, or `[out, err] = ricemath.diamond.psd_sqrt(d, a)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | real scalar | none | the matrix size, a count from 1 to 16. | Dimension, integer 1..16. |
| `a` | real vector of interleaved re/im pairs, 8 numbers in the example | your unit | the matrix, `d * d` complex numbers, row by row. Hermitian, with no eigenvalue below a small negative limit. Its unit is your unit. | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. Eigenvalues below -8*d*eps*max&#124;lambda&#124; fail. |

- **Result:** class `double` (class `single` when any input is `single`), size 8 by 1 in the example. Contents: `2*d*d` interleaved square-root entries. the root matrix. Its unit is the square root of the unit of `a`. Very small eigenvalues count as zero.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; an eigenvalue is clearly negative; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.psd_sqrt(2, [1 0 0 0 0 0 3 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
0
0
0
0
0
1.73205080757
0
```

- **Method:** takes the eigenvalues and directions, then roots each eigenvalue and rebuilds the matrix.

### `qubit_ptm_diamond`

- **In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.
- **Call:** `out = ricemath.diamond.qubit_ptm_diamond(a, b)`, or `[out, err] = ricemath.diamond.qubit_ptm_diamond(a, b)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | real vector, 3 numbers in the example | none | three finite numbers for the X, Y and Z entries of the first channel, with no unit. The identity entry is always 1. | Three finite dimensionless values in X,Y,Z order; positivity is not checked. |
| `b` | real vector, 3 numbers in the example | none | three numbers for the second channel, in the same form. | Three finite dimensionless values in X,Y,Z order; positivity is not checked. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: diamond distance. the diamond distance, with no unit. The function does not check that the channels are physical.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `a` or `b` has a length other than 3 or a number that is not finite. The function checks `a` first. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.qubit_ptm_diamond([0.9 0.9 0.9], [0.8 0.8 0.8]);
fprintf('%.12g\n', out);
```

Printed result:

```text
0.15
```

- **Method:** turns each channel into four Pauli probabilities and sums their absolute differences.

### `qubit_ptm_discrimination`

- **In plain words:** Gives the best chance to name the right one of two qubit channels that you give by the diagonal of their transfer matrix. You give your first guess as the prior.
- **Call:** `out = ricemath.diamond.qubit_ptm_discrimination(prior, a, b)`, or `[out, err] = ricemath.diamond.qubit_ptm_discrimination(prior, a, b)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `prior` | real scalar | none | Dimensionless finite prior in [0,1] for the first channel. | Dimensionless finite prior in [0,1] for the first channel. |
| `a` | real vector, 3 numbers in the example | none | Three finite dimensionless diagonal values in X,Y,Z order; complete positivity is assumed. | Three finite dimensionless diagonal values in X,Y,Z order; complete positivity is assumed. |
| `b` | real vector, 3 numbers in the example | none | Three finite dimensionless diagonal values in X,Y,Z order; complete positivity is assumed. | Three finite dimensionless diagonal values in X,Y,Z order; complete positivity is assumed. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: success probability. the success probability, a number from 0 to 1.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a dimension or count is outside its limits; a range has the wrong size; a number is not finite; a probability is outside 0 to 1; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.qubit_ptm_discrimination(0.5, [0.9 0.9 0.9], [0.8 0.8 0.8]);
fprintf('%.12g\n', out);
```

Printed result:

```text
0.5375
```

- **Method:** the Helstrom bound with the diamond distance of the two channels.

### `schatten_norm`

- **In plain words:** Gives the size of a matrix as one number, with a power `p` that you choose. With `p` equal to 1 it is the trace norm. With a large `p` it is close to the operator norm.
- **Call:** `out = ricemath.diamond.schatten_norm(d, a, p)`, or `[out, err] = ricemath.diamond.schatten_norm(d, a, p)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | real scalar | none | Dimension, integer 1..16. | Dimension, integer 1..16. |
| `a` | real vector of interleaved re/im pairs, 8 numbers in the example | your unit | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. |
| `p` | real scalar | none | Dimensionless exponent, finite and at least 1. | Dimensionless exponent, finite and at least 1. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: Hermitian Schatten p-norm. one number, 0 or more, in the unit of the matrix.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a dimension or count is outside its limits; a range has the wrong size; a number is not finite; a probability is outside 0 to 1; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.schatten_norm(2, [1 0 0 0 0 0 3 0], 2);
fprintf('%.12g\n', out);
```

Printed result:

```text
3.16227766017
```

- **Method:** the p-th root of the sum of the p-th powers of the absolute eigenvalues.

### `state_fidelity`

- **In plain words:** Tells how much two states look alike. A result of 1 means equal states. A result of 0 means states that a test always tells apart. Use it to compare a state that you made with the state that you wanted.
- **Call:** `out = ricemath.diamond.state_fidelity(d, rho, sigma)`, or `[out, err] = ricemath.diamond.state_fidelity(d, rho, sigma)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | real scalar | none | Dimension, integer 1..16. | Dimension, integer 1..16. |
| `rho` | real vector of interleaved re/im pairs, 8 numbers in the example | none | Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. Positive semidefinite; trace within 1/4096 of 1. | Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. Positive semidefinite; trace within 1/4096 of 1. |
| `sigma` | real vector of interleaved re/im pairs, 8 numbers in the example | none | Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. Positive semidefinite; trace within 1/4096 of 1. | Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. Positive semidefinite; trace within 1/4096 of 1. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: state fidelity. one number from 0 to 1, with no unit.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a dimension or count is outside its limits; a range has the wrong size; a number is not finite; a probability is outside 0 to 1; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.state_fidelity(2, [1 0 0 0 0 0 0 0], [0.5 0 0 0 0 0 0.5 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
0.5
```

- **Method:** the square of the trace norm of the product of the two matrix roots.

### `trace_norm`

- **In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.
- **Call:** `out = ricemath.diamond.trace_norm(d, a)`, or `[out, err] = ricemath.diamond.trace_norm(d, a)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | real scalar | none | the matrix size, a count from 1 to 16. | Dimension, integer 1..16. |
| `a` | real vector of interleaved re/im pairs, 8 numbers in the example | your unit | the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian. | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: Hermitian trace norm. one number, 0 or more, in the unit of `a`.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.trace_norm(2, [1 0 0 0 0 0 3 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
4
```

- **Method:** sums the absolute values of the eigenvalues.

### `unitarity`

- **In plain words:** Tells how much of the pure, noise-free part a channel keeps. A result of 1 means a unitary channel. A lower number means more noise that cannot be undone. Use it to see if the noise is of the random kind.
- **Call:** `out = ricemath.diamond.unitarity(n, j)`, or `[out, err] = ricemath.diamond.unitarity(n, j)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | real scalar | none | Qubit count, integer 1..2. | Qubit count, integer 1..2. |
| `j` | real vector of interleaved re/im pairs, 32 numbers in the example | none | Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. | Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: unitarity. one number from 0 to 1, with no unit.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a dimension or count is outside its limits; a range has the wrong size; a number is not finite; a probability is outside 0 to 1; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.unitarity(1, [1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
```

- **Method:** the mean of the squares of the entries of the Pauli transfer matrix, without the first row.

### `unitary_diamond_copies_from_phases`

- **In plain words:** Gives the distance between a unitary and the identity when you may use the channel several times in one test. More uses make the two easier to tell apart.
- **Call:** `out = ricemath.diamond.unitary_diamond_copies_from_phases(phases, copies)`, or `[out, err] = ricemath.diamond.unitary_diamond_copies_from_phases(phases, copies)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `phases` | real vector, 2 numbers in the example | radians | Range of 1..16 finite relative eigenphases in radians, any order. | Range of 1..16 finite relative eigenphases in radians, any order. |
| `copies` | real scalar | none | Positive integer channel-use count, 1..16777216 (wrapper limit). | Positive integer channel-use count, 1..16777216 (wrapper limit). |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: diamond distance. one number from 0 to 2, with no unit.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a dimension or count is outside its limits; a range has the wrong size; a number is not finite; a probability is outside 0 to 1; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.unitary_diamond_copies_from_phases([0 3.141592653589793], 3);
fprintf('%.12g\n', out);
```

Printed result:

```text
2
```

- **Method:** the diamond distance of the repeated channel, from the spread of the eigenphases.

### `unitary_diamond_from_phases`

- **In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.
- **Call:** `out = ricemath.diamond.unitary_diamond_from_phases(phases)`, or `[out, err] = ricemath.diamond.unitary_diamond_from_phases(phases)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `phases` | real vector, 2 numbers in the example | radians | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate. Their order and a common shift do not matter. | Range of 1..16 finite relative eigenphases in radians, any order. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: diamond distance. the diamond distance, a number from 0 to 2, with no unit.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `phases` is empty, has more than 16 values, or has a value that is not finite. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.unitary_diamond_from_phases([0 0.7853981633974483]);
fprintf('%.12g\n', out);
```

Printed result:

```text
0.76536686473
```

- **Method:** finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

### `unitary_diamond_qubit`

- **In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.
- **Call:** `out = ricemath.diamond.unitary_diamond_qubit(u, v)`, or `[out, err] = ricemath.diamond.unitary_diamond_qubit(u, v)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | real vector of interleaved re/im pairs, 8 numbers in the example | none | the first gate, 4 complex numbers (a 2 by 2 matrix, row by row), finite and unitary within 2^-12 per entry. | Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. |
| `v` | real vector of interleaved re/im pairs, 8 numbers in the example | none | the second gate, in the same form. | Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: diamond distance. the diamond distance, a number from 0 to 2, with no unit. A global phase does not change it.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. The function checks `u` first. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.unitary_diamond_qubit([1 0 0 0 0 0 1 0], [0 0 1 0 1 0 0 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
2
```

- **Method:** forms `W`, the conjugate transpose of `u` times `v`, and uses the gap of its two eigenvalues, with a stable formula.

### `unitary_discrimination_copies_from_phases`

- **In plain words:** Gives the best chance to name the right one of a unitary and the identity when you may use the channel several times. You give your first guess as the prior.
- **Call:** `out = ricemath.diamond.unitary_discrimination_copies_from_phases(prior, phases, copies)`, or `[out, err] = ricemath.diamond.unitary_discrimination_copies_from_phases(prior, phases, copies)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `prior` | real scalar | none | Dimensionless finite prior in [0,1] for the first channel. | Dimensionless finite prior in [0,1] for the first channel. |
| `phases` | real vector, 2 numbers in the example | radians | Range of 1..16 finite relative eigenphases in radians, any order. | Range of 1..16 finite relative eigenphases in radians, any order. |
| `copies` | real scalar | none | Positive integer channel-use count, 1..16777216 (wrapper limit). | Positive integer channel-use count, 1..16777216 (wrapper limit). |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: success probability. the success probability, a number from 0 to 1.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a dimension or count is outside its limits; a range has the wrong size; a number is not finite; a probability is outside 0 to 1; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.unitary_discrimination_copies_from_phases(0.5, [0 1], 3);
fprintf('%.12g\n', out);
```

Printed result:

```text
0.998747493302
```

- **Method:** the Helstrom bound with the diamond distance of the repeated channel.

### `unitary_discrimination_from_phases`

- **In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.
- **Call:** `out = ricemath.diamond.unitary_discrimination_from_phases(prior, phases)`, or `[out, err] = ricemath.diamond.unitary_discrimination_from_phases(prior, phases)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `prior` | real scalar | none | the first guess for the first gate, a finite number from 0 to 1. | Dimensionless finite prior in [0,1] for the first channel. |
| `phases` | real vector, 2 numbers in the example | radians | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate. | Range of 1..16 finite relative eigenphases in radians, any order. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: success probability. the best success probability, from 0 to 1. For equal gates, it is the larger of the prior and 1 minus the prior.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `prior` is not finite or is outside 0 to 1; or `phases` is empty, has more than 16 values, or has a value that is not finite. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.unitary_discrimination_from_phases(0.5, [0 1]);
fprintf('%.12g\n', out);
```

Printed result:

```text
0.739712769302
```

- **Method:** a formula from the prior and the sine of half of the shortest arc that holds the phases.

### `unitary_discrimination_qubit`

- **In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.
- **Call:** `out = ricemath.diamond.unitary_discrimination_qubit(prior, u, v)`, or `[out, err] = ricemath.diamond.unitary_discrimination_qubit(prior, u, v)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `prior` | real scalar | none | the first guess for the first gate, a finite number from 0 to 1. | Dimensionless finite prior in [0,1] for the first channel. |
| `u` | real vector of interleaved re/im pairs, 8 numbers in the example | none | the first gate, 4 complex numbers (a 2 by 2 matrix, row by row), unitary within 2^-12 per entry. | Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. |
| `v` | real vector of interleaved re/im pairs, 8 numbers in the example | none | the second gate, in the same form. | Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: success probability. the best success probability, from 0 to 1.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when `prior` is not finite or is outside 0 to 1; or `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.unitary_discrimination_qubit(0.5, [1 0 0 0 0 0 1 0], [0 0 1 0 1 0 0 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
```

- **Method:** the same formula as for phases, with the half gap of the two eigenvalues of the conjugate of `u` times `v`.

### `version`

- **In plain words:** Gives the version text of the library, for example to put in a log.
- **Call:** `text = ricemath.diamond.version()`
- **Inputs:** none.
- **Result:** a character row vector with the version text.
- **Errors:** none in normal use.
- **Example:**

```matlab
disp(ricemath.diamond.version());
```

Printed result:

```text
0.1.2
```

- **Method:** returns the version text that the Rust core holds.

### `weyl_channel_choi`

- **In plain words:** Builds the Choi matrix of a Weyl channel, a channel that applies one of `d * d` shift and phase operations at random. Use it to turn a list of probabilities into a matrix.
- **Call:** `out = ricemath.diamond.weyl_channel_choi(d, p)`, or `[out, err] = ricemath.diamond.weyl_channel_choi(d, p)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | real scalar | none | Dimension, integer 1..4. | Dimension, integer 1..4. |
| `p` | real vector, 4 numbers in the example | none | d*d finite dimensionless weights in [0,1], Weyl index x*d+z. | d*d finite dimensionless weights in [0,1], Weyl index x*d+z. |

- **Result:** class `double` (class `single` when any input is `single`), size 32 by 1 in the example. Contents: `2*d^4` interleaved Choi entries. the Choi matrix, `d^4` complex entries, row by row.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a dimension or count is outside its limits; a range has the wrong size; a number is not finite; a probability is outside 0 to 1; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.weyl_channel_choi(2, [1 0 0 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
0
0
0
0
0
1
0
0
0
0
0
0
0
0
0
0
0
0
0
0
0
0
0
1
0
0
0
0
0
1
0
```

- **Method:** the weighted sum of the Choi matrices of the Weyl operators.

### `weyl_channel_diamond`

- **In plain words:** Gives the distance between two Weyl channels. Each channel is a list of `d * d` probabilities. Use it to compare two such noise models.
- **Call:** `out = ricemath.diamond.weyl_channel_diamond(d, p, q)`, or `[out, err] = ricemath.diamond.weyl_channel_diamond(d, p, q)` to get the error as a value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | real scalar | none | Dimension, integer 1..16. | Dimension, integer 1..16. |
| `p` | real vector, 4 numbers in the example | none | d*d Dimensionless probabilities in [0,1]; normalized sum is a precondition. Weyl index x*d+z. | d*d Dimensionless probabilities in [0,1]; normalized sum is a precondition. Weyl index x*d+z. |
| `q` | real vector, 4 numbers in the example | none | d*d Dimensionless probabilities in [0,1]; normalized sum is a precondition. Weyl index x*d+z. | d*d Dimensionless probabilities in [0,1]; normalized sum is a precondition. Weyl index x*d+z. |

- **Result:** class `double` (class `single` when any input is `single`), size 1 by 1 in the example. Contents: diamond distance. one number from 0 to 2, with no unit.
- **Errors:** raises `ricemath:diamond:invalid_input` (or `ricemath:diamond:no_value` when a calculation does not finish) when a dimension or count is outside its limits; a range has the wrong size; a number is not finite; a probability is outside 0 to 1; or the calculation does not finish. Correct the argument that `err.field` names. A bad class or an array of the wrong shape raises `ricemath:diamond:invalid_input` from the gateway.
- **Example:**

```matlab
out = ricemath.diamond.weyl_channel_diamond(2, [1 0 0 0], [0.5 0.5 0 0]);
fprintf('%.12g\n', out);
```

Printed result:

```text
1
```

- **Method:** the trace norm of the difference of the two probability lists, for these channels.

## Errors

`out = ricemath.diamond.<name>(...)` raises a C/core failure as `ricemath:diamond:<kind_name>` with the Rust Display message. Kinds include `invalid_input`, `no_value`, `null_pointer`, `panic` and `unknown_error`. Gateway validation uses `invalid_input`.

`[out, err] = ricemath.diamond.<name>(...)` returns `[]` and an error detail struct on C/core failure; success returns `out` and `err = []`. Detail fields are `status`, `code` (same encoded C status), `kind_name`, `set`, `field`, `reason`, `message`. `field` names the core argument; the status encodes kind and C parameter position (see the C guide). Optional `expected`, `found`, `index` (`uint64`), `expected_value`, `found_value` (`double`) appear only for `set` bits 1, 2, 4, 8, 16 respectively. Gateway conversion and shape errors throw in both forms. A failing broadcast returns no partial result. The second output is always error detail; `hermitian_eigen` packs eigenvalues and eigenvectors together in `out`.

## Number types

- Calls accept full, nonsparse real arrays. Native complex arrays are rejected: give the real and imaginary parts as interleaved pairs.
- Any `single` argument selects single precision and a `single` result. Otherwise the result is `double`.
- Integer and logical inputs convert to `double`. Dimensions and counts must be whole numbers in range.
- Only `depolarizing_diamond`, `dephasing_diamond` and `depolarizing_discrimination` broadcast scalars over real arrays of equal shape, and keep that shape. Other calls give a column vector, also for one number.
- `version()` returns text.

## Accuracy

The package copies the results of the Rust core and does not round them in double precision. In single precision the values round once to binary32. The project compared its values with Python numbers in `float64`. It covers 23 functions of the Rust crate for single and double precision, and the largest difference is 9.549 in double and 7.634 in single, in units of `eps*scale`. `eps` is `2^-52` for double and `2^-23` for single. These limits belong to the test cases and are not a guarantee for all inputs. The Octave tests also compare every result of this package with the result of the Rust code, bit for bit, in both precisions.

## Release notes

- Unreleased: `ricemath.diamond` for MATLAB and Octave is in this repository, in no package registry. Build it from a checkout. It has 37 functions in double and single precision, and the Octave package `ricemath-diamond-0.1.2.tar.gz`.

The full list of changes is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-diamond/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-diamond/issues).

## Technical notes

These notes are for maintainers.

### MATLAB build notes

Adapt library filenames and system libraries on other platforms. The gateway uses the separate-complex API (`-R2017b`). The gate checks Octave only: MATLAB compilation and execution were not run because no licence is available. MATLAB `checkcode` remains an owner step under D54.

### Bits

The gateway delegates all numerical work to C exports calling Rust. Copying preserves f64 bits; f32 values round through binary32, including integer counts beyond its exact range. Transcendentals use the core's `libm`. Tests replay every generated fixture against Rust-runner bits in both precisions, including failure codes and details. Printed decimals are for display; compare bits with `typecast`. Fixtures are never hand edited.

### Lint and tests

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
