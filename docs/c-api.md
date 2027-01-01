# ricemath-diamond, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-diamond/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-diamond/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-diamond/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-diamond/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-diamond/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-diamond/blob/main/vb/README.md)

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily. A large number means that a test can tell them apart almost every time. A quantum computer maker uses it to ask: "How far is my real gate from the perfect gate?" The library also tells you the best chance to guess which of two machines you hold. For example, a perfect "do nothing" gate and a gate that flips the system are far apart: the library gives the largest distance, 2. You can use the library from several languages. It needs no other library and no memory allocation.

The C library is a thin C layer over the Rust crate. It has no formula of its own. Each result is the Rust result, with the same bits for each float.
It uses stack arrays, no allocation and no state. The header `capi/include/ricemath_diamond.h` also works in C++ (it is checked as C++11).

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout. You need a Rust toolchain and a C compiler.

Build the static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-diamond-capi
```

`tools/gen_capi.py` generates [ricemath_diamond.h](../capi/include/ricemath_diamond.h).
Include that header; do not reproduce its declarations. On Linux, link a program
with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_diamond_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its runtime search path:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_diamond_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library has the name `libricemath_diamond_capi.so` (Linux) or `@rpath/libricemath_diamond_capi.dylib` (macOS), not the folder of the build machine. A program finds it in a standard system folder, through `LD_LIBRARY_PATH` (`DYLD_LIBRARY_PATH` on macOS), or through a runtime path (rpath) set when the program is linked.


- Version: 0.2.0 of the crate. Platform: Linux is tested. The header needs a C99 compiler.
- Include line: `#include "ricemath_diamond.h"`.

## Prebuilt archives

