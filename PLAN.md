# PLAN: ricemath-diamond

Status 2026-12-01: 0.1.0 ready for the owner's publish (`docs/release-checklist-0.1.md`).
The rows below belong to the SkyBuild project of this repository; a row key is written here by its tail
(the service adds the project prefix `DIAMOND-`). Nothing is published.
Plan source: the owner's `ricemathplan` directory (domains/quantum-information.md row QUANTUM-5;
04-licensing-and-provenance.md; 14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Why this crate (plan row QUANTUM-5, "esoteric/hard")

1. The diamond norm is the standard error measure of quantum gates and channels (fault-tolerance
   thresholds are stated in it), and no Rust crate gives it; the Python tools need an SDP solver.
2. Many cases that people meet have an exact closed form (unitary errors, Pauli and depolarizing
   noise, every Pauli-twirled channel): this crate gives them with stated accuracy and no solver.
3. For every other map it gives two-sided bounds from the Choi matrix that meet when the map is
   simple, so a user knows when the value is exact and how wide the gap is.
4. Overlap: `ricemath-qinfo` (QUANTUM-2) has Choi matrices and trace distances, `ricemath-unitary`
   (QUANTUM-3) has gate fidelities of unitaries. This crate repeats the small parts it needs (no crate
   dependency, owner rule) with the same Choi convention as qinfo; nothing of the diamond norm is there.
5. Risk of the plan row: it names an SDP solver (Clarabel). That does not fit a `no_std`, no-allocation,
   `libm`-only 0.1, so 0.1 is cut to what is exact and checked by two routes (below); the SDP is later.

## Scope of release 0.1

Diamond-norm math for `f32` and `f64` without an SDP solver. Matrices are `d x d` with `d` up to
`MAX_DIM = 16`; a Choi matrix of a map from dimension `d_in` to `d_out` needs `d_in d_out <= 16`.

- Seed: the Hermitian eigen decomposition (cyclic complex Jacobi method), the square root of a
  positive semidefinite matrix, and the exact distance of two unitary channels (from the eigenphases of
  `U^dagger V`, any dimension up to 16; from two qubit unitaries).
- Exact distances of Pauli-diagonal maps: Pauli channels of 1 to 4 qubits, qubit channels by their Pauli
  transfer diagonal, depolarizing channels of any dimension.
- The trace norm and the operator norm of a Hermitian matrix; the Helstrom success probability of two
  states.
- Choi matrices: from Kraus operators, of a unitary channel; the partial trace over the output.
- Two-sided bounds of the diamond norm of any Hermiticity-preserving map from its Choi matrix, and of the
  distance of two channels.
- Lower bounds at a stated input: a reference state `sigma` (entangled input) or a product input.
- The best success probability to tell two unitary channels apart, with a prior.
- The Pauli twirl of a one- or two-qubit channel and the average gate fidelity of a channel.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math
through `libm`; `no_std` with the default feature `std`; no allocation (work matrices are stack arrays
of `MAX_DIM^2` entries); no unsafe code; `publish = false` until the owner publishes; dependency `libm`
only, no dev-dependency, no dependency on another ricemath crate; lint standard v1 from the first
commit.

Adjustments to the plan row QUANTUM-5 (2026-12-01):

1. No SDP solver and no general diamond norm in 0.1. The plan row names Clarabel (Apache-2.0); it needs
   allocation and a dependency, and its result is an iterate with a solver tolerance, not a value that
   the fixtures can hold to a few `eps`. 0.1 gives the exact cases and the bounds; the user sees from
   `upper - lower` when a value is exact.
2. "Other SDP-based measures" of the plan row: 0.1 has only the measures with a closed form (the trace
   norm, the Helstrom probability of states and of unitary channels, the Pauli twirl and the average gate
   fidelity). The fidelity of channels, the completely bounded spectral norm and the max-relative entropy
   are later.
3. The distance of two unitary channels of dimension above 2 needs the eigenphases of `U^dagger V`: the
   crate has no eigen solver for unitary (normal, not Hermitian) matrices, so the caller gives the
   phases. A unitary eigen solver is a later row.
