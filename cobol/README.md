# ricemath-diamond for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-diamond/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-diamond/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-diamond/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-diamond/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-diamond/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-diamond/blob/main/vb/README.md)

This library gives a number for how different two quantum processes (channels) are. A result of 0 means equal channels. A result of 2 means that a test can always tell them apart. It also gives the best chance to tell two channels apart, and it has tools for channel maths: Choi matrices, norms, eigenvalues, twirling and gate fidelity.

<!-- user-page -->

COBOL calls the C library of this project with `CALL STATIC`. The folder `cobol/copy` holds the copybook `RMDIAMOND.cpy` with the status codes, the limits and the error record.

## Install

You need Rust with `cargo` and GnuCOBOL 3 or later (`cobc`). These steps are for Linux.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-diamond
cd ricemath-diamond
cargo build --release -p ricemath-diamond-capi
```

2. Put `COPY RMDIAMOND.` in the `WORKING-STORAGE SECTION` of your program. Compile it with the copybook folder and the static library:

```sh
cobc -x -free -I cobol/copy -fstatic-call -o myprog myprog.cob \
  target/release/libricemath_diamond_capi.a -lm -ldl -lpthread
```

## Example

This program is the file `cobol/example/demo.cob`.

<!-- program of cobol/example/demo.cob -->
```cobol
      *> Distance of two Pauli channels of one qubit, then a call with a bad input.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEMO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMDIAMOND.
       01  P-LIST.
           05  P                      COMP-2 OCCURS 4.
       01  Q-LIST.
           05  Q                      COMP-2 OCCURS 4.
       01  N                          BINARY-C-LONG UNSIGNED.
       01  LEN                        BINARY-C-LONG UNSIGNED.
       01  DIST                       COMP-2.
       01  SHOWN                      PIC 9.999999.
       01  STATUS-CODE                BINARY-LONG.
       01  WEIGHT-P                   COMP-2.
       01  WEIGHT-Q                   COMP-2.
       PROCEDURE DIVISION.
       MAIN.
      *> Chances of the Pauli operations I, X, Y, Z of two noise models.
           MOVE 0.7 TO P(1) MOVE 0.1 TO P(2) MOVE 0.1 TO P(3)
           MOVE 0.1 TO P(4)
           MOVE 0.9 TO Q(1) MOVE 0.1 TO Q(2) MOVE 0.0 TO Q(3)
           MOVE 0.0 TO Q(4)
           MOVE 1 TO N
           MOVE 4 TO LEN
           CALL STATIC "rm_diamond_pauli_channel_diamond" USING
               BY VALUE N BY REFERENCE P(1) BY VALUE LEN
               BY REFERENCE Q(1) BY VALUE LEN BY REFERENCE DIST
               BY REFERENCE RM-DIAMOND-ERROR-DETAIL
               RETURNING STATUS-CODE
           IF STATUS-CODE NOT = RM-DIAMOND-OK
               DISPLAY "unexpected error"
               STOP RUN RETURNING 1
           END-IF
           COMPUTE SHOWN ROUNDED = DIST
           DISPLAY "distance: " SHOWN
      *> A dimension above 16 is rejected. The program goes on.
           MOVE 17 TO N
           MOVE 0.2 TO WEIGHT-P
           MOVE 0.5 TO WEIGHT-Q
           CALL STATIC "rm_diamond_depolarizing_diamond" USING
               BY VALUE N BY VALUE WEIGHT-P BY VALUE WEIGHT-Q
               BY REFERENCE DIST BY REFERENCE RM-DIAMOND-ERROR-DETAIL
               RETURNING STATUS-CODE
           INSPECT RM-DETAIL-FIELD REPLACING ALL X"00" BY SPACE
           INSPECT RM-DETAIL-REASON REPLACING ALL X"00" BY SPACE
           IF FUNCTION MOD(STATUS-CODE 256) = RM-DIAMOND-INVALID-INPUT
               DISPLAY "kind:     invalid_input"
           END-IF
           DISPLAY "argument: " FUNCTION TRIM(RM-DETAIL-FIELD)
           DISPLAY "reason:   " FUNCTION TRIM(RM-DETAIL-REASON)
           STOP RUN.
```

It prints:

<!-- expected output of cobol/example/demo.cob -->
```text
distance: 0.400000
kind:     invalid_input
argument: d
reason:   must be in 1 ..= MAX_DIM
```

To build and run it from the main folder:

```sh
cobc -x -free -I cobol/copy -fstatic-call -o demo cobol/example/demo.cob \
  target/release/libricemath_diamond_capi.a -lm -ldl -lpthread
