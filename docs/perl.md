# Math::RiceMath::Diamond, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily. A large number means that a test can tell them apart almost every time. A quantum computer maker uses it to ask: "How far is my real gate from the perfect gate?" The library also tells you the best chance to guess which of two machines you hold. For example, a perfect "do nothing" gate and a gate that flips the system are far apart: the library gives the largest distance, 2. You can use the library from several languages. It needs no other library and no memory allocation.

The module `Math::RiceMath::Diamond` is the Perl form of the library. It calls the C library of this repository through `FFI::Platypus`. It has 37 functions. Each has a single precision twin with the suffix `_f32`.

## Install

- Perl version: 5.20 or later. Platforms: Linux and macOS (any platform where `FFI::Platypus` 2.00 or later works).
- Perl modules: `FFI::Platypus` 2.00 or later. The tests also need `Test2::V0`.
- Release status: the module is in this repository and in no package registry. Build it from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-diamond.git
cd ricemath-diamond
cargo build --release -p ricemath-diamond-capi
export RICEMATH_DIAMOND_LIB="$PWD/target/release/libricemath_diamond_capi.so"
```

- On macOS the library file ends with `.dylib`. If you do not set `RICEMATH_DIAMOND_LIB`, the module looks in `target/release` of the checkout.
- Run a script with `perl -Iperl/lib script.pl`. The import line is `use Math::RiceMath::Diamond qw(trace_norm);`. You can import any function name of this page.

## Quick start

The first program gets a result. The second program shows an error.

```perl
use Math::RiceMath::Diamond qw(trace_norm);
my $norm = trace_norm( 2, [ [ 1, 0 ], [ 0, 0 ], [ 0, 0 ], [ -1, 0 ] ] );
printf "%.6g\n", $norm;
```

```text
2
```

```perl
use Math::RiceMath::Diamond qw(hermitian_eigenvalues);
my $ok = eval { hermitian_eigenvalues( 0, [], [] ); 1 };
if ( !$ok ) {
    my $error = $@;
    print ref($error), "\n";
    print $error->kind_name, ": ", $error->field, ": ", $error->reason, "\n";
    print "$error\n";
}
```

```text
Math::RiceMath::Diamond::Error::InvalidInput
invalid_input: d: must be in 1 ..= MAX_DIM
invalid_input: d: must be in 1 ..= MAX_DIM
```

## Functions

Complex numbers are `[re, im]` pairs. Matrices are array references, row by row. You make the output array references the right size before the call. The call fills them. Each example is a complete script.

| Function | What it does |
|---|---|
| [`choi_from_kraus`](#choi_from_kraus) | Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. |
| [`choi_of_unitary`](#choi_of_unitary) | Gives the Choi matrix of one perfect gate. |
| [`choi_output_trace`](#choi_output_trace) | Sums out the output part of a Choi matrix. |
| [`diamond_bounds`](#diamond_bounds) | Gives a lower and an upper limit for the diamond norm of one map. |
| [`diamond_distance_bounds`](#diamond_distance_bounds) | Gives a lower and an upper limit for how far apart two channels are. |
| [`diamond_lower_at`](#diamond_lower_at) | Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. |
| [`diamond_lower_product`](#diamond_lower_product) | Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. |
| [`hermitian_eigenvalues`](#hermitian_eigenvalues) | Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. |
| [`hermitian_eigen`](#hermitian_eigen) | Finds the eigenvalues of a matrix and also the direction that goes with each one. |
| [`psd_sqrt`](#psd_sqrt) | Finds the square root of a matrix that has no negative eigenvalue. |
| [`trace_norm`](#trace_norm) | Gives the total size of a matrix: it adds the absolute values of all eigenvalues. |
| [`operator_norm`](#operator_norm) | Gives the largest size that a matrix can stretch anything by. |
| [`schatten_norm`](#schatten_norm) | Gives one size number of a matrix. |
| [`state_fidelity`](#state_fidelity) | Tells you how close two quantum states are. |
| [`pauli_diagonal_diamond`](#pauli_diagonal_diamond) | Gives the exact diamond norm of a channel built from Pauli operations with weights. |
| [`pauli_channel_diamond`](#pauli_channel_diamond) | Tells you how far apart two Pauli channels are. |
| [`qubit_ptm_diamond`](#qubit_ptm_diamond) | Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. |
| [`depolarizing_diamond`](#depolarizing_diamond) | Tells you how far apart two depolarizing channels are. |
| [`weyl_channel_diamond`](#weyl_channel_diamond) | Tells you how far apart two Weyl channels are. |
| [`dephasing_diamond`](#dephasing_diamond) | Tells you how far apart two dephasing channels are. |
| [`weyl_channel_choi`](#weyl_channel_choi) | Builds the Choi matrix of a Weyl channel from its probabilities. |
| [`pauli_twirl`](#pauli_twirl) | Turns a channel into the Pauli channel that has the same average error. |
| [`average_gate_fidelity`](#average_gate_fidelity) | Tells you how close a channel is to doing nothing, on average over all input states. |
| [`pauli_transfer_matrix`](#pauli_transfer_matrix) | Writes a channel as a table of real numbers that shows how it changes each Pauli operation. |
| [`process_fidelity`](#process_fidelity) | Tells you how close a channel is to doing nothing, for an input that is entangled with a copy of itself. |
| [`unitarity`](#unitarity) | Tells you how much of a channel is a perfect, reversible change. |
| [`unitary_diamond_from_phases`](#unitary_diamond_from_phases) | Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". |
| [`unitary_diamond_qubit`](#unitary_diamond_qubit) | Tells you how far apart two one-qubit gates are, from their matrices. |
| [`unitary_diamond_copies_from_phases`](#unitary_diamond_copies_from_phases) | Tells you how far apart two unitary gates are when you may use the gate `copies` times in a row. |
| [`copies_for_perfect_discrimination`](#copies_for_perfect_discrimination) | Tells you how many uses of two unitary gates you need to tell them apart with no error. |
| [`helstrom_success`](#helstrom_success) | Tells you the best chance to name the right state when you hold one of two known states. |
| [`unitary_discrimination_from_phases`](#unitary_discrimination_from_phases) | Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". |
| [`unitary_discrimination_qubit`](#unitary_discrimination_qubit) | Tells you the best chance to guess which of two one-qubit gates you hold. |
| [`unitary_discrimination_copies_from_phases`](#unitary_discrimination_copies_from_phases) | Tells you the best chance to name the right unitary gate when you hold one of two known gates and may use the gate `copies` times in a row. |
| [`pauli_channel_discrimination`](#pauli_channel_discrimination) | Tells you the best chance to name the right Pauli channel when you hold one of two known ones. |
| [`depolarizing_discrimination`](#depolarizing_discrimination) | Tells you the best chance to name the right depolarizing channel when you hold one of two known ones. |
| [`qubit_ptm_discrimination`](#qubit_ptm_discrimination) | Tells you the best chance to name the right qubit channel when you hold one of two known ones. |


### `choi_from_kraus`

- **In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.

- **Call:** `choi_from_kraus(d_in, d_out, kraus, out)` from `Math::RiceMath::Diamond`. Single precision: `choi_from_kraus_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d_in` | integer | count | the input size | A count from 1 to 16. |
| `d_out` | integer | count | the output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
| `kraus` | array reference of `[re, im]` pairs | none | one or more blocks | Each of `d_out` rows and `d_in` columns, row by row, as complex numbers that are finite. |
| `out` | array reference of `[re, im]` pairs (output) | none | room for at least `(d_in * d_out)^2` complex numbers. | None beyond the type. |

- **Result:** The function fills the output array references and returns them. The Choi matrix in `out`, with no scaling. The function does not check that the channel keeps the trace.

- **Errors:** `d_in` or `d_out` is out of range, or the product is more than 16; `kraus` is empty, has a length that is not a whole number of blocks, or has a number that is not finite; or `out` is too short. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(choi_from_kraus);
my $kraus = [[1, 0], [0, 0], [0, 0], [1, 0]];
my $out = [([0, 0]) x 16];
choi_from_kraus(2, 2, $kraus, $out);
for my $i ( 0 .. $#{$out} ) {
    my ( $re, $im ) = @{ $out->[$i] };
    next if $re == 0 && $im == 0;
    printf "out[%d] %.6g %.6g\n", $i, $re, $im;
}
```