4. Route X: numpy in float64. The plan names toqito and Qiskit `quantum_info` as comparison packages;
   they are not in the oracle environment (owner rule: no installs) and their code was not read. No
   independent SDP value exists in the oracle environment (no cvxpy), so the bounds are checked by the
   two mpmath routes and by the exact cases where they must meet.

Later, not in 0.1: an SDP solver and the general diamond norm (the Watrous programs; a separate
`alloc` feature or a separate crate, owner decision); the fidelity of channels and other SDP measures;
an eigen solver for unitary matrices; the Python package (its own repository), calculator pages, other languages, the platform matrix of the owner decision of 2026-11-28.

## Unitary channels

`||U.U^dagger - V.V^dagger||_diamond = 2 sqrt(1 - delta^2)`, where `delta` is the smallest
`|<psi|W|psi>|` over unit vectors (a reference system does not lower it), `W = U^dagger V`. `W` is
normal, so the values `<psi|W|psi>` fill the convex hull of its eigenvalues `exp(i theta_k)`, and
`delta` is the distance from 0 to that hull: `cos(a / 2)` when the eigenvalues lie in an arc of length
`a < pi`, else 0. So the distance is `2 sin(a / 2)` or 2; for a qubit it is `|lambda_1 - lambda_2|`.
With the prior `w`, two pure outputs with `|<a|b>|^2 = delta^2` give
`||w |a><a| - (1 - w) |b><b|||_1 = sqrt((1 - 2 w)^2 + 4 w (1 - w) (1 - delta^2))`, and the best input
makes `delta` smallest. The crate computes `s = sin(a / 2)` directly: the forms through `1 - delta^2`
and `(tr W)^2 - 4 det W` cancel (they fail the rows `tiny` and `near`; `tests/replay_guard.rs`).

## Bounds

Convention: `J = sum_ij |i><j| x Phi(|i><j|)`, input first, index `i d_out + a`. Every pure state of the
reference and the input is `(A x I)|Omega>` with `|Omega> = sum_i |i>|i>`; with the polar form of `A`
and `sigma = A^dagger A`, `(Phi x I)` of it has the trace norm `||(sqrt(sigma) x I) J (sqrt(sigma) x
I)||_1`. So:

- lower bound, every state `sigma`: `||(sqrt(sigma) x I) J (sqrt(sigma) x I)||_1`; `sigma = I / d_in`
  gives `||J||_1 / d_in`; the best `sigma` gives the norm;
- upper bound: for Hermitian `J` and any `B`, `||B J B^dagger||_1 <= Tr(B |J| B^dagger)`, so the value at
  `sigma` is at most `Tr(sigma Tr_out |J|) <= lambda_max(Tr_out |J|)`. (`Y_0 = Y_1 = |J|` is the same
  point of the dual program.)
