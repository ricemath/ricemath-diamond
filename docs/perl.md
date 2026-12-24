# Math::RiceMath::Diamond, for Perl

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-diamond/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-diamond/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)
>>>>>>> 737b90cabf639381d794df8c54bc399666b52b49

The module `Math::RiceMath::Diamond` calculates diamond-norm distances between quantum channels, and bounds on the diamond norm from a Choi matrix. It calls the C library of the `ricemath-diamond` project.

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily. A large number means that a test can tell them apart almost every time.

## Status

The module is not on CPAN. It is in this repository, in no package registry. The version is the version of the Rust crate.

## Why this route

The module calls the C library of this project (`docs/c-api.md`) through `FFI::Platypus`. It has no C or XS code of its own. So the Perl results have the same bits as the Rust results, and the module needs no compiler apart from the one that builds the C library.

## Install

Install the module with `cpanm`. It installs the C library through the runtime prerequisite `Alien::RiceMath`:

```sh
cpanm Math::RiceMath::Diamond
```

The loader selects the Diamond library from `Alien::RiceMath`. To use a library that you installed yourself, set `RICEMATH_DIAMOND_LIB` to its file path. This variable takes precedence over Alien discovery. You can also install a prebuilt C library from `https://github.com/ricemath/ricemath-diamond/releases` or use a system library.

The MetaCPAN page of the module is `https://metacpan.org/pod/Math::RiceMath::Diamond`.

To build the C library from source, see the next section.

## Setup

Use this section to build the C library and the module from a checkout of the repository.

The module is on CPAN. To use a copy from this repository, build it from a checkout. You need Perl 5.20 or later, a Rust toolchain, and the Perl module `FFI::Platypus` 2.00 or later.

```sh
git clone https://github.com/ricemath/ricemath-diamond
cd ricemath-diamond
cargo build --release -p ricemath-diamond-capi
cpanm FFI::Platypus
perl -I perl/lib my_script.pl
```

The build makes the C library `target/release/libricemath_diamond_capi.so`. On macOS the file ends in `.dylib`. The module finds this file by itself when you run it from the checkout. To use a library in another place, set the environment variable `RICEMATH_DIAMOND_LIB` to its path. Supported platforms are Linux and macOS.

The import line is `use Math::RiceMath::Diamond qw(trace_norm);`. Put the names of the functions that you need between the brackets.

## Quick start

This program finds the trace norm of a matrix. A complex number is a pair `[re, im]`. A matrix is a flat list of pairs, row by row.

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(trace_norm);

my $norm = trace_norm( 2, [ [ 1, 0 ], [ 0, 0 ], [ 0, 0 ], [ -1, 0 ] ] );
printf "%.6f\n", $norm;
```

```text
2.000000
```

This program gives an error. The matrix is not Hermitian, and the program catches the error with `eval`.

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(hermitian_eigenvalues);

my $values = eval { hermitian_eigenvalues( 2, [ [ 1, 0 ], [ 2, 0 ], [ 0, 0 ], [ 1, 0 ] ], [ 0, 0 ] ) };
if ( my $error = $@ ) {
    print ref $error, "\n";
    print $error->kind_name, ' ', $error->field, "\n";
    print $error->isa('Math::RiceMath::Diamond::Error') ? "yes\n" : "no\n";
}
```

```text
Math::RiceMath::Diamond::Error::InvalidInput
invalid_input a
yes
```

## Functions

The next table is the index. Each name links to its section. Each function has a twin with the end `_f32` that works in single precision. The names in the second table have no section yet; they work in the same way.