```text
out[0] 1 0
out[3] 1 0
out[12] 1 0
out[15] 1 0
```

- **Method:** Adds, for each Kraus block, the product of the block entries with the conjugate entries.

### `choi_of_unitary`

- **In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.

- **Call:** `choi_of_unitary(d, u, out)` from `Math::RiceMath::Diamond`. Single precision: `choi_of_unitary_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | count | the gate size | A count from 1 to 16, with `d * d` at most 16. |
| `u` | array reference of `[re, im]` pairs | none | the unitary, `d * d` complex numbers, row by row, all finite. | Each entry of `u` times its conjugate transpose, less the identity, must be within 2^-12 (about 0.000244). |
| `out` | array reference of `[re, im]` pairs (output) | none | room for at least `d^4` complex numbers. | None beyond the type. |

- **Result:** The function fills the output array references and returns them. The Choi matrix in `out`, with no scaling. Its trace is `d`.

- **Errors:** `d` is out of range, or `d * d` is more than 16; `u` has the wrong length, has a number that is not finite or is not unitary; or `out` is too short. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(choi_of_unitary);
my $u = [[0, 0], [1, 0], [1, 0], [0, 0]];
my $out = [([0, 0]) x 16];
choi_of_unitary(2, $u, $out);
for my $i ( 0 .. $#{$out} ) {
    my ( $re, $im ) = @{ $out->[$i] };
    next if $re == 0 && $im == 0;
    printf "out[%d] %.6g %.6g\n", $i, $re, $im;
}
```

```text
out[5] 1 0
out[6] 1 0
out[9] 1 0
out[10] 1 0
```

- **Method:** The Kraus form with one block, `u`.

### `choi_output_trace`

- **In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.

- **Call:** `choi_output_trace(d_in, d_out, j, out)` from `Math::RiceMath::Diamond`. Single precision: `choi_output_trace_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d_in` | integer | count | the input size | A count from 1 to 16. |
| `d_out` | integer | count | the output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
| `j` | array reference of `[re, im]` pairs | none | the Choi matrix | `(d_in * d_out)^2` complex numbers that are finite, row by row. |
| `out` | array reference of `[re, im]` pairs (output) | none | room for at least `d_in * d_in` complex numbers. | None beyond the type. |

- **Result:** The function fills the output array references and returns them. A `d_in` by `d_in` matrix in `out`. It is the identity for a Choi matrix with no scaling of a channel that keeps the trace.

- **Errors:** `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length or a number that is not finite; or `out` is too short. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(choi_output_trace);
my $j = [[1, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [1, 0]];
my $out = [([0, 0]) x 4];
choi_output_trace(2, 2, $j, $out);
for my $i ( 0 .. $#{$out} ) {
    my ( $re, $im ) = @{ $out->[$i] };
    next if $re == 0 && $im == 0;
    printf "out[%d] %.6g %.6g\n", $i, $re, $im;
}
```

```text
out[0] 1 0
out[3] 1 0
```

- **Method:** Adds the entries of `j` that have the same output index.


### `diamond_bounds`

- **In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.

- **Call:** `diamond_bounds(d_in, d_out, j)` from `Math::RiceMath::Diamond`. Single precision: `diamond_bounds_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d_in` | integer | count | the input size | A count from 1 to 16. |
| `d_out` | integer | count | the output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
| `j` | array reference of `[re, im]` pairs | none | the Choi matrix with no scaling | `(d_in * d_out)^2` complex numbers, Hermitian, row by row. |

- **Result:** A hash reference with the keys `lower` and `upper`, both numbers. A `DiamondBounds` value with a `lower` and an `upper` number, with no unit. The two numbers can differ.

- **Errors:** `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct. Perl throws `Math::RiceMath::Diamond::Error::NoValue` when the calculation has no value. Correct the input.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(diamond_bounds);
my $j = [[0, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [0, 0]];
my $bounds = diamond_bounds(2, 2, $j);
printf "%.6g %.6g\n", $bounds->{lower}, $bounds->{upper};
```

```text
1 1
```

- **Method:** The lower limit is the trace norm of `j` over `d_in`; the upper limit is the largest eigenvalue of the output trace of the absolute value of `j`, and never below the lower limit.

### `diamond_distance_bounds`

- **In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.

- **Call:** `diamond_distance_bounds(d_in, d_out, j1, j2)` from `Math::RiceMath::Diamond`. Single precision: `diamond_distance_bounds_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d_in` | integer | count | the input size | A count from 1 to 16. |
| `d_out` | integer | count | the output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
| `j1` | array reference of `[re, im]` pairs | none | the first Choi matrix with no scaling | Hermitian, `(d_in * d_out)^2` complex numbers. |
| `j2` | array reference of `[re, im]` pairs | none | the second Choi matrix | In the same form. |

- **Result:** A hash reference with the keys `lower` and `upper`, both numbers. A `DiamondBounds` value with a `lower` and an `upper` number, with no unit. Equal inputs give 0 and 0.

