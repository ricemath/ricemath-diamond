# C library

`capi/` is a thin C layer over the Rust crate, with no formula of its own.
Each result is the Rust function's result, with the same bits for each float.
It uses stack arrays, no allocation and no state. It is not published.

## Build and link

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

The gate builds a no_std static library for a microcontroller target with:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-diamond-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

This requires the target to be installed. Its own panic handler loops forever.
Firmware must link only one Rust static library, which supplies that handler.

## Names, arguments and storage

`rm_diamond_<function>` uses `double` (f64); append `_f32` for `float` (f32).
A Rust slice becomes a pointer followed by its `size_t` length, counted in entries,
not bytes. All fallible functions return `int32_t` and end with optional `detail`.
Scalar and bounds results use an output pointer; slice outputs also take a length.
The generated header gives the complete parameter lists for the functions below.

| Struct | Fields and layout |
|---|---|
| `rm_diamond_complex`, `_f32` | `re`, `im`: two doubles (size 16, offsets 0, 8), or floats (size 8, offsets 0, 4). |
| `rm_diamond_bounds`, `_f32` | `lower`, `upper`: two doubles (size 16, offsets 0, 8), or floats (size 8, offsets 0, 4). |
| `rm_diamond_error_detail` | Caller-owned error code, numeric presence bits and values, field and reason; layout below. |