./demo
```

## How to call a function

- Every function returns a status in `RETURNING`. `RM-DIAMOND-OK` (0) means success. An output is written only on success.
- A real number is `COMP-2`. A size is `BINARY-C-LONG UNSIGNED`. A count of uses (`copies`) is `BINARY-LONG UNSIGNED`. A complex number is two `COMP-2` numbers in a row, the real part first.
- Pass a size or a number with `BY VALUE`. Pass a list or an output with `BY REFERENCE`.
- A matrix goes row by row. Each input list is followed by its length. A complex length counts complex numbers.
- Dimensions are at most `RM-DIAMOND-MAX-DIM` (16).
- Each function also has a single precision form. Its name ends in `_f32` and it uses `COMP-1`.
- A function with a result of several numbers writes them into a table of `COMP-2`. Give the length of the table.
- The names in the lines below are the C names. Write them as COBOL data names of your program.

## How to read an error

A status other than 0 is an error. The program does not stop.

- The low byte of the status is the kind: `RM-DIAMOND-INVALID-INPUT` (a bad input), `RM-DIAMOND-NO-VALUE` (the calculation did not finish), `RM-DIAMOND-NULL-POINTER`, `RM-DIAMOND-PANIC` or `RM-DIAMOND-UNKNOWN-ERROR`. Use `FUNCTION MOD(STATUS-CODE 256)`.
- Pass `RM-DIAMOND-ERROR-DETAIL` as the last argument to learn more. `RM-DETAIL-FIELD` names the bad argument and `RM-DETAIL-REASON` says why. Both end with NUL bytes: change them to spaces with `INSPECT ... REPLACING ALL X"00" BY SPACE`.
- A callback error never crosses the call: the library turns each fault into a status.

## Eigenvalues and norms

### hermitian_eigenvalues

**In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"

```cobol
CALL STATIC "rm_diamond_hermitian_eigenvalues" USING
    BY VALUE D
    BY REFERENCE A
    BY VALUE A-LEN
    BY REFERENCE VALUES
    BY VALUE VALUES-LEN
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `a`: a Hermitian matrix, `d` by `d`.
- Result: `values`: `d` eigenvalues, smallest first, in the units of `a`.

### hermitian_eigen

**In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.

```cobol
CALL STATIC "rm_diamond_hermitian_eigen" USING
    BY VALUE D
    BY REFERENCE A
    BY VALUE A-LEN
    BY REFERENCE VALUES
    BY VALUE VALUES-LEN
    BY REFERENCE VECTORS
    BY VALUE VECTORS-LEN
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `a`: a Hermitian matrix, `d` by `d`.
- Result: `values`: `d` eigenvalues, smallest first. `vectors`: `d*d` numbers, row by row; column `k` goes with value `k`.

### psd_sqrt

**In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.

```cobol
CALL STATIC "rm_diamond_psd_sqrt" USING
    BY VALUE D
    BY REFERENCE A
    BY VALUE A-LEN
    BY REFERENCE OUT
    BY VALUE OUT-LEN
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `a`: a Hermitian matrix with no negative eigenvalue, `d` by `d`.
- Result: `out`: the root, `d*d` numbers.

### trace_norm

**In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.

```cobol
CALL STATIC "rm_diamond_trace_norm" USING
    BY VALUE D
    BY REFERENCE A
    BY VALUE A-LEN
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `a`: a Hermitian matrix, `d` by `d`.
- Result: `out`: the sum, zero or more.

### operator_norm

**In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.

```cobol
CALL STATIC "rm_diamond_operator_norm" USING
    BY VALUE D
    BY REFERENCE A
    BY VALUE A-LEN
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `a`: a Hermitian matrix, `d` by `d`.
- Result: `out`: the largest size, zero or more.

### helstrom_success

**In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.