- **Errors:** `d_in` or `d_out` is out of range, or the product is more than 16; `j1` or `j2` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct. Perl throws `Math::RiceMath::Diamond::Error::NoValue` when the calculation has no value. Correct the input.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(diamond_distance_bounds);
my $j1 = [[1, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [1, 0]];
my $j2 = [[1, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [1, 0]];
my $bounds = diamond_distance_bounds(2, 2, $j1, $j2);
printf "%.6g %.6g\n", $bounds->{lower}, $bounds->{upper};
```

```text
1 1
```

- **Method:** The bounds of `diamond_bounds` for the difference `j1 - j2`.

### `diamond_lower_at`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.

- **Call:** `diamond_lower_at(d_in, d_out, j, sigma)` from `Math::RiceMath::Diamond`. Single precision: `diamond_lower_at_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d_in` | integer | count | the input size | A count from 1 to 16. |
| `d_out` | integer | count | the output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
| `j` | array reference of `[re, im]` pairs | none | the Hermitian Choi matrix of the difference | `(d_in * d_out)^2` complex numbers. |
| `sigma` | array reference of `[re, im]` pairs | none | the input state | `d_in * d_in` complex numbers, Hermitian, with trace 1 within 2^-12 and no negative eigenvalue. |

- **Result:** A number. One number with no unit. It is a lower limit; it can be below the true value.

- **Errors:** A size is out of range; `j` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; the trace of `sigma` is not 1 within 2^-12; `sigma` has a clearly negative eigenvalue; or the calculation does not finish. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct. Perl throws `Math::RiceMath::Diamond::Error::NoValue` when the calculation has no value. Correct the input.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(diamond_lower_at);
my $j = [[0, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [0, 0]];
my $sigma = [[0.5, 0], [0, 0], [0, 0], [0.5, 0]];
my $value = diamond_lower_at(2, 2, $j, $sigma);
printf "%.6g\n", $value;
```

```text
1
```

- **Method:** Takes the trace norm of the output of `j` with the square root of `sigma` on both sides of the input part.

### `diamond_lower_product`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.

- **Call:** `diamond_lower_product(d_in, d_out, j, ket)` from `Math::RiceMath::Diamond`. Single precision: `diamond_lower_product_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d_in` | integer | count | the input size | A count from 1 to 16. |
| `d_out` | integer | count | the output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
| `j` | array reference of `[re, im]` pairs | none | the Hermitian Choi matrix of the difference | `(d_in * d_out)^2` complex numbers. |
| `ket` | array reference of `[re, im]` pairs | none | `d_in` complex amplitudes | Finite, with squared length 1 within 2^-12. |

- **Result:** A number. One number with no unit. It is a lower limit; it can be below the true value.

- **Errors:** A size is out of range; `j` has the wrong length, a number that is not finite or is not Hermitian; `ket` has the wrong length, a number that is not finite or a squared length that is not 1 within 2^-12; or the calculation does not finish. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct. Perl throws `Math::RiceMath::Diamond::Error::NoValue` when the calculation has no value. Correct the input.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(diamond_lower_product);
my $j = [[0, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [0, 0]];
my $ket = [[1, 0], [0, 0]];
my $value = diamond_lower_product(2, 2, $j, $ket);
printf "%.6g\n", $value;
```

```text
0
```

- **Method:** Forms the output matrix for the input `ket` and takes its trace norm.


### `hermitian_eigenvalues`

- **In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"

- **Call:** `hermitian_eigenvalues(d, a, values)` from `Math::RiceMath::Diamond`. Single precision: `hermitian_eigenvalues_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | count | the matrix size | A count from 1 to 16. |
| `a` | array reference of `[re, im]` pairs | your unit | the matrix, `d * d` complex numbers, row by row. | All numbers are finite. The matrix must be Hermitian. Its unit is your unit. |
| `values` | array reference of numbers (output) | none | room for the result | At least `d` numbers. |

- **Result:** The function fills the output array references and returns them. The eigenvalues in `values`, in rising order, in the unit of `a`.

- **Errors:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` is too short; or the calculation does not finish. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct. Perl throws `Math::RiceMath::Diamond::Error::NoValue` when the calculation has no value. Correct the input.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(hermitian_eigenvalues);
my $a = [[2, 0], [0, 1], [0, -1], [2, 0]];
my $values = [(0) x 2];
hermitian_eigenvalues(2, $a, $values);
for my $i ( 0 .. $#{$values} ) {
    next if $values->[$i] == 0;
    printf "values[%d] %.6g\n", $i, $values->[$i];
}
```

```text
values[0] 1
values[1] 3
```

- **Method:** Jacobi rotations on the lower triangle of the matrix.

### `hermitian_eigen`

- **In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.

- **Call:** `hermitian_eigen(d, a, values, vectors)` from `Math::RiceMath::Diamond`. Single precision: `hermitian_eigen_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | count | the matrix size | A count from 1 to 16. |
| `a` | array reference of `[re, im]` pairs | your unit | the matrix, `d * d` complex numbers, row by row. | All numbers are finite. The matrix must be Hermitian. |
| `values` | array reference of numbers (output) | none | room for at least `d` numbers. | None beyond the type. |
| `vectors` | array reference of `[re, im]` pairs (output) | none | room for at least `d * d` complex numbers. | None beyond the type. |

- **Result:** The function fills the output array references and returns them. The eigenvalues in `values`, in rising order. Column `k` of `vectors` is the direction for `values[k]`. The directions have length 1 and are at right angles.

- **Errors:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` or `vectors` is too short; or the calculation does not finish. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct. Perl throws `Math::RiceMath::Diamond::Error::NoValue` when the calculation has no value. Correct the input.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(hermitian_eigen);
my $a = [[2, 0], [0, 1], [0, -1], [2, 0]];
my $values = [(0) x 2];
my $vectors = [([0, 0]) x 4];
hermitian_eigen(2, $a, $values, $vectors);
for my $i ( 0 .. $#{$values} ) {
    next if $values->[$i] == 0;
    printf "values[%d] %.6g\n", $i, $values->[$i];
}
for my $i ( 0 .. $#{$vectors} ) {
    my ( $re, $im ) = @{ $vectors->[$i] };
    next if $re == 0 && $im == 0;
    printf "vectors[%d] %.6g %.6g\n", $i, $re, $im;
}
```

```text
values[0] 1
values[1] 3
vectors[0] 0.707107 0
vectors[1] 0.707107 0
vectors[2] 0 0.707107
vectors[3] 0 -0.707107
```

- **Method:** Jacobi rotations on the lower triangle of the matrix, with the rotations collected for the vectors.

### `psd_sqrt`

- **In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.

- **Call:** `psd_sqrt(d, a, out)` from `Math::RiceMath::Diamond`. Single precision: `psd_sqrt_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | count | the matrix size | A count from 1 to 16. |
| `a` | array reference of `[re, im]` pairs | your unit | the matrix, `d * d` complex numbers, row by row. | Hermitian, with no eigenvalue below a small negative limit. Its unit is your unit. |
| `out` | array reference of `[re, im]` pairs (output) | none | room for at least `d * d` complex numbers. | None beyond the type. |

- **Result:** The function fills the output array references and returns them. The root matrix in `out`. Its unit is the square root of the unit of `a`. Very small eigenvalues count as zero.

- **Errors:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `out` is too short; an eigenvalue is clearly negative; or the calculation does not finish. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct. Perl throws `Math::RiceMath::Diamond::Error::NoValue` when the calculation has no value. Correct the input.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(psd_sqrt);
my $a = [[4, 0], [0, 0], [0, 0], [1, 0]];
my $out = [([0, 0]) x 4];
psd_sqrt(2, $a, $out);
for my $i ( 0 .. $#{$out} ) {
    my ( $re, $im ) = @{ $out->[$i] };
    next if $re == 0 && $im == 0;
    printf "out[%d] %.6g %.6g\n", $i, $re, $im;
}
```

```text
out[0] 2 0
out[3] 1 0
```

- **Method:** Takes the eigenvalues and directions, then roots each eigenvalue and rebuilds the matrix.

### `trace_norm`

- **In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.

- **Call:** `trace_norm(d, a)` from `Math::RiceMath::Diamond`. Single precision: `trace_norm_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | count | the matrix size | A count from 1 to 16. |
| `a` | array reference of `[re, im]` pairs | your unit | the matrix, `d * d` complex numbers, row by row. | All numbers are finite. The matrix must be Hermitian. |

- **Result:** A number. One number, 0 or more, in the unit of `a`.

- **Errors:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct. Perl throws `Math::RiceMath::Diamond::Error::NoValue` when the calculation has no value. Correct the input.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(trace_norm);
my $a = [[2, 0], [0, 1], [0, -1], [2, 0]];
my $value = trace_norm(2, $a);
printf "%.6g\n", $value;
```

```text
4
```

- **Method:** Sums the absolute values of the eigenvalues.

### `operator_norm`

- **In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.

- **Call:** `operator_norm(d, a)` from `Math::RiceMath::Diamond`. Single precision: `operator_norm_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | count | the matrix size | A count from 1 to 16. |
| `a` | array reference of `[re, im]` pairs | your unit | the matrix, `d * d` complex numbers, row by row. | All numbers are finite. The matrix must be Hermitian. |

- **Result:** A number. One number, 0 or more, in the unit of `a`.

- **Errors:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct. Perl throws `Math::RiceMath::Diamond::Error::NoValue` when the calculation has no value. Correct the input.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(operator_norm);
my $a = [[2, 0], [0, 1], [0, -1], [2, 0]];
my $value = operator_norm(2, $a);
printf "%.6g\n", $value;
```

```text
3
```

- **Method:** Takes the largest absolute value of the eigenvalues.

### `schatten_norm`

- **In plain words:** Gives one size number of a matrix. The number `p` picks how the singular values count: `p = 1` is the trace norm, and a large `p` gives nearly the operator norm. Use it when you need a norm between those two.

- **Call:** `schatten_norm(d, a, p)` from `Math::RiceMath::Diamond`. Single precision: `schatten_norm_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | count | the matrix size | A count from 1 to 16. |
| `a` | array reference of `[re, im]` pairs | your unit | the matrix, `d * d` complex numbers, row by row, all finite. | The matrix must be Hermitian. Its unit is your unit. |
| `p` | number | none | the norm order | A finite number of at least 1. |

- **Result:** A number. The norm, a number of at least 0, in the unit of `a`.

- **Errors:** `d` is outside 1 to 16; or `a` has the wrong length, a number that is not finite or is not Hermitian; or `p` is not finite or is less than 1; or the calculation does not finish. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct. Perl throws `Math::RiceMath::Diamond::Error::NoValue` when the calculation has no value. Correct the input.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(schatten_norm);
my $a = [[2, 0], [0, 1], [0, -1], [2, 0]];
my $value = schatten_norm(2, $a, 2.0);
printf "%.6g\n", $value;
```

```text
3.16228
```

- **Method:** The `p`-th root of the sum of the `p`-th powers of the absolute eigenvalues.

### `state_fidelity`

- **In plain words:** Tells you how close two quantum states are. A result of 1 means equal states. A result of 0 means states that a test can always tell apart.

- **Call:** `state_fidelity(d, rho, sigma)` from `Math::RiceMath::Diamond`. Single precision: `state_fidelity_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | count | the state size | A count from 1 to 16. |
| `rho` | array reference of `[re, im]` pairs | none | the first state | `d * d` complex numbers, Hermitian, row by row. |
| `sigma` | array reference of `[re, im]` pairs | none | the second state | In the same form. |

- **Result:** A number. The fidelity, a number from 0 to 1, with no unit. You must give states with trace 1 and no negative eigenvalue.

- **Errors:** `d` is outside 1 to 16; or `rho` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct. Perl throws `Math::RiceMath::Diamond::Error::NoValue` when the calculation has no value. Correct the input.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(state_fidelity);
my $rho = [[1, 0], [0, 0], [0, 0], [0, 0]];
my $sigma = [[0.5, 0], [0, 0], [0, 0], [0.5, 0]];
my $value = state_fidelity(2, $rho, $sigma);
printf "%.6g\n", $value;
```

```text
0.5
```

- **Method:** The square of the trace norm of the product of the square roots of the two states.


### `pauli_diagonal_diamond`

- **In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.

- **Call:** `pauli_diagonal_diamond(n, c)` from `Math::RiceMath::Diamond`. Single precision: `pauli_diagonal_diamond_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | count | the number of qubits | A count from 1 to 4. |
| `c` | array reference of numbers | none | `4^n` finite weights, with no unit, in the order I, X, Y, Z for each qubit (the first qubit is the most significant). | The weights can be negative. |

- **Result:** A number. The sum of the absolute values of the weights, with no unit.

- **Errors:** `n` is outside 1 to 4; or `c` has a length other than `4^n` or a number that is not finite. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(pauli_diagonal_diamond);
my $c = [1.0, 0.9, 0.9, 0.8];
my $value = pauli_diagonal_diamond(1, $c);
printf "%.6g\n", $value;
```

```text
3.6
```

- **Method:** Sums the absolute values of the weights.

### `pauli_channel_diamond`

- **In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.

- **Call:** `pauli_channel_diamond(n, p, q)` from `Math::RiceMath::Diamond`. Single precision: `pauli_channel_diamond_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | count | the number of qubits | A count from 1 to 4. |
| `p` | array reference of numbers | none | `4^n` probabilities of the first channel | Each from 0 to 1, in the order I, X, Y, Z for each qubit. |
| `q` | array reference of numbers | none | the probabilities of the second channel | In the same form. |

- **Result:** A number. The diamond distance, with no unit. It is the sum of `|p - q|` over all entries. The sums of `p` and `q` are not checked.

- **Errors:** `n` is outside 1 to 4; or `p` or `q` has a length other than `4^n`, a number that is not finite, or a number outside 0 to 1. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(pauli_channel_diamond);
my $p = [0.7, 0.1, 0.1, 0.1];
my $q = [0.25, 0.25, 0.25, 0.25];
my $value = pauli_channel_diamond(1, $p, $q);
printf "%.6g\n", $value;
```

```text
0.9
```

- **Method:** Sums the absolute differences of the probabilities.

### `qubit_ptm_diamond`

- **In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.

- **Call:** `qubit_ptm_diamond(a, b)` from `Math::RiceMath::Diamond`. Single precision: `qubit_ptm_diamond_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | array reference of numbers | none | three finite numbers for the X, Y and Z entries of the first channel, with no unit. | The identity entry is always 1. |
| `b` | array reference of numbers | none | three numbers for the second channel | In the same form. |

- **Result:** A number. The diamond distance, with no unit. The function does not check that the channels are physical.

- **Errors:** `a` or `b` has a length other than 3 or a number that is not finite. The function checks `a` first. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(qubit_ptm_diamond);
my $a = [0.9, 0.9, 0.8];
my $b = [1.0, 1.0, 1.0];
my $value = qubit_ptm_diamond($a, $b);
printf "%.6g\n", $value;
```

```text
0.2
```

- **Method:** Turns each channel into four Pauli probabilities and sums their absolute differences.

### `depolarizing_diamond`

- **In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.

- **Call:** `depolarizing_diamond(d, p, q)` from `Math::RiceMath::Diamond`. Single precision: `depolarizing_diamond_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | count | the system size, a count from 1 to 16. | It is the dimension, and not the number of qubits. |
| `p` | number | none | the weight of the first channel | A finite number with no unit. |
| `q` | number | none | the weight of the second channel | In the same form. |

- **Result:** A number. The diamond distance, with no unit. It is 0 when `d` is 1.

- **Errors:** `d` is outside 1 to 16; or `p` or `q` is not finite. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(depolarizing_diamond);
my $value = depolarizing_diamond(2, 0.1, 0.3);
printf "%.6g\n", $value;
```

```text
0.3
```

- **Method:** The formula 2 times `|p - q|` times `(d^2 - 1)` over `d^2`.

### `weyl_channel_diamond`

- **In plain words:** Tells you how far apart two Weyl channels are. A Weyl channel applies one of `d * d` shift-and-phase operations at random. Use it for noisy systems of 1 to 4 levels.

- **Call:** `weyl_channel_diamond(d, p, q)` from `Math::RiceMath::Diamond`. Single precision: `weyl_channel_diamond_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | count | the system size | A count from 1 to 4. |
| `p` | array reference of numbers | none | the probabilities of the first channel | `d * d` finite numbers from 0 to 1. |
| `q` | array reference of numbers | none | the probabilities of the second channel | In the same form. |

- **Result:** A number. The diamond distance, a number with no unit, from 0 to 2.

- **Errors:** `d` is outside 1 to 4; or `p` or `q` has the wrong length or a number that is not finite or is outside 0 to 1. The sums of `p` and `q` are not checked. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(weyl_channel_diamond);
my $p = [0.7, 0.1, 0.1, 0.1];
my $q = [0.25, 0.25, 0.25, 0.25];
my $value = weyl_channel_diamond(2, $p, $q);
printf "%.6g\n", $value;
```

```text
0.9
```

- **Method:** The sum of the absolute differences of the probabilities.

### `dephasing_diamond`

- **In plain words:** Tells you how far apart two dephasing channels are. A dephasing channel keeps the 0 and 1 levels and blurs the phase between them. Use it when the only noise is phase noise.

- **Call:** `dephasing_diamond(d, p, q)` from `Math::RiceMath::Diamond`. Single precision: `dephasing_diamond_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | count | the system size | A count from 1 to 16. |
| `p` | number | none | the weight of the first channel | A finite number with no unit. |
| `q` | number | none | the weight of the second channel | In the same form. |

- **Result:** A number. The diamond distance, a number with no unit.

- **Errors:** `d` is outside 1 to 16; or `p` or `q` is not finite. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(dephasing_diamond);
my $value = dephasing_diamond(2, 0.1, 0.3);
printf "%.6g\n", $value;
```

```text
0.2
```

- **Method:** The closed formula `2 * |p - q| * (d - 1) / d`.

### `weyl_channel_choi`

- **In plain words:** Builds the Choi matrix of a Weyl channel from its probabilities. Use it to pass a noisy channel to the other functions of this library.

- **Call:** `weyl_channel_choi(d, p, out)` from `Math::RiceMath::Diamond`. Single precision: `weyl_channel_choi_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | count | the system size | A count from 1 to 4. |
| `p` | array reference of numbers | none | the probabilities of the channel | `d * d` finite numbers from 0 to 1. |
| `out` | array reference of `[re, im]` pairs (output) | none | room for the result | At least `d^4` complex numbers. |

- **Result:** The function fills the output array references and returns them. The Choi matrix with no scaling, row by row, in `out`. The entries have no unit.

- **Errors:** `d` is outside 1 to 4; or `p` has the wrong length or a number that is not finite or is outside 0 to 1; or `out` is too short. The sum of `p` is not checked. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(weyl_channel_choi);
my $p = [0.7, 0.1, 0.1, 0.1];
my $out = [([0, 0]) x 16];
weyl_channel_choi(2, $p, $out);
for my $i ( 0 .. $#{$out} ) {
    my $re = $out->[$i][0];
    next if $re == 0;
    printf "out[%d] %.6g\n", $i, $re;
}
```

```text
out[0] 0.8
out[3] 0.6
out[5] 0.2
out[10] 0.2
out[12] 0.6
out[15] 0.8
```

- **Method:** The sum of the probabilities times the Choi matrices of the shift-and-phase operations.


### `pauli_twirl`

- **In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.

- **Call:** `pauli_twirl(n, j, out)` from `Math::RiceMath::Diamond`. Single precision: `pauli_twirl_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | count | the number of qubits | 1 or 2. |
| `j` | array reference of `[re, im]` pairs | none | the Choi matrix with no scaling | Hermitian, with `d^4` finite complex numbers, where `d = 2^n`. |
| `out` | array reference of numbers (output) | none | room for at least `4^n` numbers. | None beyond the type. |

- **Result:** The function fills the output array references and returns them. The probabilities in `out`, in the order I, X, Y, Z for each qubit. They have no unit. The function does not check that the channel is valid.

- **Errors:** `n` is not 1 or 2; `j` has the wrong length, a number that is not finite or is not Hermitian; or `out` is too short. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(pauli_twirl);
my $j = [[1, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [1, 0]];
my $out = [(0) x 4];
pauli_twirl(1, $j, $out);
for my $i ( 0 .. $#{$out} ) {
    next if $out->[$i] == 0;
    printf "out[%d] %.6g\n", $i, $out->[$i];
}
```

```text
out[0] 1
```

- **Method:** Projects the Choi matrix on each Pauli operation.

### `average_gate_fidelity`

- **In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.

- **Call:** `average_gate_fidelity(d, j)` from `Math::RiceMath::Diamond`. Single precision: `average_gate_fidelity_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | count | the system size, a count from 1 to 4. | It is the dimension, and not the number of qubits. |
| `j` | array reference of `[re, im]` pairs | none | the Choi matrix with no scaling | Hermitian, with `d^4` finite complex numbers. |

- **Result:** A number. A number with no unit, up to 1. The function does not check that the channel is valid.

- **Errors:** `d` is outside 1 to 4; or `j` has the wrong length, a number that is not finite or is not Hermitian. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(average_gate_fidelity);
my $j = [[1, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [1, 0]];
my $value = average_gate_fidelity(2, $j);
printf "%.6g\n", $value;
```

```text
1
```

- **Method:** Finds the process fidelity from the diagonal terms of `j`, then uses `(d * F + 1) / (d + 1)`.

### `pauli_transfer_matrix`

- **In plain words:** Writes a channel as a table of real numbers that shows how it changes each Pauli operation. Use it to read the noise of a gate by eye.

- **Call:** `pauli_transfer_matrix(n, j, out)` from `Math::RiceMath::Diamond`. Single precision: `pauli_transfer_matrix_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | count | the number of qubits | 1 or 2. |
| `j` | array reference of `[re, im]` pairs | none | the Choi matrix with no scaling | Hermitian, with `d^4` finite complex numbers, where `d = 2^n`. |
| `out` | array reference of numbers (output) | none | room for at least `16^n` real numbers. | None beyond the type. |

- **Result:** The function fills the output array references and returns them. The transfer matrix, row by row, in `out`. The entries have no unit. The order of rows and columns is I, X, Y, Z for each qubit.

- **Errors:** `n` is outside 1 to 2; or `j` has the wrong length, a number that is not finite or is not Hermitian; or `out` is too short. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(pauli_transfer_matrix);
my $j = [[1, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [1, 0]];
my $out = [(0) x 16];
pauli_transfer_matrix(1, $j, $out);
for my $i ( 0 .. $#{$out} ) {
    next if $out->[$i] == 0;
    printf "out[%d] %.6g\n", $i, $out->[$i];
}
```

```text
out[0] 1
out[5] 1
out[10] 1
out[15] 1
```

- **Method:** Each entry is the real part of the trace of one Pauli operation times the channel applied to another, divided by `d`.

### `process_fidelity`

- **In plain words:** Tells you how close a channel is to doing nothing, for an input that is entangled with a copy of itself. A result of 1 means a perfect "do nothing".

- **Call:** `process_fidelity(d, j)` from `Math::RiceMath::Diamond`. Single precision: `process_fidelity_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | count | the system size | A count from 1 to 4. |
| `j` | array reference of `[re, im]` pairs | none | the Choi matrix with no scaling | Hermitian, with `d^4` finite complex numbers. |

- **Result:** A number. A number with no unit, up to 1. The function does not check that the channel is valid.

- **Errors:** `d` is outside 1 to 4; or `j` has the wrong length, a number that is not finite or is not Hermitian. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(process_fidelity);
my $j = [[1, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [1, 0]];
my $value = process_fidelity(2, $j);
printf "%.6g\n", $value;
```

```text
1
```

- **Method:** The overlap of the Choi matrix with the Choi matrix of doing nothing, divided by `d^2`.

### `unitarity`

- **In plain words:** Tells you how much of a channel is a perfect, reversible change. A result of 1 means a unitary channel. A smaller result means more noise.

- **Call:** `unitarity(n, j)` from `Math::RiceMath::Diamond`. Single precision: `unitarity_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | count | the number of qubits | 1 or 2. |
| `j` | array reference of `[re, im]` pairs | none | the Choi matrix with no scaling | Hermitian, with `d^4` finite complex numbers, where `d = 2^n`. |

- **Result:** A number. A number with no unit, up to 1. The function assumes that the channel keeps the trace and does not check it.

- **Errors:** `n` is outside 1 to 2; or `j` has the wrong length, a number that is not finite or is not Hermitian. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(unitarity);
my $j = [[1, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [1, 0]];
my $value = unitarity(1, $j);
printf "%.6g\n", $value;
```

```text
1
```

- **Method:** The sum of the squares of the transfer matrix entries that are not in the first row or column, divided by `d^2 - 1`.


### `unitary_diamond_from_phases`

- **In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.

- **Call:** `unitary_diamond_from_phases(phases)` from `Math::RiceMath::Diamond`. Single precision: `unitary_diamond_from_phases_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phases` | array reference of numbers | radian | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate. | Their order and a common shift do not matter. |

- **Result:** A number. The diamond distance, a number from 0 to 2, with no unit.

- **Errors:** `phases` is empty, has more than 16 values, or has a value that is not finite. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(unitary_diamond_from_phases);
my $phases = [0.0, 1.0];
my $value = unitary_diamond_from_phases($phases);
printf "%.6g\n", $value;
```

```text
0.958851
```

- **Method:** Finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

### `unitary_diamond_qubit`

- **In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.

- **Call:** `unitary_diamond_qubit(u, v)` from `Math::RiceMath::Diamond`. Single precision: `unitary_diamond_qubit_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | array reference of `[re, im]` pairs | none | the first gate | 4 complex numbers (a 2 by 2 matrix, row by row), finite and unitary within 2^-12 per entry. |
| `v` | array reference of `[re, im]` pairs | none | the second gate | In the same form. |

- **Result:** A number. The diamond distance, a number from 0 to 2, with no unit. A global phase does not change it.

- **Errors:** `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. The function checks `u` first. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(unitary_diamond_qubit);
my $u = [[1, 0], [0, 0], [0, 0], [1, 0]];
my $v = [[1, 0], [0, 0], [0, 0], [-1, 0]];
my $value = unitary_diamond_qubit($u, $v);
printf "%.6g\n", $value;
```

```text
2
```

- **Method:** Forms `W`, the conjugate transpose of `u` times `v`, and uses the gap of its two eigenvalues, with a stable formula.

### `unitary_diamond_copies_from_phases`

- **In plain words:** Tells you how far apart two unitary gates are when you may use the gate `copies` times in a row. More copies make the gates easier to tell apart.

- **Call:** `unitary_diamond_copies_from_phases(phases, copies)` from `Math::RiceMath::Diamond`. Single precision: `unitary_diamond_copies_from_phases_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phases` | array reference of numbers | radian | 1 to 16 finite angles in radians | The eigenphases of the first gate's conjugate times the second gate. |
| `copies` | integer | count | the number of uses | A whole number of at least 1. |

- **Result:** A number. The diamond distance, a number from 0 to 2, with no unit.

- **Errors:** `phases` has fewer than 1 or more than 16 numbers, or a number that is not finite; or `copies` is 0. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(unitary_diamond_copies_from_phases);
my $phases = [0.0, 1.0];
my $value = unitary_diamond_copies_from_phases($phases, 2);
printf "%.6g\n", $value;
```

```text
1.68294
```

- **Method:** The same arc formula as for one use, with the angle multiplied by `copies`.

### `copies_for_perfect_discrimination`

- **In plain words:** Tells you how many uses of two unitary gates you need to tell them apart with no error. Use it to plan an experiment.

- **Call:** `copies_for_perfect_discrimination(phases)` from `Math::RiceMath::Diamond`. Single precision: `copies_for_perfect_discrimination_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phases` | array reference of numbers | radian | 1 to 16 finite angles in radians | The eigenphases of the first gate's conjugate times the second gate. |

- **Result:** A whole number. The smallest count of uses, a whole number of at least 1.

- **Errors:** `phases` has fewer than 1 or more than 16 numbers, or a number that is not finite; or the gates are equal, or the count does not fit in 32 bits (the calculation has no value). Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct. Perl throws `Math::RiceMath::Diamond::Error::NoValue` when the calculation has no value. Correct the input.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(copies_for_perfect_discrimination);
my $phases = [0.0, 1.0];
my $count = copies_for_perfect_discrimination($phases);
printf "%d\n", $count;
```

```text
4
```

- **Method:** The smallest count `N` with `N * a >= pi`, where `a` is the width of the arc that holds the phases, in radians.


### `helstrom_success`

- **In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.

- **Call:** `helstrom_success(d, prior, rho, sigma)` from `Math::RiceMath::Diamond`. Single precision: `helstrom_success_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | integer | count | the state size | A count from 1 to 16. |
| `prior` | number | none | the first guess for the first state | From 0 to 1. |
| `rho` | array reference of `[re, im]` pairs | none | the first state | `d * d` complex numbers, Hermitian, row by row. |
| `sigma` | array reference of `[re, im]` pairs | none | the second state | In the same form. |

- **Result:** A number. The best success probability, a number from 0 to 1. Only the shape of the inputs is checked. You must give states with trace 1 and no negative eigenvalue.

- **Errors:** `d` is outside 1 to 16; `prior` is not finite or is outside 0 to 1; `rho` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct. Perl throws `Math::RiceMath::Diamond::Error::NoValue` when the calculation has no value. Correct the input.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(helstrom_success);
my $rho = [[1, 0], [0, 0], [0, 0], [0, 0]];
my $sigma = [[0.5, 0], [0, 0], [0, 0], [0.5, 0]];
my $value = helstrom_success(2, 0.5, $rho, $sigma);
printf "%.6g\n", $value;
```

```text
0.75
```

- **Method:** The Helstrom formula, one half of 1 plus the trace norm of the weighted difference of the states, with a limit of 1.

### `unitary_discrimination_from_phases`

- **In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.

- **Call:** `unitary_discrimination_from_phases(prior, phases)` from `Math::RiceMath::Diamond`. Single precision: `unitary_discrimination_from_phases_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prior` | number | none | the first guess for the first gate | A finite number from 0 to 1. |
| `phases` | array reference of numbers | radian | 1 to 16 finite angles in radians | The eigenphases of the first gate's conjugate times the second gate. |

- **Result:** A number. The best success probability, from 0 to 1. For equal gates, it is the larger of the prior and 1 minus the prior.

- **Errors:** `prior` is not finite or is outside 0 to 1; or `phases` is empty, has more than 16 values, or has a value that is not finite. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(unitary_discrimination_from_phases);
my $phases = [0.0, 1.0];
my $value = unitary_discrimination_from_phases(0.5, $phases);
printf "%.6g\n", $value;
```

```text
0.739713
```

- **Method:** A formula from the prior and the sine of half of the shortest arc that holds the phases.

### `unitary_discrimination_qubit`

- **In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.

- **Call:** `unitary_discrimination_qubit(prior, u, v)` from `Math::RiceMath::Diamond`. Single precision: `unitary_discrimination_qubit_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prior` | number | none | the first guess for the first gate | A finite number from 0 to 1. |
| `u` | array reference of `[re, im]` pairs | none | the first gate | 4 complex numbers (a 2 by 2 matrix, row by row), unitary within 2^-12 per entry. |
| `v` | array reference of `[re, im]` pairs | none | the second gate | In the same form. |

- **Result:** A number. The best success probability, from 0 to 1.

- **Errors:** `prior` is not finite or is outside 0 to 1; or `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(unitary_discrimination_qubit);
my $u = [[1, 0], [0, 0], [0, 0], [1, 0]];
my $v = [[1, 0], [0, 0], [0, 0], [-1, 0]];
my $value = unitary_discrimination_qubit(0.5, $u, $v);
printf "%.6g\n", $value;
```

```text
1
```

- **Method:** The same formula as for phases, with the half gap of the two eigenvalues of the conjugate of `u` times `v`.

### `unitary_discrimination_copies_from_phases`

- **In plain words:** Tells you the best chance to name the right unitary gate when you hold one of two known gates and may use the gate `copies` times in a row. Use it with your first guess as the prior.

- **Call:** `unitary_discrimination_copies_from_phases(prior, phases, copies)` from `Math::RiceMath::Diamond`. Single precision: `unitary_discrimination_copies_from_phases_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prior` | number | none | the first guess for the first gate | A finite number from 0 to 1. |
| `phases` | array reference of numbers | radian | 1 to 16 finite angles in radians | The eigenphases of the first gate's conjugate times the second gate. |
| `copies` | integer | count | the number of uses | A whole number of at least 1. |

- **Result:** A number. The best success probability, a number from 0 to 1.

- **Errors:** `prior` is not finite or is outside 0 to 1; or `phases` has fewer than 1 or more than 16 numbers, or a number that is not finite; or `copies` is 0. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(unitary_discrimination_copies_from_phases);
my $phases = [0.0, 1.0];
my $value = unitary_discrimination_copies_from_phases(0.5, $phases, 2);
printf "%.6g\n", $value;
```

```text
0.920735
```

- **Method:** The Helstrom formula with the diamond distance of the two gates for that number of uses.

### `pauli_channel_discrimination`

- **In plain words:** Tells you the best chance to name the right Pauli channel when you hold one of two known ones. Use it with your first guess as the prior.

- **Call:** `pauli_channel_discrimination(prior, n, p, q)` from `Math::RiceMath::Diamond`. Single precision: `pauli_channel_discrimination_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prior` | number | none | the first guess for the first channel | A finite number from 0 to 1. |
| `n` | integer | count | the number of qubits | A count from 1 to 4. |
| `p` | array reference of numbers | none | the probabilities of the first channel | `4^n` numbers from 0 to 1. |
| `q` | array reference of numbers | none | the probabilities of the second channel | In the same form. |

- **Result:** A number. The best success probability, a number from 0 to 1.

- **Errors:** `prior` is not finite or is outside 0 to 1; or `n` is outside 1 to 4; or `p` or `q` has the wrong length or a number that is not finite or is outside 0 to 1. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(pauli_channel_discrimination);
my $p = [0.7, 0.1, 0.1, 0.1];
my $q = [0.25, 0.25, 0.25, 0.25];
my $value = pauli_channel_discrimination(0.5, 1, $p, $q);
printf "%.6g\n", $value;
```

```text
0.725
```

- **Method:** The Helstrom formula with the diamond distance of the two channels.

### `depolarizing_discrimination`

- **In plain words:** Tells you the best chance to name the right depolarizing channel when you hold one of two known ones. Use it with your first guess as the prior.

- **Call:** `depolarizing_discrimination(prior, d, p, q)` from `Math::RiceMath::Diamond`. Single precision: `depolarizing_discrimination_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prior` | number | none | the first guess for the first channel | A finite number from 0 to 1. |
| `d` | integer | count | the system size | A count from 1 to 16. |
| `p` | number | none | the weight of the first channel | A finite number with no unit. |
| `q` | number | none | the weight of the second channel | In the same form. |

- **Result:** A number. The best success probability, a number from 0 to 1.

- **Errors:** `prior` is not finite or is outside 0 to 1; or `d` is outside 1 to 16; or `p` or `q` is not finite. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(depolarizing_discrimination);
my $value = depolarizing_discrimination(0.5, 2, 0.1, 0.3);
printf "%.6g\n", $value;
```

```text
0.575
```

- **Method:** The Helstrom formula with the diamond distance of the two channels.

### `qubit_ptm_discrimination`

- **In plain words:** Tells you the best chance to name the right qubit channel when you hold one of two known ones. Each channel is given by three numbers. Use it with your first guess as the prior.

- **Call:** `qubit_ptm_discrimination(prior, a, b)` from `Math::RiceMath::Diamond`. Single precision: `qubit_ptm_discrimination_f32` takes the same arguments and rounds to `float32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prior` | number | none | the first guess for the first channel | A finite number from 0 to 1. |
| `a` | array reference of numbers | none | three finite numbers for the X | Y and Z entries of the first channel, with no unit. |
| `b` | array reference of numbers | none | three numbers for the second channel | In the same form. |

- **Result:** A number. The best success probability, a number from 0 to 1.

- **Errors:** `prior` is not finite or is outside 0 to 1; or `a` or `b` does not hold 3 finite numbers. Perl throws `Math::RiceMath::Diamond::Error::InvalidInput` for a bad argument. The method `field` names the argument to correct.

- **Example:**

```perl
use Math::RiceMath::Diamond qw(qubit_ptm_discrimination);
my $a = [0.9, 0.9, 0.8];
my $b = [1.0, 1.0, 1.0];
my $value = qubit_ptm_discrimination(0.5, $a, $b);
printf "%.6g\n", $value;
```

```text
0.55
```

- **Method:** The Helstrom formula with the diamond distance of the two channels.

## Errors

A bad call throws an object. Catch it with `eval`. Every object has the base class `Math::RiceMath::Diamond::Error`, and the text of the object is `<kind_name>: <field>: <reason>`.

- Classes: `Math::RiceMath::Diamond::Error::InvalidInput` (a bad argument), `NoValue` (a calculation with no value), `NullPointer`, `Panic`, `UnknownError` and `LibraryNotFound` (the C library file is missing; the message names `RICEMATH_DIAMOND_LIB` and the default path).
- Fields, read with a method of the same name: `status`, `kind`, `kind_name`, `field` (the argument), `reason`, and `position` (the place of the argument, or undef). The methods `expected`, `found`, `index`, `expected_value` and `found_value` give numbers when the library sets them, and undef when it does not.
- Test the kind with `$error->isa('Math::RiceMath::Diamond::Error::NoValue')`. Errors that Perl finds itself, such as a scalar where an array reference is needed, are plain strings from `croak`.

## Number types

- Perl numbers go to the C library as `double`. The `_f32` twins convert them to `float` and give the result back as a Perl number.
- A complex number is a pair `[re, im]`. A matrix is an array reference of pairs, row by row. A real list is an array reference of numbers.
- Counts (`d`, `n`, `copies`) are whole numbers. The largest matrix side is 16. For Choi matrices, `d_in * d_out` is at most 16.
- A bounds result is a hash reference with `lower` and `upper`.

## Accuracy

The Perl module calls the same C library as the other languages, which calls the Rust code. The Perl tests compare each result with the Rust result for the same inputs, in double and single precision. Each Rust result was compared with a reference value from 60-digit arithmetic. The largest error was on `diamond_bounds`: 9.549 times the rounding step of the type times the size of the result in double precision, and 7.634 in single precision.

## Release notes

- Unreleased: the Perl module in the `perl/` folder. It is in this repository and in no package registry. Build it from a checkout.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-diamond/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-diamond/issues).

## Technical notes

- The module file `perl/lib/Math/RiceMath/Diamond.pm` holds one table of 37 function names with their argument kinds. A loop makes each function and its `_f32` twin as a call to `FFI::Platypus`.
- The C library gives a status code and a detail record owned by the caller. The module turns a non-zero status into an error object.
- The tests in `perl/t/` replay results of the Rust code. The page examples are run by `perl/t/04-pages.t`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