Matrices are row-major complex arrays. A Choi matrix from `d_in` to `d_out`
has index `i d_out + a` (input first) and side length `d_in*d_out <= 16`.
Dimensions are at most `RM_DIAMOND_MAX_DIM = 16`; each complex input has at most
`RM_DIAMOND_MAX_ENTRIES = 256` entries. Kraus operators are consecutive row-major
`d_out` by `d_in` blocks. Input lengths must match the core function's requirements.
Hermitian functions read the lower triangle and real diagonal after validation.
Physical assumptions and numerical tolerances are those of the [Rust API](../README.md#check-inputs-handle-errors-and-use-f32-f64-or-no_std).

Output slices need at least: `d` reals for eigenvalues; `d*d` complex entries for
eigenvectors or `psd_sqrt`; `(d_in*d_out)^2` complex entries for `choi_from_kraus`;
`d^4` for `choi_of_unitary`; `d_in^2` for `choi_output_trace`; `4^n` reals for
`pauli_twirl`. Extra output entries remain unchanged.

| Core module | Functions and results (each has f64 and f32 forms) |
|---|---|
| `pauli` | `pauli_diagonal_diamond`: norm; `pauli_channel_diamond`, `qubit_ptm_diamond`, `depolarizing_diamond`: distance. |
| `pauli` (more) | `weyl_channel_diamond`, `dephasing_diamond`: distance; `weyl_channel_choi`: Choi matrix of a Weyl channel (`d^4` complex entries). |
| `norms` (more) | `schatten_norm`: Schatten p-norm of a Hermitian matrix; `state_fidelity`: fidelity of two states. |
| `unitary` | `unitary_diamond_from_phases`, `unitary_diamond_qubit`: distance. |
| `discrim` | `unitary_discrimination_from_phases`, `unitary_discrimination_qubit`: success probability. |
| `eigen` | `hermitian_eigenvalues`: ascending eigenvalues; `hermitian_eigen`: eigenvalues and column eigenvectors; `psd_sqrt`: matrix square root. |
| `norms` | `trace_norm`: sum of absolute eigenvalues; `operator_norm`: largest absolute eigenvalue; `helstrom_success`: success probability. |
| `choi` | `choi_from_kraus`, `choi_of_unitary`: Choi matrix; `choi_output_trace`: partial trace over output. |
| `bounds` | `diamond_bounds`: norm bounds; `diamond_distance_bounds`: distance bounds. |
| `witness` | `diamond_lower_at`: lower bound at a reference state; `diamond_lower_product`: lower bound at a product input. |
| `twirl` | `pauli_twirl`: Pauli probabilities; `average_gate_fidelity`: fidelity against identity. |

These are 28 free functions. `Complex` methods are left out: C callers can
construct and manipulate the two-field structs directly without method wrappers.

## Errors and call rules

Code 0 means success. For a named parameter, the code is
`kind + 256 * (position + 1)`, with zero-based C parameter position;
otherwise it is the kind alone. For example, `depolarizing_diamond` with `d = 17`
returns 257: kind 1, position 0. `rm_diamond_error_kind(code)` extracts `code & 255`;
when `code >= 256`, `code / 256 - 1` gives the position.

| Kind | `rm_diamond_error_kind_name` text | Meaning |
|---|---|---|
| 0 | `ok` | Success. |
| 1 | `invalid_input` | Invalid core input or conversion limit. |
| 2 | `no_value` | Eigen decomposition did not converge. |
| 3 | `null_pointer` | Required pointer is null. |
| 4 | `panic` | Internal panic caught with std enabled. |
| 5 | `unknown_error` | Unrecognized core error. |

Unrecognized kinds have name `unknown`. The name function accepts an encoded code
and looks up its kind (769 gives `invalid_input`). It and `rm_diamond_version()`
return static nul-terminated strings that must not be freed.
Lookup uses the C parameter with the same name as the core error; no other mapping.

| Core error name | C parameter lookup |
|---|---|
| Same name as a C parameter | That parameter's zero-based position. |
| No matching C parameter | Kind alone; no parameter position. |

`rm_diamond_error_detail` has size 208; fields `code`, `set`, `expected`, `found`,
`index`, `expected_value`, `found_value`, `field`, `reason` have offsets
0, 4, 8, 16, 24, 32, 40, 48, 80 respectively (both float APIs).
`code` is int32_t, `set` uint32_t; the three integer values are uint64_t,
the real values double; `field[32]` and `reason[128]` are nul-terminated UTF-8.
`RM_DIAMOND_DETAIL_EXPECTED`, `_FOUND`, `_INDEX`, `_EXPECTED_VALUE`, `_FOUND_VALUE`
are `set` bits 1, 2, 4, 8, 16. No present error sets one; absent numeric values are 0.
`field` names the core argument; the code gives the C argument. The core `reason`
crosses only in the caller's struct. Text is truncated at a UTF-8 boundary.
A null `detail` is allowed and never gives `null_pointer`. Use one struct for each
call in progress, with no overlap with another argument. The library writes it
once and never reads it; success clears the whole struct to zero.

Each pointer argument except `detail` must be non-null, even for length 0;
the first null parameter wins, before conversions or the core call.
Non-null pointers must be aligned and valid for their stated lengths throughout
the call; output storage must be writable. Invalid non-null pointers cannot be
validated by the library. Outputs are written only on code 0; errors preserve them
(`detail` is written on success and failure). With std, a caught panic returns
kind 4; the no_std panic handler loops. No state is stored between calls: separate
outputs and detail structs allow calls to run at the same time on any thread.
The core Rust crate forbids unsafe code; unsafe operations occur at the C boundary.

## Example

The complete C99 program is [capi/examples/example.c](../capi/examples/example.c).
Use its path in place of `prog.c` in the commands above. The gate compiles it with
both libraries and compares each output with this block:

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

## Additional transfer and discrimination functions

The following exports also have `_f32` twins; names omit the `rm_diamond_` prefix.

- `pauli_transfer_matrix`: `n:size j:in_complex j_len:size out:out_real out_len:size`.
- `process_fidelity`: `d:size j:in_complex j_len:size out:out_real`.
- `unitarity`: `n:size j:in_complex j_len:size out:out_real`.
- `unitary_diamond_copies_from_phases`: `phases:in_real phases_len:size copies:u32 out:out_real`.
- `unitary_discrimination_copies_from_phases`: `prior:real phases:in_real phases_len:size copies:u32 out:out_real`.
- `copies_for_perfect_discrimination`: `phases:in_real phases_len:size out:out_u32`.
- `pauli_channel_discrimination`: `prior:real n:size p:in_real p_len:size q:in_real q_len:size out:out_real`.
- `depolarizing_discrimination`: `prior:real d:size p:real q:real out:out_real`.
- `qubit_ptm_discrimination`: `prior:real a:in_real a_len:size b:in_real b_len:size out:out_real`.

Here `u32` is `uint32_t`, and `out_u32` is a pointer to one `uint32_t`.
Every function ends with the optional error detail pointer described above.
