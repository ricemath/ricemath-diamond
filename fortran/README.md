# ricemath-diamond for Fortran

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-diamond/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-diamond/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)
>>>>>>> 737b90cabf639381d794df8c54bc399666b52b49

This library gives a number for how different two quantum processes (channels) are. A result of 0 means equal channels. A result of 2 means that a test can always tell them apart. It also gives the best chance to guess which of two channels you hold.

The Fortran module `ricemath_diamond` calls the C library of this project.

## Install

You need Rust with `cargo`, a Fortran compiler (`gfortran`) and `fpm`, the Fortran package manager. These steps are for Linux.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-diamond
cd ricemath-diamond
cargo build --release -p ricemath-diamond-capi
```

2. In the `fpm.toml` of your project, name the folder `fortran`:

```toml
[dependencies]
ricemath_diamond = { path = "/path/to/ricemath-diamond/fortran" }
```

3. Run your program. Tell `fpm` where the C library is:

```sh
export LD_LIBRARY_PATH=/path/to/ricemath-diamond/target/release
fpm run --link-flag "-L/path/to/ricemath-diamond/target/release"
```

## Example

This program is the file `fortran/example/demo.f90`.

<!-- program of fortran/example/demo.f90 -->
```fortran
program demo
  use, intrinsic :: iso_c_binding
  use ricemath_diamond
  implicit none
  real(c_double) :: p(4), q(4), distance
  integer(c_int32_t) :: status
  type(rm_diamond_error_detail) :: detail

  ! Chances of the Pauli operations I, X, Y, Z of two noise models of one qubit.
  p = [0.7_c_double, 0.1_c_double, 0.1_c_double, 0.1_c_double]
  q = [0.9_c_double, 0.1_c_double, 0.0_c_double, 0.0_c_double]

  status = rm_diamond_pauli_channel_diamond(1_c_size_t, p, size(p, kind=c_size_t), &
                                            q, size(q, kind=c_size_t), distance, detail)
  if (status /= RM_DIAMOND_OK) error stop 'unexpected error'
  print '(a, f8.6)', 'distance: ', distance

  ! A dimension above 16 is rejected. The program goes on.
  status = rm_diamond_depolarizing_diamond(17_c_size_t, 0.2_c_double, 0.5_c_double, &
                                           distance, detail)
  print '(a, a)', 'kind:     ', rm_diamond_kind_text(status)
  print '(a, a)', 'argument: ', rm_diamond_text(detail%field)
  print '(a, a)', 'reason:   ', rm_diamond_text(detail%reason)
