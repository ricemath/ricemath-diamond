# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-diamond-wasm`, not published) builds a WebAssembly module with a
plain C ABI. It has no import and no wasm-bindgen. It calls the core functions of the root crate directly and
reuses the error codes and the detail record of the C library (`capi/`, see `c-api.md`).

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Module `wasm/`: numbered call exports for 37 functions, this document | written |
| 2 | JavaScript wrapper | not written |
| 3 | Gate step: types check and fixture replay | not written |
| 4 | Document and example | not written |

## Module ABI

All numbers are 32-bit. An address is an offset in the linear memory of the module.

Exports:

| Export | Meaning |
| --- | --- |
| `rm_diamond_wasm_args(count) -> u32` | Sets the argument list to `count` f64 values (zero filled) and returns its address; 0 when `count` is above 16777216. |
| `rm_diamond_wasm_call(function) -> i32` | Calls function number `function` in f64; returns the status. |
| `rm_diamond_wasm_call_f32(function) -> i32` | The same, with each float argument rounded to f32 and the core called in f32. Counts are not rounded. Results are widened to f64. |
| `rm_diamond_wasm_result_ptr() -> u32`, `rm_diamond_wasm_result_len() -> u32` | Address and length (in f64 values) of the result list of the last call. |
| `rm_diamond_wasm_error_ptr() -> u32` | Address of the detail record of the last call. |
| `rm_diamond_wasm_function_count() -> u32` | 37. |
| `rm_diamond_wasm_function_name(function) -> u32` | Address of the nul-terminated name; 0 for an unknown number. |
| `rm_diamond_wasm_status_name(status) -> u32` | Address of the nul-terminated name of a status kind. |
| `rm_diamond_wasm_version() -> u32` | Address of the nul-terminated crate version. |

Call order: `args(count)`, write the values at the address, `call(function)` or `call_f32(function)`, read the status,
then read `result_len` f64 values at `result_ptr`. Read the memory again after each call: it can grow. The result list
and the detail record stay valid until the next `args` or call. The state is per thread (one thread in WebAssembly).

Status: 0 for success. A core error gives the C code of the C library: the kind (1 invalid input, 2 no value) plus
256 times the 1-based position of the named argument in the argument names of the table below (the kind alone when
the name is not there). 100 (`bad_call`) is a wrong argument count, an unknown function number, a count that is not
an integer from 0 to 16777216, or more than 16777216 values. After a non-zero status the result list is empty.

Record layout: the detail record is `RmDiamondErrorDetail` of the C library (`repr(C)`; fields `code`, `set`, `expected`,
`found`, `index`, `expected_value`, `found_value`, `field[32]`, `reason[128]`). After status 100 only `code` is set.
An integer wider than 53 bits travels as its bit pattern in an f64 slot (`f64::from_bits`); the wrapper gives a
`BigInt` for it. No function of part 1 needs one.

Argument list: the scalars come first, in the order of the core function; a count is an integer-valued f64. Then
the slices: a slice that is followed by another slice has a length prefix (a count of entries) before it, and the last
slice is the rest of the list. A complex entry is two f64 values (re, im); a matrix is row-major. A slice of the
result is written in the same way. In the table, `[x]` is a real slice, `[z]` a complex slice, and `n:` a length
prefix.

| No | Function | Argument list | Result list |
| --- | --- | --- | --- |
| 0 | `pauli_diagonal_diamond` | n, [c] | value |
| 1 | `pauli_channel_diamond` | n, n:[p], [q] | value |
| 2 | `qubit_ptm_diamond` | n:[a], [b] | value |
| 3 | `depolarizing_diamond` | d, p, q | value |
| 4 | `unitary_diamond_from_phases` | [phases] | value |
| 5 | `unitary_diamond_qubit` | n:[z u], [z v] | value |
| 6 | `unitary_discrimination_from_phases` | prior, [phases] | value |
| 7 | `unitary_discrimination_qubit` | prior, n:[z u], [z v] | value |
| 8 | `hermitian_eigenvalues` | d, [z a] | d values |
| 9 | `hermitian_eigen` | d, [z a] | d values, then d*d complex vectors |
| 10 | `psd_sqrt` | d, [z a] | d*d complex |
| 11 | `trace_norm` | d, [z a] | value |
| 12 | `operator_norm` | d, [z a] | value |
| 13 | `helstrom_success` | d, prior, n:[z rho], [z sigma] | value |
| 14 | `choi_from_kraus` | d_in, d_out, [z kraus] | (d_in d_out)^2 complex |
| 15 | `choi_of_unitary` | d, [z u] | d^4 complex |
| 16 | `choi_output_trace` | d_in, d_out, [z j] | d_in^2 complex |
| 17 | `diamond_bounds` | d_in, d_out, [z j] | lower, upper |
| 18 | `diamond_distance_bounds` | d_in, d_out, n:[z j1], [z j2] | lower, upper |
| 19 | `diamond_lower_at` | d_in, d_out, n:[z j], [z sigma] | value |
| 20 | `diamond_lower_product` | d_in, d_out, n:[z j], [z ket] | value |
| 21 | `pauli_twirl` | n, [z j] | 4^n values |
| 22 | `average_gate_fidelity` | d, [z j] | value |
| 23 | `schatten_norm` | d, p, [z a] | value |
| 24 | `state_fidelity` | d, n:[z rho], [z sigma] | value |
| 25 | `weyl_channel_diamond` | d, n:[p], [q] | value |
| 26 | `dephasing_diamond` | d, p, q | value |
| 27 | `weyl_channel_choi` | d, [p] | d^4 complex |
| 28 | `pauli_transfer_matrix` | n, [z j] | 16^n values |
| 29 | `process_fidelity` | d, [z j] | value |
| 30 | `unitarity` | n, [z j] | value |
| 31 | `unitary_diamond_copies_from_phases` | copies, [phases] | value |
| 32 | `unitary_discrimination_copies_from_phases` | prior, copies, [phases] | value |
| 33 | `copies_for_perfect_discrimination` | [phases] | the count as one f64 |
| 34 | `pauli_channel_discrimination` | prior, n, n:[p], [q] | value |
| 35 | `depolarizing_discrimination` | prior, d, p, q | value |
| 36 | `qubit_ptm_discrimination` | prior, n:[a], [b] | value |

The names of the arguments in an error code are the core parameter names in this order, scalars first, then the
slices. Numbers 0 to 22 are the 23 functions that have an export line in `capi/src/lib.rs`, in the order of those
lines; numbers 23 to 36 are the other functions of the core that the chain names, in the order of the chain.