| Perl name | What it does |
|---|---|
| [`hermitian_eigenvalues`](#hermitian_eigenvalues) | Eigenvalues of a Hermitian matrix. |
| [`hermitian_eigen`](#hermitian_eigen) | Eigenvalues and directions of a Hermitian matrix. |
| [`psd_sqrt`](#psd_sqrt) | Square root of a matrix with no negative eigenvalue. |
| [`trace_norm`](#trace_norm) | Sum of the absolute eigenvalues. |
| [`operator_norm`](#operator_norm) | Largest absolute eigenvalue. |
| [`helstrom_success`](#helstrom_success) | Best chance to name one of two states. |
| [`choi_from_kraus`](#choi_from_kraus) | Choi matrix from Kraus operators. |
| [`choi_of_unitary`](#choi_of_unitary) | Choi matrix of one gate. |
| [`choi_output_trace`](#choi_output_trace) | Sum out the output part of a Choi matrix. |
| [`diamond_bounds`](#diamond_bounds) | Lower and upper limit of a diamond norm. |
| [`diamond_distance_bounds`](#diamond_distance_bounds) | Limits of the distance of two channels. |
| [`diamond_lower_at`](#diamond_lower_at) | Lower limit for one input state. |
| [`diamond_lower_product`](#diamond_lower_product) | Lower limit for one pure input state. |
| [`unitary_diamond_from_phases`](#unitary_diamond_from_phases) | Distance of two gates from phases. |
| [`unitary_diamond_qubit`](#unitary_diamond_qubit) | Distance of two one-qubit gates. |
| [`pauli_diagonal_diamond`](#pauli_diagonal_diamond) | Diamond norm of weighted Pauli operations. |
| [`pauli_channel_diamond`](#pauli_channel_diamond) | Distance of two Pauli channels. |
| [`qubit_ptm_diamond`](#qubit_ptm_diamond) | Distance of two one-qubit Pauli channels. |
| [`depolarizing_diamond`](#depolarizing_diamond) | Distance of two depolarizing channels. |
| [`unitary_discrimination_from_phases`](#unitary_discrimination_from_phases) | Best guess chance for two gates, from phases. |
| [`unitary_discrimination_qubit`](#unitary_discrimination_qubit) | Best guess chance for two one-qubit gates. |
| [`pauli_twirl`](#pauli_twirl) | Pauli channel with the same average error. |
| [`average_gate_fidelity`](#average_gate_fidelity) | How close a channel is to doing nothing. |

These functions are also in the module. They take the same kinds of inputs and give the same kinds of errors. The module help (`perldoc Math::RiceMath::Diamond`) lists their calls.

| Perl name | What it does |
|---|---|
| `schatten_norm`, `state_fidelity` | A norm of a matrix, and the fidelity of two states. |
| `weyl_channel_diamond`, `dephasing_diamond`, `weyl_channel_choi` | Weyl and dephasing channels. |
| `pauli_transfer_matrix`, `process_fidelity`, `unitarity` | Transfer matrix and fidelities. |
| `unitary_diamond_copies_from_phases`, `unitary_discrimination_copies_from_phases`, `copies_for_perfect_discrimination` | Gates used many times. |
| `pauli_channel_discrimination`, `depolarizing_discrimination`, `qubit_ptm_discrimination` | Best guess chance for two channels. |

A function that fills an output list takes a list that you made with the right size. It fills the list and gives it back. A function that finds a bound gives a hash reference with the keys `lower` and `upper`. Other functions give one number.

### `hermitian_eigenvalues`

- **In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"
- **Call:** `my $values = hermitian_eigenvalues($d, $a, $values);` from `Math::RiceMath::Diamond`. For single precision, call `hermitian_eigenvalues_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | count | matrix size | 1 to 16 |
| `$a` | array reference of `[re, im]` | your unit | the matrix, row by row | `d*d` pairs, finite, Hermitian |
| `$values` | array reference of numbers | unit of `$a` | room for the result | at least `d` numbers |

- **Result:** the eigenvalues in `$values`, in rising order, in the unit of `$a`. The function gives `$values` back.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$d` is outside 1 to 16, `$a` has the wrong length, has a number that is not finite or is not Hermitian, or `$values` is too short. Read `field` and `reason` and correct that input. `Math::RiceMath::Diamond::Error::NoValue` when the calculation does not finish.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(hermitian_eigenvalues);

my $a = [ [ 2, 0 ], [ 1, 0 ], [ 1, 0 ], [ 2, 0 ] ];
my $values = hermitian_eigenvalues( 2, $a, [ 0, 0 ] );
printf "%.6f %.6f\n", @{$values};
```

```text
1.000000 3.000000
```

- **Method:** Jacobi rotations on the lower triangle of the matrix.

### `hermitian_eigen`

- **In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.
- **Call:** `my ($values, $vectors) = @{ hermitian_eigen($d, $a, $values, $vectors) };` from `Math::RiceMath::Diamond`. It gives back one array reference that holds both lists. For single precision, call `hermitian_eigen_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | count | matrix size | 1 to 16 |
| `$a` | array reference of `[re, im]` | your unit | the matrix, row by row | `d*d` pairs, finite, Hermitian |
| `$values` | array reference of numbers | unit of `$a` | room for the eigenvalues | at least `d` numbers |
| `$vectors` | array reference of `[re, im]` | none | room for the directions | at least `d*d` pairs |

- **Result:** the eigenvalues in `$values`, in rising order. Column `k` of `$vectors` is the direction for `$values->[k]`. The directions have length 1 and are at right angles.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$d` is outside 1 to 16, `$a` has the wrong length, has a number that is not finite or is not Hermitian, or `$values` or `$vectors` is too short. Read `field` and `reason` and correct that input. `Math::RiceMath::Diamond::Error::NoValue` when the calculation does not finish.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(hermitian_eigen);

my $a = [ [ 2, 0 ], [ 1, 0 ], [ 1, 0 ], [ 2, 0 ] ];
my ( $values, $vectors ) = @{ hermitian_eigen( 2, $a, [ 0, 0 ], [ map { [ 0, 0 ] } 1 .. 4 ] ) };
printf "%.6f %.6f\n", @{$values};
printf "%.6f %.6f\n", @{$_} for @{$vectors};
```

```text
1.000000 3.000000
0.707107 0.000000
0.707107 0.000000
-0.707107 0.000000
0.707107 0.000000
```

- **Method:** Jacobi rotations on the lower triangle of the matrix, with the rotations collected for the vectors.

### `psd_sqrt`

- **In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.
- **Call:** `my $out = psd_sqrt($d, $a, $out);` from `Math::RiceMath::Diamond`. For single precision, call `psd_sqrt_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | count | matrix size | 1 to 16 |
| `$a` | array reference of `[re, im]` | your unit | the matrix, row by row | `d*d` pairs, finite, Hermitian, no eigenvalue below a small negative limit |
| `$out` | array reference of `[re, im]` | square root of the unit of `$a` | room for the result | at least `d*d` pairs |

- **Result:** the root matrix in `$out`. Its unit is the square root of the unit of `$a`. Very small eigenvalues count as zero.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$d` is outside 1 to 16, `$a` has the wrong length, has a number that is not finite or is not Hermitian, `$out` is too short, or an eigenvalue is clearly negative. Read `field` and `reason` and correct that input. `Math::RiceMath::Diamond::Error::NoValue` when the calculation does not finish.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(psd_sqrt);

my $a = [ [ 4, 0 ], [ 0, 0 ], [ 0, 0 ], [ 9, 0 ] ];
my $out = psd_sqrt( 2, $a, [ map { [ 0, 0 ] } 1 .. 4 ] );
printf "%.6f %.6f\n", @{$_} for @{$out};
```

```text
2.000000 0.000000
0.000000 0.000000
0.000000 0.000000
3.000000 0.000000
```

- **Method:** takes the eigenvalues and directions, then roots each eigenvalue and rebuilds the matrix.

### `trace_norm`

- **In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.
- **Call:** `my $norm = trace_norm($d, $a);` from `Math::RiceMath::Diamond`. For single precision, call `trace_norm_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | count | matrix size | 1 to 16 |
| `$a` | array reference of `[re, im]` | your unit | the matrix, row by row | `d*d` pairs, finite, Hermitian |

- **Result:** one number, 0 or more, in the unit of `$a`.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$d` is outside 1 to 16, or `$a` has the wrong length, has a number that is not finite or is not Hermitian. Read `field` and `reason` and correct that input. `Math::RiceMath::Diamond::Error::NoValue` when the calculation does not finish.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(trace_norm);

my $a = [ [ 1, 0 ], [ 0, 0 ], [ 0, 0 ], [ -1, 0 ] ];
printf "%.6f\n", trace_norm( 2, $a );
```

```text
2.000000
```

- **Method:** sums the absolute values of the eigenvalues.

### `operator_norm`

- **In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.
- **Call:** `my $norm = operator_norm($d, $a);` from `Math::RiceMath::Diamond`. For single precision, call `operator_norm_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | count | matrix size | 1 to 16 |
| `$a` | array reference of `[re, im]` | your unit | the matrix, row by row | `d*d` pairs, finite, Hermitian |

- **Result:** one number, 0 or more, in the unit of `$a`.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$d` is outside 1 to 16, or `$a` has the wrong length, has a number that is not finite or is not Hermitian. Read `field` and `reason` and correct that input. `Math::RiceMath::Diamond::Error::NoValue` when the calculation does not finish.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(operator_norm);

my $a = [ [ 1, 0 ], [ 0, 0 ], [ 0, 0 ], [ -3, 0 ] ];
printf "%.6f\n", operator_norm( 2, $a );
```

```text
3.000000
```

- **Method:** takes the largest absolute value of the eigenvalues.

### `helstrom_success`

- **In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.
- **Call:** `my $p = helstrom_success($d, $prior, $rho, $sigma);` from `Math::RiceMath::Diamond`. For single precision, call `helstrom_success_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | count | state size | 1 to 16 |
| `$prior` | number | none | first guess for the first state | 0 to 1, finite |
| `$rho` | array reference of `[re, im]` | none | the first state, row by row | `d*d` pairs, Hermitian |
| `$sigma` | array reference of `[re, im]` | none | the second state | same form as `$rho` |

- **Result:** the best success probability, a number from 0 to 1. Only the shape of the inputs is checked. You must give states with trace 1 and no negative eigenvalue.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$d` is outside 1 to 16, `$prior` is not finite or is outside 0 to 1, or `$rho` or `$sigma` has the wrong length, a number that is not finite or is not Hermitian. Read `field` and `reason` and correct that input. `Math::RiceMath::Diamond::Error::NoValue` when the calculation does not finish.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(helstrom_success);

my $rho   = [ [ 1, 0 ],   [ 0, 0 ], [ 0, 0 ], [ 0, 0 ] ];
my $sigma = [ [ 0.5, 0 ], [ 0, 0 ], [ 0, 0 ], [ 0.5, 0 ] ];
printf "%.6f\n", helstrom_success( 2, 0.5, $rho, $sigma );
```

```text
0.750000
```

- **Method:** the Helstrom formula, one half of 1 plus the trace norm of the weighted difference of the states, with a limit of 1.

### `choi_from_kraus`

- **In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.
- **Call:** `my $out = choi_from_kraus($d_in, $d_out, $kraus, $out);` from `Math::RiceMath::Diamond`. For single precision, call `choi_from_kraus_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d_in` | integer | count | input size | 1 to 16 |
| `$d_out` | integer | count | output size | 1 to 16; `d_in*d_out` at most 16 |
| `$kraus` | array reference of `[re, im]` | none | one or more blocks of `d_out` rows and `d_in` columns, row by row | not empty, whole blocks, finite |
| `$out` | array reference of `[re, im]` | none | room for the result | at least `(d_in*d_out)^2` pairs |

- **Result:** the Choi matrix in `$out`, with no scaling. The function does not check that the channel keeps the trace.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$d_in` or `$d_out` is out of range, the product is more than 16, `$kraus` is empty, has a length that is not a whole number of blocks or has a number that is not finite, or `$out` is too short. Read `field` and `reason` and correct that input.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(choi_from_kraus);

my $kraus = [ [ 0.6, 0 ], [ 0.8, 0 ] ];
my $out = choi_from_kraus( 1, 2, $kraus, [ map { [ 0, 0 ] } 1 .. 4 ] );
printf "%.6f %.6f\n", @{$_} for @{$out};
```

```text
0.360000 0.000000
0.480000 0.000000
0.480000 0.000000
0.640000 0.000000
```

- **Method:** adds, for each Kraus block, the product of the block entries with the conjugate entries.

### `choi_of_unitary`

- **In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.
- **Call:** `my $out = choi_of_unitary($d, $u, $out);` from `Math::RiceMath::Diamond`. For single precision, call `choi_of_unitary_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | count | gate size | 1 to 16; `d*d` at most 16 |
| `$u` | array reference of `[re, im]` | none | the unitary, row by row | `d*d` pairs, finite, unitary within 2^-12 (about 0.000244) per entry |
| `$out` | array reference of `[re, im]` | none | room for the result | at least `d^4` pairs |

- **Result:** the Choi matrix in `$out`, with no scaling. Its trace is `d`.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$d` is out of range or `d*d` is more than 16, `$u` has the wrong length, has a number that is not finite or is not unitary, or `$out` is too short. Read `field` and `reason` and correct that input.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(choi_of_unitary);

my $x = [ [ 0, 0 ], [ 1, 0 ], [ 1, 0 ], [ 0, 0 ] ];
my $j = choi_of_unitary( 2, $x, [ map { [ 0, 0 ] } 1 .. 16 ] );
printf "%.6f %.6f %.6f %.6f\n", map { $j->[$_][0] } 0, 5, 10, 15;
```

```text
0.000000 1.000000 1.000000 0.000000
```

- **Method:** the Kraus form with one block, `$u`.

### `choi_output_trace`

- **In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.
- **Call:** `my $out = choi_output_trace($d_in, $d_out, $j, $out);` from `Math::RiceMath::Diamond`. For single precision, call `choi_output_trace_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d_in` | integer | count | input size | 1 to 16 |
| `$d_out` | integer | count | output size | 1 to 16; `d_in*d_out` at most 16 |
| `$j` | array reference of `[re, im]` | none | the Choi matrix, row by row | `(d_in*d_out)^2` pairs, finite |
| `$out` | array reference of `[re, im]` | none | room for the result | at least `d_in*d_in` pairs |

- **Result:** a `d_in` by `d_in` matrix in `$out`. It is the identity for a Choi matrix with no scaling of a channel that keeps the trace.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$d_in` or `$d_out` is out of range, the product is more than 16, `$j` has the wrong length or a number that is not finite, or `$out` is too short. Read `field` and `reason` and correct that input.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(choi_of_unitary choi_output_trace);

my $x   = [ [ 0, 0 ], [ 1, 0 ], [ 1, 0 ], [ 0, 0 ] ];
my $j   = choi_of_unitary( 2, $x, [ map { [ 0, 0 ] } 1 .. 16 ] );
my $out = choi_output_trace( 2, 2, $j, [ map { [ 0, 0 ] } 1 .. 4 ] );
printf "%.6f %.6f\n", @{$_} for @{$out};
```

```text
1.000000 0.000000
0.000000 0.000000
0.000000 0.000000
1.000000 0.000000
```

- **Method:** adds the entries of `$j` that have the same output index.

### `diamond_bounds`

- **In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.
- **Call:** `my $b = diamond_bounds($d_in, $d_out, $j);` from `Math::RiceMath::Diamond`. For single precision, call `diamond_bounds_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d_in` | integer | count | input size | 1 to 16 |
| `$d_out` | integer | count | output size | 1 to 16; `d_in*d_out` at most 16 |
| `$j` | array reference of `[re, im]` | none | the Choi matrix with no scaling, row by row | `(d_in*d_out)^2` pairs, finite, Hermitian |

- **Result:** a hash reference with the keys `lower` and `upper`, with no unit. The two numbers can differ.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$d_in` or `$d_out` is out of range, the product is more than 16, or `$j` has the wrong length, a number that is not finite or is not Hermitian. Read `field` and `reason` and correct that input. `Math::RiceMath::Diamond::Error::NoValue` when the calculation does not finish.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(choi_of_unitary diamond_bounds);

my $x = [ [ 0, 0 ], [ 1, 0 ], [ 1, 0 ], [ 0, 0 ] ];
my $j = choi_of_unitary( 2, $x, [ map { [ 0, 0 ] } 1 .. 16 ] );
my $b = diamond_bounds( 2, 2, $j );
printf "%.6f %.6f\n", $b->{lower}, $b->{upper};
```

```text
1.000000 1.000000
```

- **Method:** the lower limit is the trace norm of `$j` over `d_in`; the upper limit is the largest eigenvalue of the output trace of the absolute value of `$j`, and never below the lower limit.

### `diamond_distance_bounds`

- **In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.
- **Call:** `my $b = diamond_distance_bounds($d_in, $d_out, $j1, $j2);` from `Math::RiceMath::Diamond`. For single precision, call `diamond_distance_bounds_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d_in` | integer | count | input size | 1 to 16 |
| `$d_out` | integer | count | output size | 1 to 16; `d_in*d_out` at most 16 |
| `$j1` | array reference of `[re, im]` | none | the first Choi matrix with no scaling | `(d_in*d_out)^2` pairs, Hermitian |
| `$j2` | array reference of `[re, im]` | none | the second Choi matrix | same form as `$j1` |

- **Result:** a hash reference with the keys `lower` and `upper`, with no unit. Equal inputs give 0 and 0.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$d_in` or `$d_out` is out of range, the product is more than 16, or `$j1` or `$j2` has the wrong length, a number that is not finite or is not Hermitian. Read `field` and `reason` and correct that input. `Math::RiceMath::Diamond::Error::NoValue` when the calculation does not finish.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(choi_of_unitary diamond_distance_bounds);

my $x  = [ [ 0, 0 ], [ 1, 0 ], [ 1, 0 ], [ 0, 0 ] ];
my $id = [ [ 1, 0 ], [ 0, 0 ], [ 0, 0 ], [ 1, 0 ] ];
my $jx = choi_of_unitary( 2, $x,  [ map { [ 0, 0 ] } 1 .. 16 ] );
my $ji = choi_of_unitary( 2, $id, [ map { [ 0, 0 ] } 1 .. 16 ] );
my $b  = diamond_distance_bounds( 2, 2, $jx, $ji );
printf "%.6f %.6f\n", $b->{lower}, $b->{upper};
```

```text
2.000000 2.000000
```

- **Method:** the bounds of `diamond_bounds` for the difference `$j1 - $j2`.

### `diamond_lower_at`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.
- **Call:** `my $low = diamond_lower_at($d_in, $d_out, $j, $sigma);` from `Math::RiceMath::Diamond`. For single precision, call `diamond_lower_at_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d_in` | integer | count | input size | 1 to 16 |
| `$d_out` | integer | count | output size | 1 to 16; `d_in*d_out` at most 16 |
| `$j` | array reference of `[re, im]` | none | the Choi matrix of the difference | `(d_in*d_out)^2` pairs, Hermitian |
| `$sigma` | array reference of `[re, im]` | none | the input state | `d_in*d_in` pairs, Hermitian, trace 1 within 2^-12, no negative eigenvalue |

- **Result:** one number with no unit. It is a lower limit; it can be below the true value.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when a size is out of range, `$j` or `$sigma` has the wrong length, a number that is not finite or is not Hermitian, or the trace of `$sigma` is not 1 within 2^-12. Read `field` and `reason` and correct that input. `Math::RiceMath::Diamond::Error::NoValue` when `$sigma` has a clearly negative eigenvalue or the calculation does not finish.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(choi_of_unitary diamond_lower_at);

my $x  = [ [ 0, 0 ], [ 1, 0 ], [ 1, 0 ], [ 0, 0 ] ];
my $id = [ [ 1, 0 ], [ 0, 0 ], [ 0, 0 ], [ 1, 0 ] ];
my $jx = choi_of_unitary( 2, $x,  [ map { [ 0, 0 ] } 1 .. 16 ] );
my $ji = choi_of_unitary( 2, $id, [ map { [ 0, 0 ] } 1 .. 16 ] );
my $diff = [ map { [ $jx->[$_][0] - $ji->[$_][0], $jx->[$_][1] - $ji->[$_][1] ] } 0 .. 15 ];
my $sigma = [ [ 0.5, 0 ], [ 0, 0 ], [ 0, 0 ], [ 0.5, 0 ] ];
printf "%.6f\n", diamond_lower_at( 2, 2, $diff, $sigma );
```

```text
2.000000
```

- **Method:** takes the trace norm of the output of `$j` with the square root of `$sigma` on both sides of the input part.

### `diamond_lower_product`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.
- **Call:** `my $low = diamond_lower_product($d_in, $d_out, $j, $ket);` from `Math::RiceMath::Diamond`. For single precision, call `diamond_lower_product_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d_in` | integer | count | input size | 1 to 16 |
| `$d_out` | integer | count | output size | 1 to 16; `d_in*d_out` at most 16 |
| `$j` | array reference of `[re, im]` | none | the Choi matrix of the difference | `(d_in*d_out)^2` pairs, Hermitian |
| `$ket` | array reference of `[re, im]` | none | the amplitudes of the input | `d_in` pairs, finite, squared length 1 within 2^-12 |

- **Result:** one number with no unit. It is a lower limit; it can be below the true value.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when a size is out of range, `$j` has the wrong length, a number that is not finite or is not Hermitian, or `$ket` has the wrong length, a number that is not finite or a squared length that is not 1 within 2^-12. Read `field` and `reason` and correct that input. `Math::RiceMath::Diamond::Error::NoValue` when the calculation does not finish.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(choi_of_unitary diamond_lower_product);

my $x  = [ [ 0, 0 ], [ 1, 0 ], [ 1, 0 ], [ 0, 0 ] ];
my $id = [ [ 1, 0 ], [ 0, 0 ], [ 0, 0 ], [ 1, 0 ] ];
my $jx = choi_of_unitary( 2, $x,  [ map { [ 0, 0 ] } 1 .. 16 ] );
my $ji = choi_of_unitary( 2, $id, [ map { [ 0, 0 ] } 1 .. 16 ] );
my $diff = [ map { [ $jx->[$_][0] - $ji->[$_][0], $jx->[$_][1] - $ji->[$_][1] ] } 0 .. 15 ];
printf "%.6f\n", diamond_lower_product( 2, 2, $diff, [ [ 1, 0 ], [ 0, 0 ] ] );
```

```text
2.000000
```

- **Method:** forms the output matrix for the input `$ket` and takes its trace norm.

### `unitary_diamond_from_phases`

- **In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.
- **Call:** `my $d = unitary_diamond_from_phases($phases);` from `Math::RiceMath::Diamond`. For single precision, call `unitary_diamond_from_phases_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$phases` | array reference of numbers | radians | the eigenphases of the first gate's conjugate times the second gate | 1 to 16 values, finite; order and a common shift do not matter |

- **Result:** the diamond distance, a number from 0 to 2, with no unit.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$phases` is empty, has more than 16 values, or has a value that is not finite. Correct `$phases`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(unitary_diamond_from_phases);

my $pi = 4 * atan2 1, 1;
printf "%.6f\n", unitary_diamond_from_phases( [ 0, $pi / 2 ] );
```

```text
1.414214
```

- **Method:** finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

### `unitary_diamond_qubit`

- **In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.
- **Call:** `my $d = unitary_diamond_qubit($u, $v);` from `Math::RiceMath::Diamond`. For single precision, call `unitary_diamond_qubit_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$u` | array reference of `[re, im]` | none | the first gate, a 2 by 2 matrix, row by row | 4 pairs, finite, unitary within 2^-12 per entry |
| `$v` | array reference of `[re, im]` | none | the second gate | same form as `$u` |

- **Result:** the diamond distance, a number from 0 to 2, with no unit. A global phase does not change it.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$u` or `$v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. The function checks `$u` first. Read `field` and `reason` and correct that input.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(unitary_diamond_qubit);

my $id = [ [ 1, 0 ], [ 0, 0 ], [ 0, 0 ], [ 1, 0 ] ];
my $x  = [ [ 0, 0 ], [ 1, 0 ], [ 1, 0 ], [ 0, 0 ] ];
printf "%.6f\n", unitary_diamond_qubit( $id, $x );
```

```text
2.000000
```

- **Method:** forms `W`, the conjugate transpose of `u` times `v`, and uses the gap of its two eigenvalues, with a stable formula.

### `pauli_diagonal_diamond`

- **In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.
- **Call:** `my $d = pauli_diagonal_diamond($n, $c);` from `Math::RiceMath::Diamond`. For single precision, call `pauli_diagonal_diamond_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | integer | qubits | number of qubits | 1 to 4 |
| `$c` | array reference of numbers | none | the weights, in the order I, X, Y, Z for each qubit (the first qubit is the most significant) | `4^n` values, finite; can be negative |

- **Result:** the sum of the absolute values of the weights, with no unit.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$n` is outside 1 to 4, or `$c` has a length other than `4^n` or a number that is not finite. Read `field` and `reason` and correct that input.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(pauli_diagonal_diamond);

printf "%.6f\n", pauli_diagonal_diamond( 1, [ 0.5, -0.25, 0.25, 0.5 ] );
```

```text
1.500000
```

- **Method:** sums the absolute values of the weights.

### `pauli_channel_diamond`

- **In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.
- **Call:** `my $d = pauli_channel_diamond($n, $p, $q);` from `Math::RiceMath::Diamond`. For single precision, call `pauli_channel_diamond_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | integer | qubits | number of qubits | 1 to 4 |
| `$p` | array reference of numbers | probability | the first channel, in the order I, X, Y, Z for each qubit | `4^n` values, each 0 to 1 |
| `$q` | array reference of numbers | probability | the second channel | same form as `$p` |

- **Result:** the diamond distance, with no unit. It is the sum of `|p - q|` over all entries. The sums of `$p` and `$q` are not checked.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$n` is outside 1 to 4, or `$p` or `$q` has a length other than `4^n`, a number that is not finite, or a number outside 0 to 1. Read `field` and `reason` and correct that input.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(pauli_channel_diamond);

my $p = [ 1,   0,    0,     0 ];
my $q = [ 0.9, 0.05, 0.025, 0.025 ];
printf "%.6f\n", pauli_channel_diamond( 1, $p, $q );
```

```text
0.200000
```

- **Method:** sums the absolute differences of the probabilities.

### `qubit_ptm_diamond`

- **In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.
- **Call:** `my $d = qubit_ptm_diamond($a, $b);` from `Math::RiceMath::Diamond`. For single precision, call `qubit_ptm_diamond_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$a` | array reference of numbers | none | the X, Y and Z entries of the first channel; the identity entry is always 1 | 3 values, finite |
| `$b` | array reference of numbers | none | the second channel | same form as `$a` |

- **Result:** the diamond distance, with no unit. The function does not check that the channels are physical.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$a` or `$b` has a length other than 3 or a number that is not finite. The function checks `$a` first. Read `field` and `reason` and correct that input.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(qubit_ptm_diamond);

printf "%.6f\n", qubit_ptm_diamond( [ 1, 1, 1 ], [ 0.9, 0.9, 0.9 ] );
```

```text
0.150000
```

- **Method:** turns each channel into four Pauli probabilities and sums their absolute differences.

### `depolarizing_diamond`

- **In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.
- **Call:** `my $dist = depolarizing_diamond($d, $p, $q);` from `Math::RiceMath::Diamond`. For single precision, call `depolarizing_diamond_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | levels | the system size; it is the dimension, and not the number of qubits | 1 to 16 |
| `$p` | number | none | the weight of the first channel | finite |
| `$q` | number | none | the weight of the second channel | finite |

- **Result:** the diamond distance, with no unit. It is 0 when `$d` is 1.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$d` is outside 1 to 16, or `$p` or `$q` is not finite. Read `field` and `reason` and correct that input.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(depolarizing_diamond);

printf "%.6f\n", depolarizing_diamond( 2, 0.1, 0.3 );
```

```text
0.300000
```

- **Method:** the formula 2 times `|p - q|` times `(d^2 - 1)` over `d^2`.

### `unitary_discrimination_from_phases`

- **In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.
- **Call:** `my $p = unitary_discrimination_from_phases($prior, $phases);` from `Math::RiceMath::Diamond`. For single precision, call `unitary_discrimination_from_phases_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$prior` | number | none | first guess for the first gate | 0 to 1, finite |
| `$phases` | array reference of numbers | radians | the eigenphases of the first gate's conjugate times the second gate | 1 to 16 values, finite |

- **Result:** the best success probability, from 0 to 1. For equal gates, it is the larger of the prior and 1 minus the prior.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$prior` is not finite or is outside 0 to 1, or `$phases` is empty, has more than 16 values, or has a value that is not finite. Read `field` and `reason` and correct that input.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(unitary_discrimination_from_phases);

my $pi = 4 * atan2 1, 1;
printf "%.6f\n", unitary_discrimination_from_phases( 0.5, [ 0, $pi ] );
```

```text
1.000000
```

- **Method:** a formula from the prior and the sine of half of the shortest arc that holds the phases.

### `unitary_discrimination_qubit`

- **In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.
- **Call:** `my $p = unitary_discrimination_qubit($prior, $u, $v);` from `Math::RiceMath::Diamond`. For single precision, call `unitary_discrimination_qubit_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$prior` | number | none | first guess for the first gate | 0 to 1, finite |
| `$u` | array reference of `[re, im]` | none | the first gate, a 2 by 2 matrix, row by row | 4 pairs, finite, unitary within 2^-12 per entry |
| `$v` | array reference of `[re, im]` | none | the second gate | same form as `$u` |

- **Result:** the best success probability, from 0 to 1.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$prior` is not finite or is outside 0 to 1, or `$u` or `$v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. Read `field` and `reason` and correct that input.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(unitary_discrimination_qubit);

my $id = [ [ 1, 0 ], [ 0, 0 ], [ 0, 0 ], [ 1, 0 ] ];
my $x  = [ [ 0, 0 ], [ 1, 0 ], [ 1, 0 ], [ 0, 0 ] ];
printf "%.6f\n", unitary_discrimination_qubit( 0.5, $id, $x );
```

```text
1.000000
```

- **Method:** the same formula as for phases, with the half gap of the two eigenvalues of the conjugate of `u` times `v`.

### `pauli_twirl`

- **In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.
- **Call:** `my $out = pauli_twirl($n, $j, $out);` from `Math::RiceMath::Diamond`. For single precision, call `pauli_twirl_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | integer | qubits | number of qubits | 1 or 2 |
| `$j` | array reference of `[re, im]` | none | the Choi matrix with no scaling | `d^4` pairs with `d = 2^n`, finite, Hermitian |
| `$out` | array reference of numbers | probability | room for the result | at least `4^n` numbers |

- **Result:** the probabilities in `$out`, in the order I, X, Y, Z for each qubit. They have no unit. The function does not check that the channel is valid.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$n` is not 1 or 2, `$j` has the wrong length, a number that is not finite or is not Hermitian, or `$out` is too short. Read `field` and `reason` and correct that input.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(choi_of_unitary pauli_twirl);

my $x   = [ [ 0, 0 ], [ 1, 0 ], [ 1, 0 ], [ 0, 0 ] ];
my $j   = choi_of_unitary( 2, $x, [ map { [ 0, 0 ] } 1 .. 16 ] );
my $out = pauli_twirl( 1, $j, [ 0, 0, 0, 0 ] );
printf "%.6f %.6f %.6f %.6f\n", @{$out};
```

```text
0.000000 1.000000 0.000000 0.000000
```

- **Method:** projects the Choi matrix on each Pauli operation.

### `average_gate_fidelity`

- **In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.
- **Call:** `my $f = average_gate_fidelity($d, $j);` from `Math::RiceMath::Diamond`. For single precision, call `average_gate_fidelity_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | levels | the system size; it is the dimension, and not the number of qubits | 1 to 4 |
| `$j` | array reference of `[re, im]` | none | the Choi matrix with no scaling | `d^4` pairs, finite, Hermitian |

- **Result:** a number with no unit, up to 1. The function does not check that the channel is valid.
- **Errors:** `Math::RiceMath::Diamond::Error::InvalidInput` when `$d` is outside 1 to 4, or `$j` has the wrong length, a number that is not finite or is not Hermitian. Read `field` and `reason` and correct that input.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Diamond qw(choi_of_unitary average_gate_fidelity);

my $id = [ [ 1, 0 ], [ 0, 0 ], [ 0, 0 ], [ 1, 0 ] ];
my $j  = choi_of_unitary( 2, $id, [ map { [ 0, 0 ] } 1 .. 16 ] );
printf "%.6f\n", average_gate_fidelity( 2, $j );
```

```text
1.000000
```

- **Method:** finds the process fidelity from the diagonal terms of `$j`, then uses `(d * F + 1) / (d + 1)`.

## API

Every function has a twin with the end `_f32` for single precision. A list that is named as filled is a list that you made with the right size. Each function section above has the units and the limits.

| Function | Arguments | Result |
|---|---|---|
| `choi_from_kraus` | `$d_in`, `$d_out`, `$kraus`, `$out` | `$out` filled and returned |
| `choi_of_unitary` | `$d`, `$u`, `$out` | `$out` filled and returned |
| `choi_output_trace` | `$d_in`, `$d_out`, `$j`, `$out` | `$out` filled and returned |
| `hermitian_eigenvalues` | `$d`, `$a`, `$values` | `$values` filled and returned |
| `hermitian_eigen` | `$d`, `$a`, `$values`, `$vectors` | `$values` filled and returned and `$vectors` filled and returned |
| `psd_sqrt` | `$d`, `$a`, `$out` | `$out` filled and returned |
| `diamond_bounds` | `$d_in`, `$d_out`, `$j` | hash with `lower` and `upper` |
| `diamond_distance_bounds` | `$d_in`, `$d_out`, `$j1`, `$j2` | hash with `lower` and `upper` |
| `trace_norm` | `$d`, `$a` | number |
| `operator_norm` | `$d`, `$a` | number |
| `helstrom_success` | `$d`, `$prior`, `$rho`, `$sigma` | number |
| `schatten_norm` | `$d`, `$a`, `$p` | number |
| `state_fidelity` | `$d`, `$rho`, `$sigma` | number |
| `pauli_diagonal_diamond` | `$n`, `$c` | number |
| `pauli_channel_diamond` | `$n`, `$p`, `$q` | number |
| `qubit_ptm_diamond` | `$a`, `$b` | number |
| `depolarizing_diamond` | `$d`, `$p`, `$q` | number |
| `weyl_channel_diamond` | `$d`, `$p`, `$q` | number |
| `dephasing_diamond` | `$d`, `$p`, `$q` | number |
| `weyl_channel_choi` | `$d`, `$p`, `$out` | `$out` filled and returned |
| `pauli_twirl` | `$n`, `$j`, `$out` | `$out` filled and returned |
| `average_gate_fidelity` | `$d`, `$j` | number |
| `pauli_transfer_matrix` | `$n`, `$j`, `$out` | `$out` filled and returned |
| `process_fidelity` | `$d`, `$j` | number |
| `unitarity` | `$n`, `$j` | number |
| `unitary_diamond_from_phases` | `$phases` | number |
| `unitary_diamond_qubit` | `$u`, `$v` | number |
| `unitary_discrimination_from_phases` | `$prior`, `$phases` | number |
| `unitary_discrimination_qubit` | `$prior`, `$u`, `$v` | number |
| `unitary_diamond_copies_from_phases` | `$phases`, `$copies` | number |
| `unitary_discrimination_copies_from_phases` | `$prior`, `$phases`, `$copies` | number |
| `copies_for_perfect_discrimination` | `$phases` | integer |
| `pauli_channel_discrimination` | `$prior`, `$n`, `$p`, `$q` | number |
| `depolarizing_discrimination` | `$prior`, `$d`, `$p`, `$q` | number |
| `qubit_ptm_discrimination` | `$prior`, `$a`, `$b` | number |
| `diamond_lower_at` | `$d_in`, `$d_out`, `$j`, `$sigma` | number |
| `diamond_lower_product` | `$d_in`, `$d_out`, `$j`, `$ket` | number |

## Errors

A function that fails throws an object. Catch it with `eval`:

```perl
my $result = eval { trace_norm( $d, $a ) };
if ( my $error = $@ ) {
    die $error if !ref $error;
    warn "$error";
}
```

The object belongs to a class under `Math::RiceMath::Diamond::Error`. Test the class with `isa`:

- `Math::RiceMath::Diamond::Error::InvalidInput` reports a bad argument.
- `Math::RiceMath::Diamond::Error::NoValue` reports a calculation with no value.
- `Math::RiceMath::Diamond::Error::NullPointer`, `Panic` and `UnknownError` report faults of the C library. They do not come from a normal bad input.
- `Math::RiceMath::Diamond::Error::LibraryNotFound` reports that the C library file is missing. Build it, or set `RICEMATH_DIAMOND_LIB`.

Each object has these methods. When you print the object, you get a message with the kind, the field and the reason.

| Method | Meaning |
|---|---|
| `status` | the status number of the C library |
| `kind`, `kind_name` | the kind as a number and as a name |
| `field` | the name of the argument that is wrong |
| `reason` | what is wrong |
| `position` | the place of the argument in the call, or `undef` |
| `expected`, `found`, `index`, `expected_value`, `found_value` | numbers about a length or a value; they are `undef` when the library gives none |

## Number types

A number is a Perl number. A complex number is an array reference `[re, im]`. A matrix is an array reference of these pairs, row by row. The functions with the end `_f32` calculate in single precision. The other functions calculate in double precision. The largest matrix side is 16. For a Choi matrix, `d_in * d_out` is at most 16. A function that gives a bound gives a hash reference with `lower` and `upper`.

## Accuracy

The Perl module calls the same C library as the other bindings. The library uses the Rust code. Each Perl result was compared with the result of the Rust code for the same inputs, in single and in double precision. The tests accept a result that is inside the tolerance of its row, the same tolerance as in the Rust tests.

## Lint and tests

The gate (`tools/gate.sh`) checks the Perl part in these steps: `perl -c` and `podchecker` on each file, `perlcritic` at severity 3 with `perl/.perlcriticrc`, `perltidy` with no change, and `prove -I perl/lib -r perl/t` with the C library built. The tests include the replay of every reference row, the examples of this page, and a check that the distribution builds.

A rule may be switched off for one line only, with this syntax and a reason:

```text
## no critic (Policy::Name) -- reason
```

## Example

The script `perl/examples/example.pl` calls five functions and catches one error. The test `perl/t/20-docs.t` runs it and compares its output with the block after the marker.

```perl
package main;
use strict;
use warnings;
use Math::RiceMath::Diamond
    qw(trace_norm hermitian_eigenvalues depolarizing_diamond unitary_diamond_from_phases qubit_ptm_diamond);

my $norm = trace_norm( 2, [ [ 1, 0 ], [ 0, 0 ], [ 0, 0 ], [ -1, 0 ] ] );
printf "trace_norm %.6f\n", $norm;

my $values = hermitian_eigenvalues( 2, [ [ 2, 0 ], [ 1, 0 ], [ 1, 0 ], [ 2, 0 ] ], [ 0, 0 ] );
printf "eigenvalues %.6f %.6f\n", @{$values};

printf "depolarizing %.6f\n", depolarizing_diamond( 2, 0.1, 0.2 );
printf "phases %.6f\n",       unitary_diamond_from_phases( [ 0, 1.0 ] );
printf "ptm %.6f\n",          qubit_ptm_diamond( [ 1, 1, 1 ], [ 1, 0.9, 0.9 ] );

my $bad = eval { hermitian_eigenvalues( 2, [ [ 1, 0 ], [ 2, 0 ], [ 0, 0 ], [ 1, 0 ] ], [ 0, 0 ] ) };
if ( my $error = $@ ) {
    printf "error %s %s\n", $error->kind_name, $error->field;
    print $error->isa('Math::RiceMath::Diamond::Error') ? "isa yes\n" : "isa no\n";
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
trace_norm 2.000000
eigenvalues 1.000000 3.000000
depolarizing 0.150000
phases 0.958851
ptm 0.100000
error invalid_input a
isa yes
```

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-diamond/blob/main/CHANGELOG.md).

- Unreleased: the Perl module `Math::RiceMath::Diamond` is in the repository, in no package registry. Build it from a checkout.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-diamond/issues).

## Technical notes

The module has three files in `perl/lib/Math/RiceMath/Diamond/`. `Diamond.pm` holds a table of the 37 functions with their argument forms and makes each public function and its `_f32` twin. `FFI.pm` loads the C library with `FFI::Platypus`, packs the arguments and reads the results. `Error.pm` turns a status of the C library into an error object. The tests are in `perl/t/`. They run with `prove -I perl/lib -r perl/t` from the root of the checkout, after the C library is built. The page test `perl/t/04-pages.t` runs each example of this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