end program demo
```

It prints:

<!-- expected output of fortran/example/demo.f90 -->
```text
distance: 0.400000
kind:     invalid_input
argument: d
reason:   must be in 1 ..= MAX_DIM
```

To run it from the folder `fortran`:

```sh
export LD_LIBRARY_PATH=$PWD/../target/release
fpm run --example demo --link-flag "-L$PWD/../target/release"
```

## How to call a function

- Every function returns a status. `RM_DIAMOND_OK` (0) means success. An output is written only on success.
- Real numbers are `real(c_double)`. Complex numbers are `complex(c_double_complex)`. Sizes are `integer(c_size_t)`.
- A matrix goes row by row. Fortran stores column by column, so pass `transpose(m)` for a matrix `m`. Turn a matrix result around in the same way.
- Each input list is followed by its length, such as `size(p, kind=c_size_t)`. A complex length counts complex numbers.
- Dimensions are at most `RM_DIAMOND_MAX_DIM` (16).
- Each function also has a single precision form. Its name ends in `_f32` and it uses `c_float` and `c_float_complex`.

## How to read an error

A status other than 0 is an error. The program does not stop.

- `rm_diamond_error_kind(status)` gives the kind: `RM_DIAMOND_INVALID_INPUT` (a bad input), `RM_DIAMOND_NO_VALUE` (the calculation did not finish), `RM_DIAMOND_NULL_POINTER`, `RM_DIAMOND_PANIC` or `RM_DIAMOND_UNKNOWN_ERROR`.
- `rm_diamond_kind_text(status)` gives the kind as words.
- Pass a `type(rm_diamond_error_detail)` as the last argument to learn more. `rm_diamond_text(detail%field)` names the bad argument and `rm_diamond_text(detail%reason)` says why. You can leave this argument out.

`rm_diamond_version_text()` gives the version of the C library.

## Eigenvalues and norms

### hermitian_eigenvalues

**In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"

`status = rm_diamond_hermitian_eigenvalues(d, a, a_len, values, values_len, detail)`

- Inputs: `a`: a Hermitian matrix, `d` by `d`.
- Result: `values`: `d` eigenvalues, smallest first, in the units of `a`.

### hermitian_eigen

**In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.

`status = rm_diamond_hermitian_eigen(d, a, a_len, values, values_len, vectors, vectors_len, detail)`

- Inputs: `a`: a Hermitian matrix, `d` by `d`.
- Result: `values`: `d` eigenvalues, smallest first. `vectors`: `d*d` numbers, row by row; column `k` goes with value `k`.

### psd_sqrt

**In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.

`status = rm_diamond_psd_sqrt(d, a, a_len, out, out_len, detail)`

- Inputs: `a`: a Hermitian matrix with no negative eigenvalue, `d` by `d`.
- Result: `out`: the root, `d*d` numbers.

### trace_norm

**In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.

`status = rm_diamond_trace_norm(d, a, a_len, out, detail)`

- Inputs: `a`: a Hermitian matrix, `d` by `d`.
- Result: `out`: the sum, zero or more.

### operator_norm

**In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.

`status = rm_diamond_operator_norm(d, a, a_len, out, detail)`

- Inputs: `a`: a Hermitian matrix, `d` by `d`.
- Result: `out`: the largest size, zero or more.

### helstrom_success

**In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.

`status = rm_diamond_helstrom_success(d, prior, rho, rho_len, sigma, sigma_len, out, detail)`

- Inputs: `prior`: 0 to 1. `rho`, `sigma`: two states, `d` by `d`.
- Result: `out`: a probability, 0 to 1.

## Choi matrices

### choi_from_kraus

**In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.

`status = rm_diamond_choi_from_kraus(d_in, d_out, kraus, kraus_len, out, out_len, detail)`

- Inputs: `kraus`: matrices of `d_out` rows and `d_in` columns, one after the other.
- Result: `out`: the Choi matrix, `(d_in*d_out)**2` numbers.

### choi_of_unitary

**In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.

`status = rm_diamond_choi_of_unitary(d, u, u_len, out, out_len, detail)`

- Inputs: `u`: a unitary, `d` by `d`.
- Result: `out`: the Choi matrix, `d**4` numbers.

### choi_output_trace

**In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.

`status = rm_diamond_choi_output_trace(d_in, d_out, j, j_len, out, out_len, detail)`

- Inputs: `j`: a Choi matrix.
- Result: `out`: `d_in*d_in` numbers.

## Bounds on the diamond norm

### diamond_bounds

**In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.

`status = rm_diamond_diamond_bounds(d_in, d_out, j, j_len, out, detail)`

- Inputs: `j`: the Choi matrix of the map.
- Result: `out`: a `type(rm_diamond_bounds)` with `lower` and `upper`.

### diamond_distance_bounds

**In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.

`status = rm_diamond_diamond_distance_bounds(d_in, d_out, j1, j1_len, j2, j2_len, out, detail)`

- Inputs: `j1`, `j2`: two Choi matrices.
- Result: `out`: `lower` and `upper`, from 0 to 2 for two channels.

### diamond_lower_at

**In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.

`status = rm_diamond_diamond_lower_at(d_in, d_out, j, j_len, sigma, sigma_len, out, detail)`

- Inputs: `j`: the Choi matrix of a difference of channels. `sigma`: a state, `d_in` by `d_in`.
- Result: `out`: a lower limit.

### diamond_lower_product

**In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.

`status = rm_diamond_diamond_lower_product(d_in, d_out, j, j_len, ket, ket_len, out, detail)`

- Inputs: `j`: the Choi matrix of a difference of channels. `ket`: a list of amplitudes.
- Result: `out`: a lower limit.

## Exact distances

### unitary_diamond_from_phases

**In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.

`status = rm_diamond_unitary_diamond_from_phases(phases, phases_len, out, detail)`

- Inputs: `phases`: angles in radians, 1 to 16 of them.
- Result: `out`: a distance, 0 to 2.

### unitary_diamond_qubit

**In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.

`status = rm_diamond_unitary_diamond_qubit(u, u_len, v, v_len, out, detail)`

- Inputs: `u`, `v`: two unitaries, 2 by 2.
- Result: `out`: a distance, 0 to 2.

### pauli_diagonal_diamond

**In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.

`status = rm_diamond_pauli_diagonal_diamond(n, c, c_len, out, detail)`

- Inputs: `n`: number of qubits. `c`: `4**n` weights.
- Result: `out`: the diamond norm.

### pauli_channel_diamond

**In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.

`status = rm_diamond_pauli_channel_diamond(n, p, p_len, q, q_len, out, detail)`

- Inputs: `n`: number of qubits. `p`, `q`: `4**n` probabilities each.
- Result: `out`: a distance, 0 to 2.

### qubit_ptm_diamond

**In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.

`status = rm_diamond_qubit_ptm_diamond(a, a_len, b, b_len, out, detail)`

- Inputs: `a`, `b`: three diagonal numbers each.
- Result: `out`: a distance, 0 to 2.

### depolarizing_diamond

**In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.

`status = rm_diamond_depolarizing_diamond(d, p, q, out, detail)`

- Inputs: `d`: the dimension. `p`, `q`: the two weights.
- Result: `out`: a distance, 0 to 2.

## Telling two channels apart

### unitary_discrimination_from_phases

**In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.

`status = rm_diamond_unitary_discrimination_from_phases(prior, phases, phases_len, out, detail)`

- Inputs: `prior`: 0 to 1. `phases`: angles in radians.
- Result: `out`: a probability, 0 to 1.

### unitary_discrimination_qubit

**In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.

`status = rm_diamond_unitary_discrimination_qubit(prior, u, u_len, v, v_len, out, detail)`

- Inputs: `prior`: 0 to 1. `u`, `v`: two unitaries, 2 by 2.
- Result: `out`: a probability, 0 to 1.

## Twirling and gate fidelity

### pauli_twirl

**In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.

`status = rm_diamond_pauli_twirl(n, j, j_len, out, out_len, detail)`

- Inputs: `n`: number of qubits. `j`: a Choi matrix.
- Result: `out`: `4**n` probabilities.

### average_gate_fidelity

**In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.

`status = rm_diamond_average_gate_fidelity(d, j, j_len, out, detail)`

- Inputs: `d`: the dimension. `j`: a Choi matrix.
- Result: `out`: a number from 0 to 1.

## More functions

| Function | Inputs | Result |
| --- | --- | --- |
| `rm_diamond_schatten_norm(d, a, a_len, p, out)` | a matrix and the order `p` | the Schatten norm of order `p` |
| `rm_diamond_state_fidelity(d, rho, rho_len, sigma, sigma_len, out)` | two states | how alike they are, 0 to 1 |
| `rm_diamond_weyl_channel_diamond(d, p, p_len, q, q_len, out)` | `d*d` probabilities for each of two Weyl channels | a distance, 0 to 2 |
| `rm_diamond_weyl_channel_choi(d, p, p_len, out, out_len)` | `d*d` probabilities | the Choi matrix, `d**4` numbers |
| `rm_diamond_dephasing_diamond(d, p, q, out)` | two dephasing weights | a distance, 0 to 2 |
| `rm_diamond_pauli_transfer_matrix(n, j, j_len, out, out_len)` | a Choi matrix of `n` qubits | the real transfer matrix, `16**n` numbers |
| `rm_diamond_process_fidelity(d, j, j_len, out)` | a Choi matrix | a number from 0 to 1 |
| `rm_diamond_unitarity(n, j, j_len, out)` | a Choi matrix of `n` qubits | how free of noise the channel is |
| `rm_diamond_unitary_diamond_copies_from_phases(phases, phases_len, copies, out)` | angles in radians and a number of uses | a distance, 0 to 2 |
| `rm_diamond_unitary_discrimination_copies_from_phases(prior, phases, phases_len, copies, out)` | a first guess, angles and a number of uses | a probability |
| `rm_diamond_copies_for_perfect_discrimination(phases, phases_len, out)` | angles in radians | the number of uses that always tells the two gates apart |
| `rm_diamond_pauli_channel_discrimination(prior, n, p, p_len, q, q_len, out)` | a first guess and two Pauli channels | a probability |
| `rm_diamond_depolarizing_discrimination(prior, d, p, q, out)` | a first guess and two weights | a probability |
| `rm_diamond_qubit_ptm_discrimination(prior, a, a_len, b, b_len, out)` | a first guess and two sets of three numbers | a probability |

## Release notes

- Unreleased: first Fortran module. Build it from a checkout of the source.

## Source

The source folder is https://github.com/ricemath/ricemath-diamond/tree/main/fortran .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