- They meet when `Tr_out |J|` is a multiple of `I`: every Pauli-diagonal map (`J = sum_P c_P |P>><<P|`
  with orthogonal `|P>>` of norm `d`, so `||J||_1 / d = sum |c_P|` and `Tr_out |J| = (sum |c_P|) I`), and
  every map with `d_in = 1`. The generator checks this for every Pauli row (route S stops when the
  bounds differ by more than `1e-45`).

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `NAN`, `INFINITY`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`) and the operations (`abs`, `min`, `max`, `sqrt`, `hypot`, `exp`, `ln`, `log2`, `powf`, `sin`, `cos`, `floor`, `exponent`, `scale_pow2`, `is_nan`, `is_finite`, `from_f64`, `from_u32`, `from_usize`, `to_f64`). All math goes through `libm`. |
| C2 | `Complex<T>` (`re`, `im`) is in the crate: `new`, `real`, `zero`, `one`, `conj`, `norm_sqr`, `abs` (by `hypot`), `scale`, `is_finite`, and `+`, `-`, `*`, unary `-`. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }` (the Jacobi iteration did not converge). Inputs are checked first, in the order of the arguments; the name is the name of the argument. Helpers: `crate::error::{invalid, check_dim, check_values, check_hermitian, check_unitary, check_room, PHYSICAL_TOL}`. |
| C4 | The functions are free functions with names that are unique in the crate, so the crate root can re-export all of them. |
| C5 | Layout: every matrix is a row-major slice of `Complex<T>`; a Choi matrix has the index `i d_out + a` (input first; the convention of `ricemath-qinfo`); Kraus operators are `d_out x d_in` blocks one after the other. Output slices come from the caller; work matrices are stack arrays of `MAX_DIM^2` entries. Shared types in `src/types.rs`: `MAX_DIM = 16`, `DiamondBounds { lower, upper }`. |
| C6 | Hermitian inputs: `check_hermitian` accepts `|a_ij - conj(a_ji)| <= 64 eps m`; the functions then read only the lower triangle and the real diagonal (`crate::matrix::herm_at`). Physical inputs (a unitary, a state of trace 1, a ket of norm 1) are checked with the fixed tolerance `PHYSICAL_TOL = 2^-12`: it catches a wrong input, not rounding (an input rounded to `f32` passes in `f64`); the value is then the formula of the given entries, not of a corrected input. |
| C7 | Eigenvalue cutoff for states (`psd_sqrt`, `sigma` of `diamond_lower_at`): `c = 8 d eps max |lambda|`; eigenvalues in `[-c, c]` count as 0; one below `-c` is `InvalidInput`. Trace norms use `|lambda|` and need no cutoff. |
| C8 | The Jacobi method (copied from the seed of `ricemath-qinfo`): scale by a power of two first, cyclic sweeps, stop at `off^2 <= eps^2 |W|^2`, at most 64 sweeps (`NoValue`), ascending eigenvalues by a stable insertion sort. `tools/oracle/mirror.py` follows the same steps in numpy f32 and f64. |
| C9 | Accuracy. Each fixture row holds its bound: `max_i |y_i - o_i| <= k eps scale` (`eps = 2^-52` or `2^-23`), `scale = max(1, max |o_i|, the 2-norm of the float arguments)` (without the leading prior). `k` is the smallest power of two at least 8 times the largest error of the float mirror of the stated method, per function, variant and case, at least 32. The phases are reduced modulo `2 pi` in `T`, so their error grows with `|theta|`: the 2-norm of the arguments in the scale holds it. |
| C10 | Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` for all 23 functions, columns `function variant case ints args error o scale k x`; every input is an f32 value, so both files hold the same inputs; a complex matrix is re;im pairs in row-major order; bounds are `lower;upper`. Exact values: the results are real numbers, mostly irrational, so the files hold the nearest binary64 value of a 60-digit oracle; where a value is exact (a Pauli channel with dyadic probabilities, `0.5`, `2.0`, the bounds that meet) the oracle value is that exact binary number and `k` still bounds the computed one. There is no separate `exact.tsv` (no integer or rational results). |
| C11 | One public module per row (`pauli`, `norms`, `choi`, `bounds`, `witness`, `discrim`, `twirl`), declared in the seed. A stub holds only its doc (row, signatures, input rules, method). Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. A row may call the crate-internal helpers of the seed (`crate::eigen::{eigen_lower, cutoff}`, `crate::unitary::{check_phases, half_arc_sine, qubit_half_gap}`, `crate::matrix::*`, `crate::error::*`), not another row's module. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written from
the definitions (`PROVENANCE.md`). Each spec cites the book or paper with `read: none` and the locator
`missing`. No code of another quantum library was read or copied.

| Route | What | Where |
|---|---|---|
| O | The definition in mpmath at 60 digits (`eighe` for Hermitian eigen decompositions, the arc rule, index sums) | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: the general eigen routine `eig`, singular values (`svd_c`) for trace norms, `|J|` from the singular value decomposition, Kronecker and matrix products for Choi matrices and partial traces, the Pauli transfer matrix for the twirl, the clock and shift operators for the gate fidelity, a search over directions for the arc rule, and for every Pauli-diagonal map the Choi trace norm with the check that the two bounds meet. The generator stops when O and S differ by more than 1e-35 scale (largest difference 1.22e-55) | the generator only |
| X | numpy 2.5.5 in float64 (`eigvalsh`, `eigh`, `svd`, `eigvals`, `einsum`, `kron`): a coarse check (an `x` farther than 1e-6 scale from `o` is dropped; none dropped) | the `x` column |
| P | Properties: order and shift of the phases, global phases, the two unitary forms agree, `lower <= upper`, the bounds meet for Pauli maps, `sigma = I / d_in` gives the lower bound, trace preservation, homogeneity of the norms, f32 against f64 | the test files |

Hard cases in the fixtures: Hermitian matrices scaled by `2^100` and `2^-100` (eigen) and `2^60`,
`2^-60` (norms and bounds); degenerate and nearly degenerate eigenvalues; zero matrices; pure and
singular states for the square root and for `sigma`; tiny arcs (2^-20, and arcs near 1e-4 whose cosine
is not on the binary grid, where a form through `1 - cos^2` loses 8 digits); arcs at `pi +- 2^-20`;
phases near the wrap point and near 1000; qubit unitaries `2^-12` and `2^-20` apart; Pauli maps where the
bounds meet exactly; unitary pairs and amplitude damping where they do not; `d_in = 1` and `d_out = 1`.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions are set from a float mirror of the stated method, not from the code of the row. If a row
cannot meet a tolerance with a correct method, the author does not change the fixture and writes in
the commit message: the function, the fixture rows (case, ints), the largest measured error in units of
the fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on | Status |
|---|---|---|---|
| seed | Shared API, `eigen`, `unitary`, oracle, fixtures, stubs, specs, lint standard v1, gate | - | done |
| PAULI-DIAGONAL-CHANNELS | `pauli`: 4 functions | - | done |
| TRACE-AND-OPERATOR-NORMS | `norms`: 3 functions | - | done |
| CHOI-MATRICES | `choi`: 3 functions | - | done |
| CHOI-DIAMOND-BOUNDS | `bounds`: 2 functions | - | done |
| INPUT-STATE-LOWER-BOUNDS | `witness`: 2 functions | - | done |
| UNITARY-DISCRIMINATION | `discrim`: 2 functions | - | done |
| PAULI-TWIRL-AND-GATE-FIDELITY | `twirl`: 2 functions | - | done |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above | done |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row | done |
| C-LIBRARY-1 to -7 | C library `capi/`: 23 functions in f64 and f32 with stateless error codes and error details, generated header, no_std build, fixture replay, thread test, C smoke test, docs/c-api.md | RELEASE-0-1-DRY-RUN | done |
| DIAMOND-WASM-1 to -4 | WebAssembly module `wasm/` (37 functions, f64 and f32), JavaScript wrapper `wasm/js/`, gate steps for types, fixture replay and the Node example, docs/wasm.md | C-LIBRARY-1 to -7 | done |
| PYTHON-1 to -4 | Python package `python/ricemath_diamond/` (37 functions, f64 and f32), ctypes loader and errors, equal-bit fixture replay and thread tests, checked example, docs/python.md (not published; no wheel) | C-LIBRARY-1 to -7, DIAMOND-WASM-1 to -4 | done |

Each function row edits only its own module file and spec file and creates its own test file, so the
seven rows without a dependency run in parallel without conflicts. They call only the seed functions and
the crate-internal helpers.

## Not measured or not done in the seed

- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests
  prove that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The
  float mirror uses numpy (the C library of the host) for `sqrt`, `sin` and `floor`; the crate uses
  `libm`; the factor 8 covers the difference.
- No comparison with toqito, Qiskit or an SDP solver (not installed, not read).
- The no_std build for `thumbv7em-none-eabihf` is a gate step; `cargo test --no-default-features`
  runs the no_std mode on the host. The stack arrays (`MAX_DIM^2` complex entries, 4 KiB in f64 each)
  are a cost on small targets: a function uses at most three of them.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured. The Jacobi method costs about `D^3` per sweep for `D = d_in d_out <= 16`.