```cobol
CALL STATIC "rm_diamond_helstrom_success" USING
    BY VALUE D
    BY VALUE PRIOR
    BY REFERENCE RHO
    BY VALUE RHO-LEN
    BY REFERENCE SIGMA
    BY VALUE SIGMA-LEN
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `prior`: 0 to 1. `rho`, `sigma`: two states, `d` by `d`.
- Result: `out`: a probability, 0 to 1.

## Choi matrices

### choi_from_kraus

**In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.

```cobol
CALL STATIC "rm_diamond_choi_from_kraus" USING
    BY VALUE D-IN
    BY VALUE D-OUT
    BY REFERENCE KRAUS
    BY VALUE KRAUS-LEN
    BY REFERENCE OUT
    BY VALUE OUT-LEN
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `kraus`: matrices of `d_out` rows and `d_in` columns, one after the other.
- Result: `out`: the Choi matrix, `(d_in*d_out)**2` numbers.

### choi_of_unitary

**In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.

```cobol
CALL STATIC "rm_diamond_choi_of_unitary" USING
    BY VALUE D
    BY REFERENCE U
    BY VALUE U-LEN
    BY REFERENCE OUT
    BY VALUE OUT-LEN
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `u`: a unitary, `d` by `d`.
- Result: `out`: the Choi matrix, `d**4` numbers.

### choi_output_trace

**In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.

```cobol
CALL STATIC "rm_diamond_choi_output_trace" USING
    BY VALUE D-IN
    BY VALUE D-OUT
    BY REFERENCE J
    BY VALUE J-LEN
    BY REFERENCE OUT
    BY VALUE OUT-LEN
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `j`: a Choi matrix.
- Result: `out`: `d_in*d_in` numbers.

## Bounds on the diamond norm

### diamond_bounds

**In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.

```cobol
CALL STATIC "rm_diamond_diamond_bounds" USING
    BY VALUE D-IN
    BY VALUE D-OUT
    BY REFERENCE J
    BY VALUE J-LEN
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `j`: the Choi matrix of the map.
- Result: `out`: a `type(rm_diamond_bounds)` with `lower` and `upper`.

### diamond_distance_bounds

**In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.

```cobol
CALL STATIC "rm_diamond_diamond_distance_bounds" USING
    BY VALUE D-IN
    BY VALUE D-OUT
    BY REFERENCE J1
    BY VALUE J1-LEN
    BY REFERENCE J2
    BY VALUE J2-LEN
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `j1`, `j2`: two Choi matrices.
- Result: `out`: `lower` and `upper`, from 0 to 2 for two channels.

### diamond_lower_at

**In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.

```cobol
CALL STATIC "rm_diamond_diamond_lower_at" USING
    BY VALUE D-IN
    BY VALUE D-OUT
    BY REFERENCE J
    BY VALUE J-LEN
    BY REFERENCE SIGMA
    BY VALUE SIGMA-LEN
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `j`: the Choi matrix of a difference of channels. `sigma`: a state, `d_in` by `d_in`.
- Result: `out`: a lower limit.

### diamond_lower_product

**In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.

```cobol
CALL STATIC "rm_diamond_diamond_lower_product" USING
    BY VALUE D-IN
    BY VALUE D-OUT
    BY REFERENCE J
    BY VALUE J-LEN
    BY REFERENCE KET
    BY VALUE KET-LEN
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `j`: the Choi matrix of a difference of channels. `ket`: a list of amplitudes.
- Result: `out`: a lower limit.

## Exact distances

### unitary_diamond_from_phases

**In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.

```cobol
CALL STATIC "rm_diamond_unitary_diamond_from_phases" USING
    BY REFERENCE PHASES
    BY VALUE PHASES-LEN
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `phases`: angles in radians, 1 to 16 of them.
- Result: `out`: a distance, 0 to 2.

### unitary_diamond_qubit

**In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.

```cobol
CALL STATIC "rm_diamond_unitary_diamond_qubit" USING
    BY REFERENCE U
    BY VALUE U-LEN
    BY REFERENCE V
    BY VALUE V-LEN
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `u`, `v`: two unitaries, 2 by 2.
- Result: `out`: a distance, 0 to 2.

### pauli_diagonal_diamond

**In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.

```cobol
CALL STATIC "rm_diamond_pauli_diagonal_diamond" USING
    BY VALUE N
    BY REFERENCE C
    BY VALUE C-LEN
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `n`: number of qubits. `c`: `4**n` weights.
- Result: `out`: the diamond norm.

### pauli_channel_diamond

**In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.

```cobol
CALL STATIC "rm_diamond_pauli_channel_diamond" USING
    BY VALUE N
    BY REFERENCE P
    BY VALUE P-LEN
    BY REFERENCE Q
    BY VALUE Q-LEN
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `n`: number of qubits. `p`, `q`: `4**n` probabilities each.
- Result: `out`: a distance, 0 to 2.