Download archives from [GitHub Releases](https://github.com/ricemath/ricemath-diamond/releases). Each archive contains a C99 header in `include/` and libraries in `lib/`. It also contains `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.

The archive name is `ricemath-diamond-capi-<version>-<target>.tar.gz`. Windows uses `ricemath-diamond-capi-<version>-<target>.zip`. These targets are supported:

| Target | Shared library | Static library |
|---|---|---|
| `x86_64-unknown-linux-gnu` | `.so` | `.a` |
| `aarch64-unknown-linux-gnu` | `.so` | `.a` |
| `x86_64-apple-darwin` | `.dylib` | `.a` |
| `aarch64-apple-darwin` | `.dylib` | `.a` |
| `x86_64-pc-windows-msvc` | `.dll` with `.dll.lib` import library | `.lib`, when produced |

The archives for a fixed processor level add `-<level>` to the name, for example `ricemath-diamond-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3.tar.gz`. Use the normal archive (baseline) unless you know that all your processors have the level. It runs on every processor of its target. The archives are:

| Archive | Level | Use |
|---|---|---|
| `<target>` for each target in the table above, and `aarch64-pc-windows-msvc` (Windows on ARM64, `.zip`) | baseline | Normal, recommended |
| `x86_64-unknown-linux-gnu-x86-64-v3`, `x86_64-pc-windows-msvc-x86-64-v3` | x86-64-v3 | Processors with AVX2 and BMI2 |
| `x86_64-unknown-linux-gnu-x86-64-v4`, `x86_64-pc-windows-msvc-x86-64-v4` | x86-64-v4 | Processors with AVX-512 |

The level builds do not use fused multiply-add, so the results have the same bits as the baseline build. To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help` and read the lines that end with `(supported, searched)`. A program stops on a processor below the level of its archive. The release text lists a level archive that was built and not run, because its build machine had no such processor.

Download `SHA256SUMS.txt` from the same release. Put all ten archives and `SHA256SUMS.txt` in one directory. Run this command in that directory:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK` before use. If you download only one archive, check its line in `SHA256SUMS.txt`. Use `shasum -a 256` on macOS or `Get-FileHash -Algorithm SHA256` in PowerShell. Compare the result with that line.

Extract the archive for your target. Use its `include/` and `lib/` paths in your compiler command. Linux archives use glibc from Ubuntu 24.04. macOS archives require macOS 11.0 or later. Windows archives use the MSVC ABI.

Tag pushes for `v<version>` or `c-v<version>` build release assets. The tag version must match both Cargo package versions. A manual workflow run builds artifacts for inspection. It does not attach files to a release.

## Quick start

A program that gets a result:

```c
#include <stdio.h>
#include "ricemath_diamond.h"

int main(void) {
  double out;
  int32_t rc = rm_diamond_depolarizing_diamond(2, 0.1, 0.2, &out, NULL);
  if (rc != 0) return 1;
  printf("depolarizing: %.15g\n", out);
  return 0;
}
```

```text
depolarizing: 0.15
```

A program that shows an error:

```c
#include <stdio.h>
#include "ricemath_diamond.h"

int main(void) {
  double out;
  rm_diamond_error_detail detail;
  int32_t rc = rm_diamond_depolarizing_diamond(17, 0.1, 0.2, &out, &detail);
  if (rc != 0) {
    printf("error %d kind=%s position=%d field=%s\n", (int)rc, rm_diamond_error_kind_name(rc), rc / 256 - 1, detail.field);
  }
  return 0;
}
```

```text
error 257 kind=invalid_input position=0 field=d
```

A longer program is [capi/examples/example.c](https://github.com/ricemath/ricemath-diamond/blob/main/capi/examples/example.c). It is compiled with both libraries, and each output is compared with this block:

<!-- expected output of capi/examples/example.c -->
```text
phases: 0.76536686473018
qubit: 0.765366864730179
bounds: 0.765366864730179 0.765366864730179
depolarizing: 0.3
eigenvalues: 1 3
f32 phases: 0.765367
error: 257 kind=1 invalid_input position=0 field=d
```

## Functions

`rm_diamond_<function>` uses `double` (f64); append `_f32` for `float` (f32).
A Rust slice becomes a pointer followed by its `size_t` length, counted in entries, not bytes.
Every function returns `int32_t` and ends with the optional `detail` pointer.
Scalar and bounds results use an output pointer; slice outputs also take a length.

| Function | Use |
| --- | --- |
| [`rm_diamond_pauli_diagonal_diamond`](#paulidiagonaldiamond) | Gives the exact diamond norm of a channel built from Pauli operations with weights. |
| [`rm_diamond_pauli_channel_diamond`](#paulichanneldiamond) | Tells you how far apart two Pauli channels are. |
| [`rm_diamond_qubit_ptm_diamond`](#qubitptmdiamond) | Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. |
| [`rm_diamond_depolarizing_diamond`](#depolarizingdiamond) | Tells you how far apart two depolarizing channels are. |
| [`rm_diamond_unitary_diamond_from_phases`](#unitarydiamondfromphases) | Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". |
| [`rm_diamond_unitary_diamond_qubit`](#unitarydiamondqubit) | Tells you how far apart two one-qubit gates are, from their matrices. |
| [`rm_diamond_unitary_discrimination_from_phases`](#unitarydiscriminationfromphases) | Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". |
| [`rm_diamond_unitary_discrimination_qubit`](#unitarydiscriminationqubit) | Tells you the best chance to guess which of two one-qubit gates you hold. |
| [`rm_diamond_hermitian_eigenvalues`](#hermitianeigenvalues) | Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. |
| [`rm_diamond_hermitian_eigen`](#hermitianeigen) | Finds the eigenvalues of a matrix and also the direction that goes with each one. |
| [`rm_diamond_psd_sqrt`](#psdsqrt) | Finds the square root of a matrix that has no negative eigenvalue. |
| [`rm_diamond_trace_norm`](#tracenorm) | Gives the total size of a matrix: it adds the absolute values of all eigenvalues. |
| [`rm_diamond_operator_norm`](#operatornorm) | Gives the largest size that a matrix can stretch anything by. |
| [`rm_diamond_helstrom_success`](#helstromsuccess) | Tells you the best chance to name the right state when you hold one of two known states. |
| [`rm_diamond_choi_from_kraus`](#choifromkraus) | Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. |
| [`rm_diamond_choi_of_unitary`](#choiofunitary) | Gives the Choi matrix of one perfect gate. |
| [`rm_diamond_choi_output_trace`](#choioutputtrace) | Sums out the output part of a Choi matrix. |
| [`rm_diamond_diamond_bounds`](#diamondbounds) | Gives a lower and an upper limit for the diamond norm of one map. |
| [`rm_diamond_diamond_distance_bounds`](#diamonddistancebounds) | Gives a lower and an upper limit for how far apart two channels are. |
| [`rm_diamond_diamond_lower_at`](#diamondlowerat) | Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. |
| [`rm_diamond_diamond_lower_product`](#diamondlowerproduct) | Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. |
| [`rm_diamond_pauli_twirl`](#paulitwirl) | Turns a channel into the Pauli channel that has the same average error. |
| [`rm_diamond_average_gate_fidelity`](#averagegatefidelity) | Tells you how close a channel is to doing nothing, on average over all input states. |
| [`rm_diamond_schatten_norm`](#schattennorm) | Finds the Schatten p-norm of a Hermitian matrix. |
| [`rm_diamond_state_fidelity`](#statefidelity) | Tells how close two quantum states are. |
| [`rm_diamond_weyl_channel_diamond`](#weylchanneldiamond) | Finds the diamond distance between two Weyl channels of size `d`. |
| [`rm_diamond_dephasing_diamond`](#dephasingdiamond) | Finds the diamond distance between two dephasing channels of size `d`. |
| [`rm_diamond_weyl_channel_choi`](#weylchannelchoi) | Builds the Choi matrix of a Weyl channel of size `d`, from its `d * d` probabilities. |
| [`rm_diamond_pauli_transfer_matrix`](#paulitransfermatrix) | Builds the Pauli transfer matrix of a channel from its Choi matrix. |
| [`rm_diamond_process_fidelity`](#processfidelity) | Tells how close a channel is to the perfect "do nothing" channel. |
| [`rm_diamond_unitarity`](#unitarity) | Tells how much of the purity of a state a channel keeps. |
| [`rm_diamond_unitary_diamond_copies_from_phases`](#unitarydiamondcopiesfromphases) | Finds the diamond distance between two gates when you use `copies` copies of each gate side by side. |
| [`rm_diamond_unitary_discrimination_copies_from_phases`](#unitarydiscriminationcopiesfromphases) | Finds the best chance to name the right gate when you can use `copies` copies of it. |
| [`rm_diamond_copies_for_perfect_discrimination`](#copiesforperfectdiscrimination) | Counts the copies of a gate that you need to name the right gate with certainty. |
| [`rm_diamond_pauli_channel_discrimination`](#paulichanneldiscrimination) | Finds the best chance to name the right one of two Pauli channels, with a first guess `prior`. |
| [`rm_diamond_depolarizing_discrimination`](#depolarizingdiscrimination) | Finds the best chance to name the right one of two depolarizing channels of size `d`, with a first guess `prior`. |
| [`rm_diamond_qubit_ptm_discrimination`](#qubitptmdiscrimination) | Finds the best chance to name the right one of two one-qubit channels given as Pauli transfer matrix entries, with a first guess `prior`. |

### Shared values for the examples

Each example below runs inside `main`, after a call to `init()`. The test of this page runs each pair of blocks and compares the output.

```c
#include <stdio.h>
#include "ricemath_diamond.h"

#define LEN(x) (sizeof(x) / sizeof((x)[0]))
rm_diamond_complex J_ID[16], J_DEPH[16], J_DIFF[16], H[4], X[4], A[4], RHO0[4], PLUS[4], KRAUS[8], KET[2];
const double PHASES[2] = {0, 0.5};
const double P1[4] = {0.9, 0.05, 0.03, 0.02}, P2[4] = {0.8, 0.1, 0.05, 0.05};
const double WEIGHTS[4] = {1, 0.5, 0.25, 0.125};
const double PTM_A[3] = {0.9, 0.9, 0.8}, PTM_B[3] = {0.8, 0.8, 0.7};

/* Set entry (r, c) of the n by n complex matrix m. */
static void put(rm_diamond_complex *m, size_t n, size_t r, size_t c, double re, double im) {
  m[r * n + c].re = re;
  m[r * n + c].im = im;
}

/* Fill the shared matrices. Each example runs in main after this call. */
static void init(void) {
  put(J_ID, 4, 0, 0, 1, 0); put(J_ID, 4, 0, 3, 1, 0); put(J_ID, 4, 3, 0, 1, 0); put(J_ID, 4, 3, 3, 1, 0);
  put(J_DEPH, 4, 0, 0, 1, 0); put(J_DEPH, 4, 0, 3, 0.9, 0); put(J_DEPH, 4, 3, 0, 0.9, 0); put(J_DEPH, 4, 3, 3, 1, 0);
  put(J_DIFF, 4, 0, 3, 0.1, 0); put(J_DIFF, 4, 3, 0, 0.1, 0);
  put(H, 2, 0, 0, 0.7071067811865476, 0); put(H, 2, 0, 1, 0.7071067811865476, 0);
  put(H, 2, 1, 0, 0.7071067811865476, 0); put(H, 2, 1, 1, -0.7071067811865476, 0);
  put(X, 2, 0, 1, 1, 0); put(X, 2, 1, 0, 1, 0);
  put(A, 2, 0, 0, 2, 0); put(A, 2, 0, 1, 0, 1); put(A, 2, 1, 0, 0, -1); put(A, 2, 1, 1, 2, 0);
  put(RHO0, 2, 0, 0, 1, 0);
  put(PLUS, 2, 0, 0, 0.5, 0); put(PLUS, 2, 0, 1, 0.5, 0); put(PLUS, 2, 1, 0, 0.5, 0); put(PLUS, 2, 1, 1, 0.5, 0);
  put(KRAUS, 2, 0, 0, 0.9486832980505138, 0); put(KRAUS, 2, 1, 1, 0.9486832980505138, 0);
  put(KRAUS + 4, 2, 0, 1, 0.31622776601683794, 0); put(KRAUS + 4, 2, 1, 0, 0.31622776601683794, 0);
  KET[0].re = 1;
}
```

### pauli_diagonal_diamond

- **In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.
- **Call:**

```c
int32_t rm_diamond_pauli_diagonal_diamond(size_t n, const double *c, size_t c_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_pauli_diagonal_diamond_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `n` | `size_t` | count | the number of qubits, a count from 1 to 4 | integer, 1 to 4 |
| `c` | `const double *` | see meaning | `4^n` finite weights, with no unit, in the order I, X, Y, Z for each qubit (the first qubit is the most significant). The weights can be negative | not null, even for length 0; read only; you own it |
| `c_len` | `size_t` | count | the length of `c`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The sum of the absolute values of the weights, with no unit. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `n` is outside 1 to 4; or `c` has a length other than `4^n` or a number that is not finite. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_pauli_diagonal_diamond(1, WEIGHTS, LEN(WEIGHTS), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
1.875
```

- **Method:** sums the absolute values of the weights.

### pauli_channel_diamond

- **In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.
- **Call:**

```c
int32_t rm_diamond_pauli_channel_diamond(size_t n, const double *p, size_t p_len, const double *q, size_t q_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_pauli_channel_diamond_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `n` | `size_t` | count | the number of qubits, a count from 1 to 4 | integer, 1 to 4 |
| `p` | `const double *` | see meaning | `4^n` probabilities of the first channel, each from 0 to 1, in the order I, X, Y, Z for each qubit | not null, even for length 0; read only; you own it |
| `p_len` | `size_t` | count | the length of `p`, in entries and not in bytes | must match the data |
| `q` | `const double *` | see meaning | the probabilities of the second channel, in the same form | not null, even for length 0; read only; you own it |
| `q_len` | `size_t` | count | the length of `q`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The diamond distance, with no unit. It is the sum of `|p - q|` over all entries. The sums of `p` and `q` are not checked. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `n` is outside 1 to 4; or `p` or `q` has a length other than `4^n`, a number that is not finite, or a number outside 0 to 1. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_pauli_channel_diamond(1, P1, LEN(P1), P2, LEN(P2), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0.2
```

- **Method:** sums the absolute differences of the probabilities.

### qubit_ptm_diamond

- **In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.
- **Call:**

```c
int32_t rm_diamond_qubit_ptm_diamond(const double *a, size_t a_len, const double *b, size_t b_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_qubit_ptm_diamond_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `a` | `const double *` | see meaning | three finite numbers for the X, Y and Z entries of the first channel, with no unit. The identity entry is always 1 | not null, even for length 0; read only; you own it |
| `a_len` | `size_t` | count | the length of `a`, in entries and not in bytes | must match the data |
| `b` | `const double *` | see meaning | three numbers for the second channel, in the same form | not null, even for length 0; read only; you own it |
| `b_len` | `size_t` | count | the length of `b`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The diamond distance, with no unit. The function does not check that the channels are physical. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `a` or `b` has a length other than 3 or a number that is not finite. The function checks `a` first. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_qubit_ptm_diamond(PTM_A, LEN(PTM_A), PTM_B, LEN(PTM_B), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0.15
```

- **Method:** turns each channel into four Pauli probabilities and sums their absolute differences.

### depolarizing_diamond

- **In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.
- **Call:**

```c
int32_t rm_diamond_depolarizing_diamond(size_t d, double p, double q, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_depolarizing_diamond_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d` | `size_t` | count | the system size, a count from 1 to 16. It is the dimension, and not the number of qubits | integer 1 to 16 |
| `p` | `double` | none | the weight of the first channel, a finite number with no unit | finite |
| `q` | `double` | none | the weight of the second channel, in the same form | finite |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The diamond distance, with no unit. It is 0 when `d` is 1. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 16; or `p` or `q` is not finite. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_depolarizing_diamond(2, 0.1, 0.2, &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0.15
```

- **Method:** the formula 2 times `|p - q|` times `(d^2 - 1)` over `d^2`.

### unitary_diamond_from_phases

- **In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.
- **Call:**

```c
int32_t rm_diamond_unitary_diamond_from_phases(const double *phases, size_t phases_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_unitary_diamond_from_phases_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `phases` | `const double *` | radian | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate. Their order and a common shift do not matter | not null, even for length 0; read only; you own it |
| `phases_len` | `size_t` | count | the length of `phases`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The diamond distance, a number from 0 to 2, with no unit. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `phases` is empty, has more than 16 values, or has a value that is not finite. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_unitary_diamond_from_phases(PHASES, LEN(PHASES), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0.494807918509046
```

- **Method:** finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

### unitary_diamond_qubit

- **In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.
- **Call:**

```c
int32_t rm_diamond_unitary_diamond_qubit(const rm_diamond_complex *u, size_t u_len, const rm_diamond_complex *v, size_t v_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_unitary_diamond_qubit_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `u` | `const rm_diamond_complex *` | see meaning | the first gate, 4 complex numbers (a 2 by 2 matrix, row by row), finite and unitary within 2^-12 per entry | not null, even for length 0; read only; you own it |
| `u_len` | `size_t` | count | the length of `u`, in entries and not in bytes | must match the data |
| `v` | `const rm_diamond_complex *` | see meaning | the second gate, in the same form | not null, even for length 0; read only; you own it |
| `v_len` | `size_t` | count | the length of `v`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The diamond distance, a number from 0 to 2, with no unit. A global phase does not change it. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. The function checks `u` first. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_unitary_diamond_qubit(H, LEN(H), X, LEN(X), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
1.4142135623731
```

- **Method:** forms `W`, the conjugate transpose of `u` times `v`, and uses the gap of its two eigenvalues, with a stable formula.

### unitary_discrimination_from_phases

- **In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.
- **Call:**

```c
int32_t rm_diamond_unitary_discrimination_from_phases(double prior, const double *phases, size_t phases_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_unitary_discrimination_from_phases_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `prior` | `double` | none | the first guess for the first gate, a finite number from 0 to 1 | 0 to 1 |
| `phases` | `const double *` | radian | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate | not null, even for length 0; read only; you own it |
| `phases_len` | `size_t` | count | the length of `phases`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The best success probability, from 0 to 1. For equal gates, it is the larger of the prior and 1 minus the prior. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `prior` is not finite or is outside 0 to 1; or `phases` is empty, has more than 16 values, or has a value that is not finite. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_unitary_discrimination_from_phases(0.5, PHASES, LEN(PHASES), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0.623701979627261
```

- **Method:** a formula from the prior and the sine of half of the shortest arc that holds the phases.

### unitary_discrimination_qubit

- **In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.
- **Call:**

```c
int32_t rm_diamond_unitary_discrimination_qubit(double prior, const rm_diamond_complex *u, size_t u_len, const rm_diamond_complex *v, size_t v_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_unitary_discrimination_qubit_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `prior` | `double` | none | the first guess for the first gate, a finite number from 0 to 1 | 0 to 1 |
| `u` | `const rm_diamond_complex *` | see meaning | the first gate, 4 complex numbers (a 2 by 2 matrix, row by row), unitary within 2^-12 per entry | not null, even for length 0; read only; you own it |
| `u_len` | `size_t` | count | the length of `u`, in entries and not in bytes | must match the data |
| `v` | `const rm_diamond_complex *` | see meaning | the second gate, in the same form | not null, even for length 0; read only; you own it |
| `v_len` | `size_t` | count | the length of `v`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The best success probability, from 0 to 1. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `prior` is not finite or is outside 0 to 1; or `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_unitary_discrimination_qubit(0.5, H, LEN(H), X, LEN(X), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0.853553390593274
```

- **Method:** the same formula as for phases, with the half gap of the two eigenvalues of the conjugate of `u` times `v`.

### hermitian_eigenvalues

- **In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"
- **Call:**

```c
int32_t rm_diamond_hermitian_eigenvalues(size_t d, const rm_diamond_complex *a, size_t a_len, double *values, size_t values_len, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_hermitian_eigenvalues_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d` | `size_t` | count | the matrix size, a count from 1 to 16 | integer 1 to 16 |
| `a` | `const rm_diamond_complex *` | see meaning | the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian. Its unit is your unit | not null, even for length 0; read only; you own it |
| `a_len` | `size_t` | count | the length of `a`, in entries and not in bytes | must match the data |
| `values` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `values_len` | `size_t` | count | the length of `values`, in entries and not in bytes | must match the data |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** the list in `out` (and `values` or `vectors`). The eigenvalues, in rising order, in the unit of `a`. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` is too short; or the calculation does not finish. A null pointer gives `null_pointer` (kind 3). The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double values[2];
int32_t rc = rm_diamond_hermitian_eigenvalues(2, A, LEN(A), values, LEN(values), &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
for (size_t i = 0; i < 2; i++) {
  printf("%.15g\n", values[i]);
}
```

```text
1
3
```

- **Method:** Jacobi rotations on the lower triangle of the matrix.

### hermitian_eigen

- **In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.
- **Call:**

```c
int32_t rm_diamond_hermitian_eigen(size_t d, const rm_diamond_complex *a, size_t a_len, double *values, size_t values_len, rm_diamond_complex *vectors, size_t vectors_len, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_hermitian_eigen_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d` | `size_t` | count | the matrix size, a count from 1 to 16 | integer 1 to 16 |
| `a` | `const rm_diamond_complex *` | see meaning | the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian | not null, even for length 0; read only; you own it |
| `a_len` | `size_t` | count | the length of `a`, in entries and not in bytes | must match the data |
| `values` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `values_len` | `size_t` | count | the length of `values`, in entries and not in bytes | must match the data |
| `vectors` | `rm_diamond_complex *` | see Result | where the library writes the result | not null, writable, you own it |
| `vectors_len` | `size_t` | count | the length of `vectors`, in entries and not in bytes | must match the data |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** the list in `out` (and `values` or `vectors`). The eigenvalues, in rising order. Column `k` of `vectors` is the direction for `values[k]`. The directions have length 1 and are at right angles. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` or `vectors` is too short; or the calculation does not finish. A null pointer gives `null_pointer` (kind 3). The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double values[2];
rm_diamond_complex vectors[4];
int32_t rc = rm_diamond_hermitian_eigen(2, A, LEN(A), values, LEN(values), vectors, LEN(vectors), &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
for (size_t i = 0; i < 2; i++) {
  printf("%.15g\n", values[i]);
}
for (size_t i = 0; i < 4; i++) {
  printf("(%.15g, %.15g)\n", vectors[i].re, vectors[i].im);
}
```

```text
1
3
(0.707106781186547, 0)
(0.707106781186547, 0)
(0, 0.707106781186547)
(0, -0.707106781186547)
```

- **Method:** Jacobi rotations on the lower triangle of the matrix, with the rotations collected for the vectors.

### psd_sqrt

- **In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.
- **Call:**

```c
int32_t rm_diamond_psd_sqrt(size_t d, const rm_diamond_complex *a, size_t a_len, rm_diamond_complex *out, size_t out_len, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_psd_sqrt_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d` | `size_t` | count | the matrix size, a count from 1 to 16 | integer 1 to 16 |
| `a` | `const rm_diamond_complex *` | see meaning | the matrix, `d * d` complex numbers, row by row. Hermitian, with no eigenvalue below a small negative limit. Its unit is your unit | not null, even for length 0; read only; you own it |
| `a_len` | `size_t` | count | the length of `a`, in entries and not in bytes | must match the data |
| `out` | `rm_diamond_complex *` | see Result | where the library writes the result | not null, writable, you own it |
| `out_len` | `size_t` | count | the length of `out`, in entries and not in bytes | must match the data |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** the list in `out` (and `values` or `vectors`). The root matrix. Its unit is the square root of the unit of `a`. Very small eigenvalues count as zero. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `out` is too short; an eigenvalue is clearly negative; or the calculation does not finish. A null pointer gives `null_pointer` (kind 3). The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
rm_diamond_complex out[4];
int32_t rc = rm_diamond_psd_sqrt(2, A, LEN(A), out, LEN(out), &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
for (size_t i = 0; i < 4; i++) {
  printf("(%.15g, %.15g)\n", out[i].re, out[i].im);
}
```

```text
(1.36602540378444, 0)
(0, 0.366025403784438)
(0, -0.366025403784438)
(1.36602540378444, 0)
```

- **Method:** takes the eigenvalues and directions, then roots each eigenvalue and rebuilds the matrix.

### trace_norm

- **In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.
- **Call:**

```c
int32_t rm_diamond_trace_norm(size_t d, const rm_diamond_complex *a, size_t a_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_trace_norm_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d` | `size_t` | count | the matrix size, a count from 1 to 16 | integer 1 to 16 |
| `a` | `const rm_diamond_complex *` | see meaning | the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian | not null, even for length 0; read only; you own it |
| `a_len` | `size_t` | count | the length of `a`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. One number, 0 or more, in the unit of `a`. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. A null pointer gives `null_pointer` (kind 3). The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_trace_norm(2, A, LEN(A), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
4
```

- **Method:** sums the absolute values of the eigenvalues.

### operator_norm

- **In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.
- **Call:**

```c
int32_t rm_diamond_operator_norm(size_t d, const rm_diamond_complex *a, size_t a_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_operator_norm_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d` | `size_t` | count | the matrix size, a count from 1 to 16 | integer 1 to 16 |
| `a` | `const rm_diamond_complex *` | see meaning | the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian | not null, even for length 0; read only; you own it |
| `a_len` | `size_t` | count | the length of `a`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. One number, 0 or more, in the unit of `a`. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. A null pointer gives `null_pointer` (kind 3). The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_operator_norm(2, A, LEN(A), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
3
```

- **Method:** takes the largest absolute value of the eigenvalues.

### helstrom_success

- **In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.
- **Call:**

```c
int32_t rm_diamond_helstrom_success(size_t d, double prior, const rm_diamond_complex *rho, size_t rho_len, const rm_diamond_complex *sigma, size_t sigma_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_helstrom_success_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d` | `size_t` | count | the state size, a count from 1 to 16 | integer 1 to 16 |
| `prior` | `double` | none | the first guess for the first state, from 0 to 1 | 0 to 1 |
| `rho` | `const rm_diamond_complex *` | see meaning | the first state, `d * d` complex numbers, Hermitian, row by row | not null, even for length 0; read only; you own it |
| `rho_len` | `size_t` | count | the length of `rho`, in entries and not in bytes | must match the data |
| `sigma` | `const rm_diamond_complex *` | see meaning | the second state, in the same form | not null, even for length 0; read only; you own it |
| `sigma_len` | `size_t` | count | the length of `sigma`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The best success probability, a number from 0 to 1. Only the shape of the inputs is checked. You must give states with trace 1 and no negative eigenvalue. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 16; `prior` is not finite or is outside 0 to 1; `rho` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. A null pointer gives `null_pointer` (kind 3). The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_helstrom_success(2, 0.5, RHO0, LEN(RHO0), PLUS, LEN(PLUS), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0.853553390593274
```

- **Method:** the Helstrom formula, one half of 1 plus the trace norm of the weighted difference of the states, with a limit of 1.

### choi_from_kraus

- **In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.
- **Call:**

```c
int32_t rm_diamond_choi_from_kraus(size_t d_in, size_t d_out, const rm_diamond_complex *kraus, size_t kraus_len, rm_diamond_complex *out, size_t out_len, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_choi_from_kraus_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d_in` | `size_t` | count | the input size, a count from 1 to 16 | integer 1 to 16 |
| `d_out` | `size_t` | count | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16 | integer 1 to 16; d_in × d_out at most 16 |
| `kraus` | `const rm_diamond_complex *` | see meaning | one or more blocks, each of `d_out` rows and `d_in` columns, row by row, as complex numbers that are finite | not null, even for length 0; read only; you own it |
| `kraus_len` | `size_t` | count | the length of `kraus`, in entries and not in bytes | must match the data |
| `out` | `rm_diamond_complex *` | see Result | where the library writes the result | not null, writable, you own it |
| `out_len` | `size_t` | count | the length of `out`, in entries and not in bytes | must match the data |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** the list in `out` (and `values` or `vectors`). The Choi matrix, with no scaling. The function does not check that the channel keeps the trace. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `d_in` or `d_out` is out of range, or the product is more than 16; `kraus` is empty, has a length that is not a whole number of blocks, or has a number that is not finite; or `out` is too short. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
rm_diamond_complex out[16];
int32_t rc = rm_diamond_choi_from_kraus(2, 2, KRAUS, LEN(KRAUS), out, LEN(out), &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
for (size_t i = 0; i < 4; i++) {
  printf("(%.15g, %.15g)\n", out[i].re, out[i].im);
}
```

```text
(0.9, 0)
(0, 0)
(0, 0)
(0.9, 0)
```

- **Method:** adds, for each Kraus block, the product of the block entries with the conjugate entries.

### choi_of_unitary

- **In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.
- **Call:**

```c
int32_t rm_diamond_choi_of_unitary(size_t d, const rm_diamond_complex *u, size_t u_len, rm_diamond_complex *out, size_t out_len, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_choi_of_unitary_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d` | `size_t` | count | the gate size, a count from 1 to 16, with `d * d` at most 16 | integer 1 to 16 |
| `u` | `const rm_diamond_complex *` | see meaning | the unitary, `d * d` complex numbers, row by row, all finite. Each entry of `u` times its conjugate transpose, less the identity, must be within 2^-12 (about 0.000244) | not null, even for length 0; read only; you own it |
| `u_len` | `size_t` | count | the length of `u`, in entries and not in bytes | must match the data |
| `out` | `rm_diamond_complex *` | see Result | where the library writes the result | not null, writable, you own it |
| `out_len` | `size_t` | count | the length of `out`, in entries and not in bytes | must match the data |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** the list in `out` (and `values` or `vectors`). The Choi matrix, with no scaling. Its trace is `d`. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `d` is out of range, or `d * d` is more than 16; `u` has the wrong length, has a number that is not finite or is not unitary; or `out` is too short. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
rm_diamond_complex out[16];
int32_t rc = rm_diamond_choi_of_unitary(2, H, LEN(H), out, LEN(out), &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
for (size_t i = 0; i < 4; i++) {
  printf("(%.15g, %.15g)\n", out[i].re, out[i].im);
}
```

```text
(0.5, 0)
(0.5, 0)
(0.5, 0)
(-0.5, 0)
```

- **Method:** the Kraus form with one block, `u`.

### choi_output_trace

- **In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.
- **Call:**

```c
int32_t rm_diamond_choi_output_trace(size_t d_in, size_t d_out, const rm_diamond_complex *j, size_t j_len, rm_diamond_complex *out, size_t out_len, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_choi_output_trace_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d_in` | `size_t` | count | the input size, a count from 1 to 16 | integer 1 to 16 |
| `d_out` | `size_t` | count | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16 | integer 1 to 16; d_in × d_out at most 16 |
| `j` | `const rm_diamond_complex *` | see meaning | the Choi matrix, `(d_in * d_out)^2` complex numbers that are finite, row by row | not null, even for length 0; read only; you own it |
| `j_len` | `size_t` | count | the length of `j`, in entries and not in bytes | must match the data |
| `out` | `rm_diamond_complex *` | see Result | where the library writes the result | not null, writable, you own it |
| `out_len` | `size_t` | count | the length of `out`, in entries and not in bytes | must match the data |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** the list in `out` (and `values` or `vectors`). A `d_in` by `d_in` matrix. It is the identity for a Choi matrix with no scaling of a channel that keeps the trace. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length or a number that is not finite; or `out` is too short. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
rm_diamond_complex out[4];
int32_t rc = rm_diamond_choi_output_trace(2, 2, J_ID, LEN(J_ID), out, LEN(out), &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
for (size_t i = 0; i < 4; i++) {
  printf("(%.15g, %.15g)\n", out[i].re, out[i].im);
}
```

```text
(1, 0)
(0, 0)
(0, 0)
(1, 0)
```

- **Method:** adds the entries of `j` that have the same output index.

### diamond_bounds

- **In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.
- **Call:**

```c
int32_t rm_diamond_diamond_bounds(size_t d_in, size_t d_out, const rm_diamond_complex *j, size_t j_len, rm_diamond_bounds *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_diamond_bounds_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d_in` | `size_t` | count | the input size, a count from 1 to 16 | integer 1 to 16 |
| `d_out` | `size_t` | count | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16 | integer 1 to 16; d_in × d_out at most 16 |
| `j` | `const rm_diamond_complex *` | see meaning | the Choi matrix with no scaling, `(d_in * d_out)^2` complex numbers, Hermitian, row by row | not null, even for length 0; read only; you own it |
| `j_len` | `size_t` | count | the length of `j`, in entries and not in bytes | must match the data |
| `out` | `rm_diamond_bounds *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `rm_diamond_bounds` in `*out`, fields `lower` and `upper` (`double`). A `DiamondBounds` value with a `lower` and an `upper` number, with no unit. The two numbers can differ. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. A null pointer gives `null_pointer` (kind 3). The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
rm_diamond_bounds out;
int32_t rc = rm_diamond_diamond_bounds(2, 2, J_ID, LEN(J_ID), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g %.15g\n", (double)out.lower, (double)out.upper);
```

```text
1 1
```

- **Method:** the lower limit is the trace norm of `j` over `d_in`; the upper limit is the largest eigenvalue of the output trace of the absolute value of `j`, and never below the lower limit.

### diamond_distance_bounds

- **In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.
- **Call:**

```c
int32_t rm_diamond_diamond_distance_bounds(size_t d_in, size_t d_out, const rm_diamond_complex *j1, size_t j1_len, const rm_diamond_complex *j2, size_t j2_len, rm_diamond_bounds *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_diamond_distance_bounds_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d_in` | `size_t` | count | the input size, a count from 1 to 16 | integer 1 to 16 |
| `d_out` | `size_t` | count | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16 | integer 1 to 16; d_in × d_out at most 16 |
| `j1` | `const rm_diamond_complex *` | see meaning | the first Choi matrix with no scaling, Hermitian, `(d_in * d_out)^2` complex numbers | not null, even for length 0; read only; you own it |
| `j1_len` | `size_t` | count | the length of `j1`, in entries and not in bytes | must match the data |
| `j2` | `const rm_diamond_complex *` | see meaning | the second Choi matrix, in the same form | not null, even for length 0; read only; you own it |
| `j2_len` | `size_t` | count | the length of `j2`, in entries and not in bytes | must match the data |
| `out` | `rm_diamond_bounds *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `rm_diamond_bounds` in `*out`, fields `lower` and `upper` (`double`). A `DiamondBounds` value with a `lower` and an `upper` number, with no unit. Equal inputs give 0 and 0. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `d_in` or `d_out` is out of range, or the product is more than 16; `j1` or `j2` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. A null pointer gives `null_pointer` (kind 3). The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
rm_diamond_bounds out;
int32_t rc = rm_diamond_diamond_distance_bounds(2, 2, J_ID, LEN(J_ID), J_DEPH, LEN(J_DEPH), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g %.15g\n", (double)out.lower, (double)out.upper);
```

```text
0.1 0.1
```

- **Method:** the bounds of `diamond_bounds` for the difference `j1 - j2`.

### diamond_lower_at

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.
- **Call:**

```c
int32_t rm_diamond_diamond_lower_at(size_t d_in, size_t d_out, const rm_diamond_complex *j, size_t j_len, const rm_diamond_complex *sigma, size_t sigma_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_diamond_lower_at_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d_in` | `size_t` | count | the input size, a count from 1 to 16 | integer 1 to 16 |
| `d_out` | `size_t` | count | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16 | integer 1 to 16; d_in × d_out at most 16 |
| `j` | `const rm_diamond_complex *` | see meaning | the Hermitian Choi matrix of the difference, `(d_in * d_out)^2` complex numbers | not null, even for length 0; read only; you own it |
| `j_len` | `size_t` | count | the length of `j`, in entries and not in bytes | must match the data |
| `sigma` | `const rm_diamond_complex *` | see meaning | the input state, `d_in * d_in` complex numbers, Hermitian, with trace 1 within 2^-12 and no negative eigenvalue | not null, even for length 0; read only; you own it |
| `sigma_len` | `size_t` | count | the length of `sigma`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. One number with no unit. It is a lower limit; it can be below the true value. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when a size is out of range; `j` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; the trace of `sigma` is not 1 within 2^-12; `sigma` has a clearly negative eigenvalue; or the calculation does not finish. A null pointer gives `null_pointer` (kind 3). The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_diamond_lower_at(2, 2, J_DIFF, LEN(J_DIFF), RHO0, LEN(RHO0), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0
```

- **Method:** takes the trace norm of the output of `j` with the square root of `sigma` on both sides of the input part.

### diamond_lower_product

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.
- **Call:**

```c
int32_t rm_diamond_diamond_lower_product(size_t d_in, size_t d_out, const rm_diamond_complex *j, size_t j_len, const rm_diamond_complex *ket, size_t ket_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_diamond_lower_product_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d_in` | `size_t` | count | the input size, a count from 1 to 16 | integer 1 to 16 |
| `d_out` | `size_t` | count | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16 | integer 1 to 16; d_in × d_out at most 16 |
| `j` | `const rm_diamond_complex *` | see meaning | the Hermitian Choi matrix of the difference, `(d_in * d_out)^2` complex numbers | not null, even for length 0; read only; you own it |
| `j_len` | `size_t` | count | the length of `j`, in entries and not in bytes | must match the data |
| `ket` | `const rm_diamond_complex *` | see meaning | `d_in` complex amplitudes, finite, with squared length 1 within 2^-12 | not null, even for length 0; read only; you own it |
| `ket_len` | `size_t` | count | the length of `ket`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. One number with no unit. It is a lower limit; it can be below the true value. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when a size is out of range; `j` has the wrong length, a number that is not finite or is not Hermitian; `ket` has the wrong length, a number that is not finite or a squared length that is not 1 within 2^-12; or the calculation does not finish. A null pointer gives `null_pointer` (kind 3). The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_diamond_lower_product(2, 2, J_DIFF, LEN(J_DIFF), KET, LEN(KET), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0
```

- **Method:** forms the output matrix for the input `ket` and takes its trace norm.

### pauli_twirl

- **In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.
- **Call:**

```c
int32_t rm_diamond_pauli_twirl(size_t n, const rm_diamond_complex *j, size_t j_len, double *out, size_t out_len, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_pauli_twirl_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `n` | `size_t` | count | the number of qubits, 1 or 2 | integer, 1 to 4 |
| `j` | `const rm_diamond_complex *` | see meaning | the Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers, where `d = 2^n` | not null, even for length 0; read only; you own it |
| `j_len` | `size_t` | count | the length of `j`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `out_len` | `size_t` | count | the length of `out`, in entries and not in bytes | must match the data |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** the list in `out` (and `values` or `vectors`). The probabilities, in the order I, X, Y, Z for each qubit. They have no unit. The function does not check that the channel is valid. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `n` is not 1 or 2; `j` has the wrong length, a number that is not finite or is not Hermitian; or `out` is too short. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out[4];
int32_t rc = rm_diamond_pauli_twirl(1, J_ID, LEN(J_ID), out, LEN(out), &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
for (size_t i = 0; i < 4; i++) {
  printf("%.15g\n", out[i]);
}
```

```text
1
0
0
0
```

- **Method:** projects the Choi matrix on each Pauli operation.

### average_gate_fidelity

- **In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.
- **Call:**

```c
int32_t rm_diamond_average_gate_fidelity(size_t d, const rm_diamond_complex *j, size_t j_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_average_gate_fidelity_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d` | `size_t` | count | the system size, a count from 1 to 4. It is the dimension, and not the number of qubits | integer 1 to 16 |
| `j` | `const rm_diamond_complex *` | see meaning | the Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers | not null, even for length 0; read only; you own it |
| `j_len` | `size_t` | count | the length of `j`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. A number with no unit, up to 1. The function does not check that the channel is valid. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 4; or `j` has the wrong length, a number that is not finite or is not Hermitian. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_average_gate_fidelity(2, J_ID, LEN(J_ID), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
1
```

- **Method:** finds the process fidelity from the diagonal terms of `j`, then uses `(d * F + 1) / (d + 1)`.

### schatten_norm

- **In plain words:** Finds the Schatten p-norm of a Hermitian matrix. It is the p-th root of the sum of the p-th powers of the absolute eigenvalues. Use it when you need a matrix size other than the trace norm or the operator norm.
- **Call:**

```c
int32_t rm_diamond_schatten_norm(size_t d, const rm_diamond_complex *a, size_t a_len, double p, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_schatten_norm_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d` | `size_t` | count | the system size, a count | integer 1 to 16 |
| `a` | `const rm_diamond_complex *` | see meaning | the matrix or the entries | not null, even for length 0; read only; you own it |
| `a_len` | `size_t` | count | the length of `a`, in entries and not in bytes | must match the data |
| `p` | `double` | none | a weight or a probability list | finite |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The value, in the unit that the plain words give. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_schatten_norm(2, A, LEN(A), 2, &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
3.16227766016838
```

- **Method:** Eigenvalues of the matrix, then the p-norm of their absolute values.

### state_fidelity

- **In plain words:** Tells how close two quantum states are. The answer is from 0 (states with no overlap) to 1 (the same state).
- **Call:**

```c
int32_t rm_diamond_state_fidelity(size_t d, const rm_diamond_complex *rho, size_t rho_len, const rm_diamond_complex *sigma, size_t sigma_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_state_fidelity_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d` | `size_t` | count | the system size, a count | integer 1 to 16 |
| `rho` | `const rm_diamond_complex *` | see meaning | rho | not null, even for length 0; read only; you own it |
| `rho_len` | `size_t` | count | the length of `rho`, in entries and not in bytes | must match the data |
| `sigma` | `const rm_diamond_complex *` | see meaning | sigma | not null, even for length 0; read only; you own it |
| `sigma_len` | `size_t` | count | the length of `sigma`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The value, in the unit that the plain words give. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_state_fidelity(2, RHO0, LEN(RHO0), PLUS, LEN(PLUS), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0.5
```

- **Method:** The square of the trace of the square root of sqrt(rho) sigma sqrt(rho), from eigen-decompositions.

### weyl_channel_diamond

- **In plain words:** Finds the diamond distance between two Weyl channels of size `d`. A Weyl channel applies one of `d * d` shift-and-phase operations at random. Each operation has a probability.
- **Call:**

```c
int32_t rm_diamond_weyl_channel_diamond(size_t d, const double *p, size_t p_len, const double *q, size_t q_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_weyl_channel_diamond_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d` | `size_t` | count | the system size, a count | integer 1 to 16 |
| `p` | `const double *` | see meaning | a weight or a probability list | not null, even for length 0; read only; you own it |
| `p_len` | `size_t` | count | the length of `p`, in entries and not in bytes | must match the data |
| `q` | `const double *` | see meaning | the second weight or probability list | not null, even for length 0; read only; you own it |
| `q_len` | `size_t` | count | the length of `q`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The value, in the unit that the plain words give. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_weyl_channel_diamond(2, P1, LEN(P1), P2, LEN(P2), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0.2
```

- **Method:** Closed formula for the difference of the two probability lists. No solver.

### dephasing_diamond

- **In plain words:** Finds the diamond distance between two dephasing channels of size `d`. A dephasing channel loses the phase of a system with some weight.
- **Call:**

```c
int32_t rm_diamond_dephasing_diamond(size_t d, double p, double q, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_dephasing_diamond_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d` | `size_t` | count | the system size, a count | integer 1 to 16 |
| `p` | `double` | none | a weight or a probability list | finite |
| `q` | `double` | none | the second weight or probability list | finite |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The value, in the unit that the plain words give. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_dephasing_diamond(2, 0.1, 0.2, &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0.1
```

- **Method:** Closed formula for dephasing channels. No solver.

### weyl_channel_choi

- **In plain words:** Builds the Choi matrix of a Weyl channel of size `d`, from its `d * d` probabilities. Use it to pass a Weyl channel to a function that takes a Choi matrix.
- **Call:**

```c
int32_t rm_diamond_weyl_channel_choi(size_t d, const double *p, size_t p_len, rm_diamond_complex *out, size_t out_len, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_weyl_channel_choi_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d` | `size_t` | count | the system size, a count | integer 1 to 16 |
| `p` | `const double *` | see meaning | a weight or a probability list | not null, even for length 0; read only; you own it |
| `p_len` | `size_t` | count | the length of `p`, in entries and not in bytes | must match the data |
| `out` | `rm_diamond_complex *` | see Result | where the library writes the result | not null, writable, you own it |
| `out_len` | `size_t` | count | the length of `out`, in entries and not in bytes | must match the data |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** the list in `out` (and `values` or `vectors`). The list of numbers, flat; each complex entry is two numbers (re, im). The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
rm_diamond_complex out[16];
int32_t rc = rm_diamond_weyl_channel_choi(2, P1, LEN(P1), out, LEN(out), &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
for (size_t i = 0; i < 4; i++) {
  printf("(%.15g, %.15g)\n", out[i].re, out[i].im);
}
```

```text
(0.95, 0)
(0, 0)
(0, 0)
(0.85, -6.12323399573677e-18)
```

- **Method:** Sum of the Weyl operations, weighted by their probabilities.

### pauli_transfer_matrix

- **In plain words:** Builds the Pauli transfer matrix of a channel from its Choi matrix. The matrix shows how the channel changes each Pauli operation.
- **Call:**

```c
int32_t rm_diamond_pauli_transfer_matrix(size_t n, const rm_diamond_complex *j, size_t j_len, double *out, size_t out_len, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_pauli_transfer_matrix_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `n` | `size_t` | count | the number of qubits, a count | integer, 1 to 4 |
| `j` | `const rm_diamond_complex *` | see meaning | the Choi matrix, complex numbers row by row | not null, even for length 0; read only; you own it |
| `j_len` | `size_t` | count | the length of `j`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `out_len` | `size_t` | count | the length of `out`, in entries and not in bytes | must match the data |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** the list in `out` (and `values` or `vectors`). The list of numbers, flat; each complex entry is two numbers (re, im). The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out[16];
int32_t rc = rm_diamond_pauli_transfer_matrix(1, J_ID, LEN(J_ID), out, LEN(out), &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
for (size_t i = 0; i < 4; i++) {
  printf("%.15g\n", out[i]);
}
```

```text
1
0
0
0
```

- **Method:** Trace of each Pauli operation pair against the Choi matrix.

### process_fidelity

- **In plain words:** Tells how close a channel is to the perfect "do nothing" channel. The answer is from 0 to 1, and 1 means no change.
- **Call:**

```c
int32_t rm_diamond_process_fidelity(size_t d, const rm_diamond_complex *j, size_t j_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_process_fidelity_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `d` | `size_t` | count | the system size, a count | integer 1 to 16 |
| `j` | `const rm_diamond_complex *` | see meaning | the Choi matrix, complex numbers row by row | not null, even for length 0; read only; you own it |
| `j_len` | `size_t` | count | the length of `j`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The value, in the unit that the plain words give. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_process_fidelity(2, J_ID, LEN(J_ID), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
1
```

- **Method:** Overlap of the Choi matrix with the identity channel.

### unitarity

- **In plain words:** Tells how much of the purity of a state a channel keeps. The answer is 1 for a noise-free gate and less for noise.
- **Call:**

```c
int32_t rm_diamond_unitarity(size_t n, const rm_diamond_complex *j, size_t j_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_unitarity_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `n` | `size_t` | count | the number of qubits, a count | integer, 1 to 4 |
| `j` | `const rm_diamond_complex *` | see meaning | the Choi matrix, complex numbers row by row | not null, even for length 0; read only; you own it |
| `j_len` | `size_t` | count | the length of `j`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The value, in the unit that the plain words give. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_unitarity(1, J_ID, LEN(J_ID), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
1
```

- **Method:** Squared size of the non-identity part of the Pauli transfer matrix, scaled.

### unitary_diamond_copies_from_phases

- **In plain words:** Finds the diamond distance between two gates when you use `copies` copies of each gate side by side. The gates come as eigenphases.
- **Call:**

```c
int32_t rm_diamond_unitary_diamond_copies_from_phases(const double *phases, size_t phases_len, uint32_t copies, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_unitary_diamond_copies_from_phases_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `phases` | `const double *` | radian | eigenphases of the first gate's conjugate times the second gate | not null, even for length 0; read only; you own it |
| `phases_len` | `size_t` | count | the length of `phases`, in entries and not in bytes | must match the data |
| `copies` | `uint32_t` | count | the number of copies, a count | integer, at least 1 |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The value, in the unit that the plain words give. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_unitary_diamond_copies_from_phases(PHASES, LEN(PHASES), 3, &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
1.36327752004667
```

- **Method:** Closed formula for unitary channels, with the phases repeated for the copies.

### unitary_discrimination_copies_from_phases

- **In plain words:** Finds the best chance to name the right gate when you can use `copies` copies of it. The gates come as eigenphases.
- **Call:**

```c
int32_t rm_diamond_unitary_discrimination_copies_from_phases(double prior, const double *phases, size_t phases_len, uint32_t copies, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_unitary_discrimination_copies_from_phases_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `prior` | `double` | none | the first guess for the first channel or state, from 0 to 1 | 0 to 1 |
| `phases` | `const double *` | radian | eigenphases of the first gate's conjugate times the second gate | not null, even for length 0; read only; you own it |
| `phases_len` | `size_t` | count | the length of `phases`, in entries and not in bytes | must match the data |
| `copies` | `uint32_t` | count | the number of copies, a count | integer, at least 1 |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The value, in the unit that the plain words give. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_unitary_discrimination_copies_from_phases(0.5, PHASES, LEN(PHASES), 3, &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0.840819380011667
```

- **Method:** Helstrom bound for unitary channels, with the phases repeated for the copies.

### copies_for_perfect_discrimination

- **In plain words:** Counts the copies of a gate that you need to name the right gate with certainty. The gates come as eigenphases.
- **Call:**

```c
int32_t rm_diamond_copies_for_perfect_discrimination(const double *phases, size_t phases_len, uint32_t *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_copies_for_perfect_discrimination_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `phases` | `const double *` | radian | eigenphases of the first gate's conjugate times the second gate | not null, even for length 0; read only; you own it |
| `phases_len` | `size_t` | count | the length of `phases`, in entries and not in bytes | must match the data |
| `out` | `uint32_t *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `uint32_t` in `*out`. The value, in the unit that the plain words give. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
uint32_t out;
int32_t rc = rm_diamond_copies_for_perfect_discrimination(PHASES, LEN(PHASES), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%u\n", (unsigned)out);
```

```text
7
```

- **Method:** Smallest count of copies at which the phase spread reaches a half turn.

### pauli_channel_discrimination

- **In plain words:** Finds the best chance to name the right one of two Pauli channels, with a first guess `prior`.
- **Call:**

```c
int32_t rm_diamond_pauli_channel_discrimination(double prior, size_t n, const double *p, size_t p_len, const double *q, size_t q_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_pauli_channel_discrimination_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `prior` | `double` | none | the first guess for the first channel or state, from 0 to 1 | 0 to 1 |
| `n` | `size_t` | count | the number of qubits, a count | integer, 1 to 4 |
| `p` | `const double *` | see meaning | a weight or a probability list | not null, even for length 0; read only; you own it |
| `p_len` | `size_t` | count | the length of `p`, in entries and not in bytes | must match the data |
| `q` | `const double *` | see meaning | the second weight or probability list | not null, even for length 0; read only; you own it |
| `q_len` | `size_t` | count | the length of `q`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The value, in the unit that the plain words give. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_pauli_channel_discrimination(0.5, 1, P1, LEN(P1), P2, LEN(P2), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0.55
```

- **Method:** Helstrom bound from the Pauli probability lists.

### depolarizing_discrimination

- **In plain words:** Finds the best chance to name the right one of two depolarizing channels of size `d`, with a first guess `prior`.
- **Call:**

```c
int32_t rm_diamond_depolarizing_discrimination(double prior, size_t d, double p, double q, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_depolarizing_discrimination_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `prior` | `double` | none | the first guess for the first channel or state, from 0 to 1 | 0 to 1 |
| `d` | `size_t` | count | the system size, a count | integer 1 to 16 |
| `p` | `double` | none | a weight or a probability list | finite |
| `q` | `double` | none | the second weight or probability list | finite |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The value, in the unit that the plain words give. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_depolarizing_discrimination(0.5, 2, 0.1, 0.2, &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0.5375
```

- **Method:** Helstrom bound for depolarizing channels.

### qubit_ptm_discrimination

- **In plain words:** Finds the best chance to name the right one of two one-qubit channels given as Pauli transfer matrix entries, with a first guess `prior`.
- **Call:**

```c
int32_t rm_diamond_qubit_ptm_discrimination(double prior, const double *a, size_t a_len, const double *b, size_t b_len, double *out, rm_diamond_error_detail *detail);
```

  The `float` form is `rm_diamond_qubit_ptm_discrimination_f32`. It takes `float` and `rm_diamond_complex_f32` where this form takes `double` and `rm_diamond_complex`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits and ownership |
| --- | --- | --- | --- | --- |
| `prior` | `double` | none | the first guess for the first channel or state, from 0 to 1 | 0 to 1 |
| `a` | `const double *` | see meaning | the matrix or the entries | not null, even for length 0; read only; you own it |
| `a_len` | `size_t` | count | the length of `a`, in entries and not in bytes | must match the data |
| `b` | `const double *` | see meaning | the second entries | not null, even for length 0; read only; you own it |
| `b_len` | `size_t` | count | the length of `b`, in entries and not in bytes | must match the data |
| `out` | `double *` | see Result | where the library writes the result | not null, writable, you own it |
| `detail` | `rm_diamond_error_detail *` | none | where the library writes the error detail | may be null; you own it |

- **Result:** `double` in `*out`. The value, in the unit that the plain words give. The function returns `int32_t`: 0 for success, else the error code. It writes the output only on code 0.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. A null pointer gives `null_pointer` (kind 3). Correct the input that the error names (`field` in the detail).
- **Example:** this runs in `main` after `init()` of the shared values.

```c
rm_diamond_error_detail detail;
double out;
int32_t rc = rm_diamond_qubit_ptm_discrimination(0.5, PTM_A, LEN(PTM_A), PTM_B, LEN(PTM_B), &out, &detail);
if (rc != 0) {
  printf("error %d: %s\n", (int)rc, detail.reason);
  return 1;
}
printf("%.15g\n", (double)out);
```

```text
0.5375
```

- **Method:** Helstrom bound from the Pauli transfer entries.

## Errors

Code 0 means success. For a named parameter, the code is `kind + 256 * (position + 1)`, with the zero-based C parameter position; otherwise it is the kind alone.
For example, `depolarizing_diamond` with `d = 17` returns 257: kind 1, position 0.
`rm_diamond_error_kind(code)` gives `code & 255`; when `code >= 256`, `code / 256 - 1` gives the position.

| Kind | `rm_diamond_error_kind_name` text | Meaning |
|---|---|---|
| 0 | `ok` | Success. |
| 1 | `invalid_input` | Invalid core input or conversion limit. |
| 2 | `no_value` | Eigen decomposition did not converge. |
| 3 | `null_pointer` | Required pointer is null. |
| 4 | `panic` | Internal panic caught with std enabled. |
| 5 | `unknown_error` | Unrecognized core error. |

Unrecognized kinds have name `unknown`. The name function accepts an encoded code and looks up its kind (769 gives `invalid_input`).
It and `rm_diamond_version()` return static nul-terminated strings. Do not free them.

How to read the error detail. Pass a pointer to a `rm_diamond_error_detail` that you own, or null. The library writes it once and never reads it. Success clears the whole struct to zero.
`field` names the core argument (a nul-terminated string of at most 32 bytes). `reason` is the text of the core reason (at most 128 bytes). `code` is the same code as the return value.
`set` has the bits `RM_DIAMOND_DETAIL_EXPECTED` (1), `_FOUND` (2), `_INDEX` (4), `_EXPECTED_VALUE` (8) and `_FOUND_VALUE` (16). A value is valid only when its bit is set.
Use one struct for each call in progress. A null `detail` is allowed and never gives `null_pointer`.

Pointer rules and ownership:

- Each pointer argument except `detail` must be non-null, even for length 0. The first null parameter gives `null_pointer`.
- You own all memory. The library keeps no pointer after the call.
- A non-null pointer must be aligned and valid for its stated length during the call. The library cannot check this.
- Outputs are written only on code 0. An error leaves them unchanged.
- With std, a caught panic returns kind 4. No state is kept between calls, so calls on different threads are safe with separate outputs and detail structs.

## Number types

- `double` for `f64` and `float` for `f32`. `rm_diamond_complex` has `re` and `im` (two `double`). `rm_diamond_complex_f32` has two `float`.
- `rm_diamond_bounds` has `lower` and `upper` (two `double`); `rm_diamond_bounds_f32` has two `float`.
- Sizes and counts are `size_t`. A number of copies is `uint32_t`.
- Matrices are row-major complex arrays. A Choi matrix from `d_in` to `d_out` has index `i * d_out + a` (input first) and side length `d_in * d_out`, at most 16.
- `RM_DIAMOND_MAX_DIM` is 16. Each complex input has at most `RM_DIAMOND_MAX_ENTRIES` (256) entries.
- Kraus operators are consecutive row-major `d_out` by `d_in` blocks. Hermitian functions read the lower triangle and the real diagonal.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-diamond/blob/main/docs/validation-report.json) covers 23 functions of the Rust crate, for `f32` and `f64`.
It compares them with numpy `float64` values and records the worst difference in `eps*scale` units.
Here `eps` is `2^-52` for `f64` and `2^-23` for `f32`.
The largest worst difference is 9.549 for `f64` and 7.634 for `f32`.
The largest limit of a function is 128 for `f64` and 64 for `f32`.
These limits apply to the test cases only, and are not general error guarantees.
Each C result has the same bits as the Rust result in the tests.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-diamond/blob/main/CHANGELOG.md).

- **Unreleased:** C library `capi/` (static and shared library, no_std build, generated header `capi/include/ricemath_diamond.h`, 37 functions in f64 and f32, error codes that keep no state, error details owned by the caller). Build it from a checkout.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-diamond/issues).

## Technical notes

`tools/gen_capi.py` generates [ricemath_diamond.h](https://github.com/ricemath/ricemath-diamond/blob/main/capi/include/ricemath_diamond.h). Do not edit it by hand.
The gate builds a no_std static library for a microcontroller target with:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-diamond-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

This requires the target to be installed. Its own panic handler loops forever. Firmware must link only one Rust static library, which supplies that handler.
`rm_diamond_error_detail` has size 208; fields `code`, `set`, `expected`, `found`, `index`, `expected_value`, `found_value`, `field`, `reason` have offsets 0, 4, 8, 16, 24, 32, 40, 48, 80.
`code` is int32_t, `set` uint32_t; the three integer values are uint64_t, the real values double; `field[32]` and `reason[128]` are nul-terminated UTF-8 and are cut at a UTF-8 boundary.
`rm_diamond_complex` and `rm_diamond_bounds` have size 16 (offsets 0, 8); the f32 forms have size 8 (offsets 0, 4).
The core Rust crate forbids unsafe code; unsafe operations occur at the C boundary.
Physical assumptions and numerical tolerances are those of the [Rust API](https://github.com/ricemath/ricemath-diamond/blob/main/README.md#check-inputs-handle-errors-and-use-f32-f64-or-no_std).
Output slices need at least: `d` reals for eigenvalues; `d*d` complex entries for eigenvectors or `psd_sqrt`; `(d_in*d_out)^2` complex entries for `choi_from_kraus`; `d^4` for `choi_of_unitary`; `d_in^2` for `choi_output_trace`; `4^n` reals for `pauli_twirl`. Extra output entries remain unchanged.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Number types

The plain function uses `double`. The `_f32` form takes and returns `float`
(including float entries in arrays and structures). Use `_ratio` for real inputs
written as `rm_ratio { int64_t num; int64_t den; }`. A zero denominator is an error.
Use `_i64` for integer real inputs. An `int32_t` enters `_i64` without loss.
C silently converts `int64_t` to `double`, even above 2^53; these forms reject
an integer that double cannot represent exactly, including 2^53 + 1.
Ratios that reduce to such integers are also rejected. Other ratios round once.

All ratio forms in the current index are marked `rounded`: their result is
`double`, or the existing whole-number output for a count. There is no exact
ratio-result formula in the current index. Integer forms have the same output
type as ratio forms. The generator rejects an unsupported exact-result row
rather than silently giving a rounded result.

```c
double plain, ratio, integer;
float single;
rm_diamond_depolarizing_diamond(2, 0.0, 1.0, &plain, NULL);
rm_diamond_depolarizing_diamond_f32(2, 0.0f, 1.0f, &single, NULL);
rm_diamond_depolarizing_diamond_ratio(2, (rm_ratio){0, 1},
                                    (rm_ratio){1, 1}, &ratio, NULL);
rm_diamond_depolarizing_diamond_i64(2, 0, 1, &integer, NULL);
/* plain = 1.5, single = 1.5, ratio = 1.5, integer = 1.5 */
```

Real input lists use caller-owned arrays of ratios or integers. The library
converts at most 256 entries per list in stack storage and allocates nothing.
All pointer and error-detail rules of the plain functions apply. Outputs stay
unchanged on error. Complex inputs retain their present floating representation;
there is no C complex-ratio structure. Forms marked `-` in the shared index add
no new name. The existing Weyl Choi f32 export is retained for compatibility.

The following index forms have no matching C binding. This table names only
exceptions; it does not repeat the function reference.

| Function | Form | Reason |
| --- | --- | --- |
| `depolarizing_diamond_batch` | `_f32` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `depolarizing_diamond_batch` | `_ratio` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `depolarizing_diamond_batch` | `_i64` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `dephasing_diamond_batch` | `_f32` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `dephasing_diamond_batch` | `_ratio` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `dephasing_diamond_batch` | `_i64` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `depolarizing_discrimination_batch` | `_f32` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `depolarizing_discrimination_batch` | `_ratio` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `depolarizing_discrimination_batch` | `_i64` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `unitary_discrimination_qubit` | `_ratio` | The present binding takes complex structures; no exact complex layout exists. |
| `unitary_discrimination_qubit` | `_i64` | The present binding takes complex structures; no exact complex layout exists. |
| `helstrom_success` | `_ratio` | The present binding takes complex structures; no exact complex layout exists. |
| `helstrom_success` | `_i64` | The present binding takes complex structures; no exact complex layout exists. |
| `schatten_norm` | `_ratio` | The present binding takes complex structures; no exact complex layout exists. |
| `schatten_norm` | `_i64` | The present binding takes complex structures; no exact complex layout exists. |