### qubit_ptm_diamond

**In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.

```cobol
CALL STATIC "rm_diamond_qubit_ptm_diamond" USING
    BY REFERENCE A
    BY VALUE A-LEN
    BY REFERENCE B
    BY VALUE B-LEN
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `a`, `b`: three diagonal numbers each.
- Result: `out`: a distance, 0 to 2.

### depolarizing_diamond

**In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.

```cobol
CALL STATIC "rm_diamond_depolarizing_diamond" USING
    BY VALUE D
    BY VALUE P
    BY VALUE Q
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `d`: the dimension. `p`, `q`: the two weights.
- Result: `out`: a distance, 0 to 2.

## Telling two channels apart

### unitary_discrimination_from_phases

**In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.

```cobol
CALL STATIC "rm_diamond_unitary_discrimination_from_phases" USING
    BY VALUE PRIOR
    BY REFERENCE PHASES
    BY VALUE PHASES-LEN
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `prior`: 0 to 1. `phases`: angles in radians.
- Result: `out`: a probability, 0 to 1.

### unitary_discrimination_qubit

**In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.

```cobol
CALL STATIC "rm_diamond_unitary_discrimination_qubit" USING
    BY VALUE PRIOR
    BY REFERENCE U
    BY VALUE U-LEN
    BY REFERENCE V
    BY VALUE V-LEN
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `prior`: 0 to 1. `u`, `v`: two unitaries, 2 by 2.
- Result: `out`: a probability, 0 to 1.

## Twirling and gate fidelity

### pauli_twirl

**In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.

```cobol
CALL STATIC "rm_diamond_pauli_twirl" USING
    BY VALUE N
    BY REFERENCE J
    BY VALUE J-LEN
    BY REFERENCE OUT
    BY VALUE OUT-LEN
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

- Inputs: `n`: number of qubits. `j`: a Choi matrix.
- Result: `out`: `4**n` probabilities.

### average_gate_fidelity

**In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.

```cobol
CALL STATIC "rm_diamond_average_gate_fidelity" USING
    BY VALUE D
    BY REFERENCE J
    BY VALUE J-LEN
    BY REFERENCE OUT
    BY REFERENCE RM-DIAMOND-ERROR-DETAIL
    RETURNING STATUS-CODE
```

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

- Unreleased: first COBOL page. The folder `cobol/` has a copybook, two tests and one example.

## Source

The source folder is https://github.com/ricemath/ricemath-diamond/tree/main/cobol .

## Technical notes

The tests run in `tools/gate.sh`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## C number forms

The forms of this language come with its own task. These C exports are excluded:

`rm_diamond_pauli_diagonal_diamond_ratio`, `rm_diamond_pauli_diagonal_diamond_i64`, `rm_diamond_pauli_channel_diamond_ratio`, `rm_diamond_pauli_channel_diamond_i64`, `rm_diamond_qubit_ptm_diamond_ratio`, `rm_diamond_qubit_ptm_diamond_i64`, `rm_diamond_depolarizing_diamond_ratio`, `rm_diamond_depolarizing_diamond_i64`, `rm_diamond_unitary_diamond_from_phases_ratio`, `rm_diamond_unitary_diamond_from_phases_i64`, `rm_diamond_unitary_discrimination_from_phases_ratio`, `rm_diamond_unitary_discrimination_from_phases_i64`, `rm_diamond_weyl_channel_diamond_ratio`, `rm_diamond_weyl_channel_diamond_i64`, `rm_diamond_dephasing_diamond_ratio`, `rm_diamond_dephasing_diamond_i64`, `rm_diamond_unitary_diamond_copies_from_phases_ratio`, `rm_diamond_unitary_diamond_copies_from_phases_i64`, `rm_diamond_unitary_discrimination_copies_from_phases_ratio`, `rm_diamond_unitary_discrimination_copies_from_phases_i64`, `rm_diamond_copies_for_perfect_discrimination_ratio`, `rm_diamond_copies_for_perfect_discrimination_i64`, `rm_diamond_pauli_channel_discrimination_ratio`, `rm_diamond_pauli_channel_discrimination_i64`, `rm_diamond_depolarizing_discrimination_ratio`, `rm_diamond_depolarizing_discrimination_i64`, `rm_diamond_qubit_ptm_discrimination_ratio`, `rm_diamond_qubit_ptm_discrimination_i64`.
