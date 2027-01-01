# ricemath-diamond

**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-diamond/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-diamond/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-diamond/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-diamond/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-diamond/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-diamond/blob/main/vb/README.md)

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily. A large number means that a test can tell them apart almost every time. A quantum computer maker uses it to ask: "How far is my real gate from the perfect gate?" The library also tells you the best chance to guess which of two machines you hold. For example, a perfect "do nothing" gate and a gate that flips the system are far apart: the library gives the largest distance, 2. You can use the library from several languages. It needs no other library and no memory allocation.

The `ricemath-diamond` crate is the Rust library. It calculates diamond-norm distances between quantum channels, and bounds on the diamond norm from a Choi matrix.
It is for engineers and scientists who compare quantum gates and noise models in Rust.
It also calculates Pauli twirls and the average gate fidelity.

- `no_std` support: disable the default `std` feature.
- No allocation: results go into slices that you supply.
- No unsafe code with the default features.
- Works with `f32` and `f64`.
- Each result that is a number has the same bits on every platform; the sign and payload of a NaN can differ.

The [bibliography](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/bibliography.md) names the source of each function.

## Install

Run this command in your project:

```sh
cargo add ricemath-diamond
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-diamond = "0.1"
```

- Supported Rust: version 1.85 or newer (edition 2024).
- Supported platforms: any platform that Rust supports, with or without the standard library. Each result that is a number has the same bits on every platform; the sign and payload of a NaN can differ.
- For `no_std`, set `default-features = false` on this dependency.
- Releases on crates.io: 0.1.0 (2026-12-07), 0.1.1 (2026-12-08) and 0.1.2.
- Perl binding: install it with `cpanm Math::RiceMath::Diamond`, which also installs the C library through Alien::RiceMath. Second way, build it from the source: see the steps in [docs/perl.md](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md).

Import what you need from the crate root, for example:

```text
use ricemath_diamond::{unitary_diamond_from_phases, Complex, Error};
```

### SIMD batches

Enable the optional `simd` feature in your dependency:

```toml
ricemath-diamond = { version = "0.1", features = ["simd"] }
```

It gives AVX2 kernels on x86-64 and NEON kernels on ARM64 for the three
functions in `ricemath_diamond::batch`. Each result has the same bits as the scalar function.
The feature is off by default. With `std`, AVX2 is detected at run time.
Without AVX2, the scalar kernel runs. ARM64 uses NEON.
For `no_std` on x86-64, compile with `-C target-feature=+avx2` to use AVX2.
The SIMD kernels use unsafe code with checked slice bounds.
See the [batch measurements](https://github.com/ricemath/ricemath-diamond/blob/main/docs/benchmarks.md)
for measured costs and the command to repeat them.

## Quick start

This program compares the identity channel with a T gate. It gets a result.
Put the code in a function that returns `Result<(), ricemath_diamond::Error>`:

```rust
use ricemath_diamond::{
    unitary_diamond_from_phases, unitary_discrimination_from_phases,
};
// Compare the identity channel with a T gate.
let phases = [0.0_f64, core::f64::consts::FRAC_PI_4];
let distance = unitary_diamond_from_phases(&phases)?;
let success = unitary_discrimination_from_phases(0.5, &phases)?;
// Distance is the full diamond norm; the prior is an equal probability.
let half_distance = distance / 2.0;
assert!((0.0..=1.0).contains(&half_distance));
assert!((success - (0.5 + half_distance * 0.5)).abs() < 1e-15);
println!("distance {distance:.6}, success {success:.6}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
distance 0.765367, success 0.691342
```

The distance is `||Phi - Psi||_diamond`. It has no factor of one half.
For two channels with equal probability, the best success probability is `(1 + distance / 2) / 2`.
General maps get two-sided bounds. This release has no SDP solver.

This program shows an error. The slice `p` has 2 entries, but one qubit needs 4:

```rust
use ricemath_diamond::pauli_channel_diamond;
// One qubit needs 4 probabilities, but p has 2.
let p = [0.5_f64, 0.5];
let q = [1.0_f64, 0.0, 0.0, 0.0];
match pauli_channel_diamond(1, &p, &q) {
    Ok(distance) => println!("distance {distance}"),
    Err(error) => println!("error: {error}"),
}
Ok::<(), ricemath_diamond::Error>(())
```

```text
error: invalid input p: has the wrong length
```

## Functions

This table lists each free function that [the crate root](https://github.com/ricemath/ricemath-diamond/blob/main/src/lib.rs) re-exports.
Quantum states, channels, coefficients, norms, distances and probabilities have no units.
Eigenvalues and matrix norms have the units of the input matrix.
A matrix square root has the square root of those units. Phases are in radians.
Dimensions and qubit counts are counts.
A function with a matrix output writes it to a slice that you supply, and returns `Result<(), Error>`.
A function with a scalar or bound result also returns `Result`.

- [`hermitian_eigenvalues`](#hermitian_eigenvalues): returns or writes Eigenvalues (matrix units); inputs `d`, Hermitian `a` (matrix units). Ascending order; cyclic complex Jacobi method.
- [`hermitian_eigen`](#hermitian_eigen): returns or writes Eigenvalues (matrix units), eigenvectors (dimensionless); inputs `d`, Hermitian `a` (matrix units). Eigenvectors are columns of a row-major matrix.
- [`psd_sqrt`](#psd_sqrt): returns or writes Matrix square root (sqrt of matrix units); inputs `d`, positive semidefinite `a` (matrix units). Small eigenvalues use the cutoff below.
- [`unitary_diamond_from_phases`](#unitary_diamond_from_phases): returns or writes Diamond distance (dimensionless); inputs Eigenphases of `U^dagger V` (rad). Shortest arc on the unit circle; you supply the phases.
- [`unitary_diamond_qubit`](#unitary_diamond_qubit): returns or writes Diamond distance (dimensionless); inputs Two qubit unitaries (dimensionless). Closed form from two matrices.
- [`pauli_diagonal_diamond`](#pauli_diagonal_diamond): returns or writes Diamond norm (dimensionless); inputs `n`, Pauli coefficients `c` (dimensionless). Sum of absolute coefficients; 1 to 4 qubits.
- [`pauli_channel_diamond`](#pauli_channel_diamond): returns or writes Diamond distance (dimensionless); inputs `n`, probabilities `p`, `q` (dimensionless). Sum of absolute differences; 1 to 4 qubits.
- [`qubit_ptm_diamond`](#qubit_ptm_diamond): returns or writes Diamond distance (dimensionless); inputs Two Pauli transfer diagonals (dimensionless). Three entries each: X, Y, Z; diagonal channels only.
- [`depolarizing_diamond`](#depolarizing_diamond): returns or writes Diamond distance (dimensionless); inputs `d`, strengths `p`, `q` (dimensionless). Convention: `rho -> (1-p) rho + p Tr(rho) I/d`.
- [`trace_norm`](#trace_norm): returns or writes Trace norm (matrix units); inputs `d`, Hermitian `a` (matrix units). Sum of absolute eigenvalues.
- [`operator_norm`](#operator_norm): returns or writes Operator norm (matrix units); inputs `d`, Hermitian `a` (matrix units). Largest absolute eigenvalue.
- [`helstrom_success`](#helstrom_success): returns or writes Success probability (dimensionless); inputs `d`, prior, states `rho`, `sigma` (dimensionless). Helstrom state discrimination; you make sure that the states are physical.
- [`choi_from_kraus`](#choi_from_kraus): returns or writes Choi matrix (dimensionless for a channel); inputs `d_in`, `d_out`, Kraus operators (dimensionless). Consecutive row-major `d_out` by `d_in` blocks.
- [`choi_of_unitary`](#choi_of_unitary): returns or writes Choi matrix (dimensionless); inputs `d`, unitary `u` (dimensionless). Requires `d*d <= MAX_DIM`.
- [`choi_output_trace`](#choi_output_trace): returns or writes Output partial trace (input matrix units); inputs `d_in`, `d_out`, Choi matrix (matrix units). For a trace-preserving map, the result is the identity.
- [`diamond_bounds`](#diamond_bounds): returns or writes `DiamondBounds { lower, upper }` (dimensionless); inputs Dimensions, Hermitian Choi matrix (dimensionless). The bounds are equal for Pauli-diagonal maps.
- [`diamond_distance_bounds`](#diamond_distance_bounds): returns or writes Distance bounds (dimensionless); inputs Dimensions, two Hermitian Choi matrices (dimensionless). Applies the bounds to the difference.
- [`diamond_lower_at`](#diamond_lower_at): returns or writes Norm lower bound (dimensionless); inputs Dimensions, Choi matrix, reference state `sigma` (dimensionless). Allows entangled inputs; `sigma = I/d_in` gives the basic lower bound.
- [`diamond_lower_product`](#diamond_lower_product): returns or writes Norm lower bound (dimensionless); inputs Dimensions, Choi matrix, normalized ket (dimensionless). Uses a pure product input.
- [`unitary_discrimination_from_phases`](#unitary_discrimination_from_phases): returns or writes Success probability (dimensionless); inputs Prior (dimensionless), eigenphases (rad). Best discrimination of two unitary channels.
- [`unitary_discrimination_qubit`](#unitary_discrimination_qubit): returns or writes Success probability (dimensionless); inputs Prior, two qubit unitaries (dimensionless). Matrix form of unitary channel discrimination.
- [`pauli_twirl`](#pauli_twirl): returns or writes Pauli probabilities (dimensionless); inputs `n`, channel Choi matrix (dimensionless). One or two qubits; Pauli order I, X, Y, Z.
- [`average_gate_fidelity`](#average_gate_fidelity): returns or writes Average gate fidelity (dimensionless); inputs `d`, channel Choi matrix (dimensionless). Against the identity; this meaning requires a trace-preserving channel.

- [`uncertain::pauli_diagonal_diamond_u`](#uncertainpauli_diagonal_diamond_u): dimensionless value and standard deviation for independent measured inputs.
- [`uncertain::weyl_channel_diamond_u`](#uncertainweyl_channel_diamond_u): dimensionless value and standard deviation for independent measured inputs.
- [`uncertain::qubit_ptm_diamond_u`](#uncertainqubit_ptm_diamond_u): dimensionless value and standard deviation for independent measured inputs.
- [`uncertain::pauli_channel_diamond_u`](#uncertainpauli_channel_diamond_u): dimensionless Pauli channel distance and standard deviation for independent measured probabilities.

### Guides

Use the [guide index and question map](https://github.com/ricemath/ricemath-diamond/blob/main/docs/guide/index.md) to find the function that you need.

- [Compare unitary quantum gates by diamond distance](https://github.com/ricemath/ricemath-diamond/blob/main/docs/guide/unitary-channel-diamond-distance.md), from eigenphases or from two qubit matrices.
- [Compare Pauli and depolarizing noise](https://github.com/ricemath/ricemath-diamond/blob/main/docs/guide/pauli-depolarizing-diamond-distance.md), with diagonal Pauli transfer matrices.
- [Make Choi matrices from Kraus operators](https://github.com/ricemath/ricemath-diamond/blob/main/docs/guide/choi-matrix-from-kraus-operators.md) and trace out the output system.
- [Bound the diamond norm of a channel from its Choi matrix](https://github.com/ricemath/ricemath-diamond/blob/main/docs/guide/diamond-norm-bounds-from-choi-matrix.md), with lower bounds at an input that you select.
- [Calculate Hermitian eigenvalues, matrix norms and square roots](https://github.com/ricemath/ricemath-diamond/blob/main/docs/guide/hermitian-eigenvalues-and-matrix-norms.md).
- [Distinguish quantum states and unitary channels](https://github.com/ricemath/ricemath-diamond/blob/main/docs/guide/helstrom-state-and-channel-discrimination.md) with a prior probability.
- [Calculate Pauli twirls and average gate fidelity](https://github.com/ricemath/ricemath-diamond/blob/main/docs/guide/pauli-twirl-and-average-gate-fidelity.md).
- [Worked examples from daily work](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/examples.md), with the printed result of each one.

Each section below has the same parts: plain words, call, inputs, result, errors, example and method.
The type parameter `T` is `f32` or `f64`: each function works with both.
Each example uses `f64`. For `f32`, write `0.0_f32` and `Complex<f32>`.

### `hermitian_eigenvalues`

- **In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"

- **Call:**

```rust
pub fn hermitian_eigenvalues<T: Float>(
    d: usize,
    a: &[Complex<T>],
    values: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `d` (`usize`, count): the matrix size. Limits: 1 to 16.
  - `a` (`&[Complex<T>]`, matrix unit): the Hermitian matrix, row by row. Limits: length `d * d`; finite entries; Hermitian.
  - `values` (`&mut [T]`, same as the input): room for the result. Limits: length at least `d`.

- **Result:** type `()`. The struct `Complex<T>` has two public fields: `re: T`, the real part, and `im: T`, the imaginary part. Build one with `Complex::new(re, im)`, `Complex::zero()` or `Complex::one()`. the eigenvalues in `values`, in rising order, in the unit of `a`.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` is too short. The error names the first bad argument. Correct that argument.
  - `Error::NoValue`: the eigen calculation did not finish in 64 Jacobi sweeps. Check that the entries have a normal size and that the matrix is Hermitian.

- **Example:**

```rust
use ricemath_diamond::{Complex, hermitian_eigenvalues};
// The Pauli X matrix has the eigenvalues -1 and 1.
let zero = Complex::<f64>::zero();
let one = Complex::<f64>::one();
let a = [zero, one, one, zero];
let mut values = [0.0_f64; 2];
hermitian_eigenvalues(2, &a, &mut values)?;
println!("{values:?}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
[-1.0, 1.0]
```

- **Method:** Jacobi rotations on the lower triangle of the matrix.

### `hermitian_eigen`

- **In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.

- **Call:**

```rust
pub fn hermitian_eigen<T: Float>(
    d: usize,
    a: &[Complex<T>],
    values: &mut [T],
    vectors: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

  - `d` (`usize`, count): the matrix size. Limits: 1 to 16.
  - `a` (`&[Complex<T>]`, matrix unit): the Hermitian matrix, row by row. Limits: length `d * d`; finite entries; Hermitian.
  - `values` (`&mut [T]`, same as the input): room for the result. Limits: length at least `d`.
  - `vectors` (`&mut [Complex<T>]`, none): room for the result. Limits: length at least `d * d`.

- **Result:** type `()`. the eigenvalues in `values`, in rising order. Column `k` of `vectors` is the direction for `values[k]`. The directions have length 1 and are at right angles.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` or `vectors` is too short. The error names the first bad argument. Correct that argument.
  - `Error::NoValue`: the eigen calculation did not finish in 64 Jacobi sweeps. Check that the entries have a normal size and that the matrix is Hermitian.

- **Example:**

```rust
use ricemath_diamond::{Complex, hermitian_eigen};
let zero = Complex::<f64>::zero();
let one = Complex::<f64>::one();
let a = [zero, one, one, zero];
let mut values = [0.0_f64; 2];
let mut vectors = [Complex::zero(); 4];
hermitian_eigen(2, &a, &mut values, &mut vectors)?;
// Column k of the row-major matrix is the vector for values[k]. Show
// the real parts.
let real_parts: Vec<f64> = vectors.iter().map(|z| z.re).collect();
println!("{values:?} {real_parts:?}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
[-1.0, 1.0] [0.7071067811865475, 0.7071067811865475, -0.7071067811865475, 0.7071067811865475]
```

- **Method:** Jacobi rotations on the lower triangle of the matrix, with the rotations collected for the vectors.

### `psd_sqrt`

- **In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.

- **Call:**

```rust
pub fn psd_sqrt<T: Float>(
    d: usize,
    a: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

  - `d` (`usize`, count): the matrix size. Limits: 1 to 16.
  - `a` (`&[Complex<T>]`, matrix unit): the positive semidefinite matrix, row by row. Limits: length `d * d`; finite entries; Hermitian; no eigenvalue below the small negative limit.
  - `out` (`&mut [Complex<T>]`, square root of the matrix unit): room for the result. Limits: length at least `d * d`.

- **Result:** type `()`. the root matrix in `out`. Its unit is the square root of the unit of `a`. Very small eigenvalues count as zero.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `out` is too short; an eigenvalue is clearly negative. The error names the first bad argument. Correct that argument.
  - `Error::NoValue`: the eigen calculation did not finish in 64 Jacobi sweeps. Check that the entries have a normal size and that the matrix is Hermitian.

- **Example:**

```rust
use ricemath_diamond::{Complex, psd_sqrt};
let zero = Complex::<f64>::zero();
let a = [Complex::new(4.0, 0.0), zero, zero, Complex::new(9.0, 0.0)];
let mut root = [Complex::zero(); 4];
psd_sqrt(2, &a, &mut root)?;
let real_parts: Vec<f64> = root.iter().map(|z| z.re).collect();
println!("{real_parts:?}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
[2.0, 0.0, 0.0, 3.0]
```

- **Method:** takes the eigenvalues and directions, then roots each eigenvalue and rebuilds the matrix.

### `unitary_diamond_from_phases`

- **In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.

- **Call:**

```rust
pub fn unitary_diamond_from_phases<T: Float>(
    phases: &[T],
) -> Result<T, Error>
```

- **Inputs:**

  - `phases` (`&[T]`, rad): eigenphases of the first gate's conjugate times the second gate. Limits: length 1 to 16; finite angles.

- **Result:** type `T`. the diamond distance, a number from 0 to 2, with no unit.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `phases` is empty, has more than 16 values, or has a value that is not finite. The error names the first bad argument. Correct that argument.

- **Example:**

```rust
use ricemath_diamond::unitary_diamond_from_phases;
// The identity gate against a gate that turns the phase by a quarter
// turn.
let phases = [0.0_f64, core::f64::consts::FRAC_PI_2];
let distance = unitary_diamond_from_phases(&phases)?;
println!("{distance:.6}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
1.414214
```

- **Method:** finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

### `unitary_diamond_qubit`

- **In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.

- **Call:**

```rust
pub fn unitary_diamond_qubit<T: Float>(
    u: &[Complex<T>],
    v: &[Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

  - `u` (`&[Complex<T>]`, none): the first gate, a 2 by 2 matrix, row by row. Limits: length 4; finite; unitary within 2^-12 per entry.
  - `v` (`&[Complex<T>]`, none): the second gate, a 2 by 2 matrix, row by row. Limits: length 4; finite; unitary within 2^-12 per entry.

- **Result:** type `T`. the diamond distance, a number from 0 to 2, with no unit. A global phase does not change it.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. The function checks `u` first. The error names the first bad argument. Correct that argument.

- **Example:**

```rust
use ricemath_diamond::{Complex, unitary_diamond_qubit};
// The identity gate against the Pauli Z gate.
let zero = Complex::<f64>::zero();
let one = Complex::<f64>::one();
let identity = [one, zero, zero, one];
let z = [one, zero, zero, -one];
let distance = unitary_diamond_qubit(&identity, &z)?;
println!("{distance:.6}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
2.000000
```

- **Method:** forms `W`, the conjugate transpose of `u` times `v`, and uses the gap of its two eigenvalues, with a stable formula.

### `pauli_diagonal_diamond`

- **In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.

- **Call:**

```rust
pub fn pauli_diagonal_diamond<T: Float>(
    n: usize,
    c: &[T],
) -> Result<T, Error>
```

- **Inputs:**

  - `n` (`usize`, count): the number of qubits. Limits: 1 to 4.
  - `c` (`&[T]`, none): the Pauli weights, in the order I, X, Y, Z for each qubit. Limits: length `4^n`; finite; may be negative.

- **Result:** type `T`. the sum of the absolute values of the weights, with no unit.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `n` is outside 1 to 4; or `c` has a length other than `4^n` or a number that is not finite. The error names the first bad argument. Correct that argument.

- **Example:**

```rust
use ricemath_diamond::pauli_diagonal_diamond;
// One qubit: the weights of I, X, Y and Z.
let weights = [0.5_f64, 0.3, -0.1, 0.3];
let norm = pauli_diagonal_diamond(1, &weights)?;
println!("{norm:.6}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
1.200000
```

- **Method:** sums the absolute values of the weights.

### `pauli_channel_diamond`

- **In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.

- **Call:**

```rust
pub fn pauli_channel_diamond<T: Float>(
    n: usize,
    p: &[T],
    q: &[T],
) -> Result<T, Error>
```

- **Inputs:**

  - `n` (`usize`, count): the number of qubits. Limits: 1 to 4.
  - `p` (`&[T]`, none): the probabilities of the first channel, in the order I, X, Y, Z for each qubit. Limits: length `4^n`; each from 0 to 1.
  - `q` (`&[T]`, none): the probabilities of the second channel. Limits: length `4^n`; each from 0 to 1.

- **Result:** type `T`. the diamond distance, with no unit. It is the sum of `|p - q|` over all entries. The sums of `p` and `q` are not checked.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `n` is outside 1 to 4; or `p` or `q` has a length other than `4^n`, a number that is not finite, or a number outside 0 to 1. The error names the first bad argument. Correct that argument.

- **Example:**

```rust
use ricemath_diamond::pauli_channel_diamond;
let p = [0.9_f64, 0.1, 0.0, 0.0];
let q = [0.8_f64, 0.1, 0.0, 0.1];
let distance = pauli_channel_diamond(1, &p, &q)?;
println!("{distance:.6}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
0.200000
```

- **Method:** sums the absolute differences of the probabilities.

### `qubit_ptm_diamond`

- **In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.

- **Call:**

```rust
pub fn qubit_ptm_diamond<T: Float>(a: &[T], b: &[T]) -> Result<T, Error>
```

- **Inputs:**

  - `a` (`&[T]`, none): the X, Y and Z diagonal entries of the first channel. Limits: length 3; finite.
  - `b` (`&[T]`, none): the X, Y and Z diagonal entries of the second channel. Limits: length 3; finite.

- **Result:** type `T`. the diamond distance, with no unit. The function does not check that the channels are physical.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `a` or `b` has a length other than 3 or a number that is not finite. The function checks `a` first. The error names the first bad argument. Correct that argument.

- **Example:**

```rust
use ricemath_diamond::qubit_ptm_diamond;
let noisy = [0.9_f64, 0.9, 0.8];
let perfect = [1.0_f64, 1.0, 1.0];
let distance = qubit_ptm_diamond(&noisy, &perfect)?;
println!("{distance:.6}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
0.200000
```

- **Method:** turns each channel into four Pauli probabilities and sums their absolute differences.

### `depolarizing_diamond`

- **In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.

- **Call:**

```rust
pub fn depolarizing_diamond<T: Float>(
    d: usize,
    p: T,
    q: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `d` (`usize`, count): the system size (the dimension, not the number of qubits). Limits: 1 to 16.
  - `p` (`T`, none): the weight of the first channel. Limits: finite.
  - `q` (`T`, none): the weight of the second channel. Limits: finite.

- **Result:** type `T`. the diamond distance, with no unit. It is 0 when `d` is 1.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `d` is outside 1 to 16; or `p` or `q` is not finite. The error names the first bad argument. Correct that argument.

- **Example:**

```rust
use ricemath_diamond::depolarizing_diamond;
let distance = depolarizing_diamond(2, 0.1_f64, 0.3)?;
println!("{distance:.6}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
0.300000
```

- **Method:** the formula 2 times `|p - q|` times `(d^2 - 1)` over `d^2`.

### `trace_norm`

- **In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.

- **Call:**

```rust
pub fn trace_norm<T: Float>(
    d: usize,
    a: &[Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

  - `d` (`usize`, count): the matrix size. Limits: 1 to 16.
  - `a` (`&[Complex<T>]`, matrix unit): the Hermitian matrix, row by row. Limits: length `d * d`; finite entries; Hermitian.

- **Result:** type `T`. one number, 0 or more, in the unit of `a`.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian. The error names the first bad argument. Correct that argument.
  - `Error::NoValue`: the eigen calculation did not finish in 64 Jacobi sweeps. Check that the entries have a normal size and that the matrix is Hermitian.

- **Example:**

```rust
use ricemath_diamond::{Complex, trace_norm};
let zero = Complex::<f64>::zero();
let a = [Complex::new(1.0, 0.0), zero, zero, Complex::new(-3.0, 0.0)];
let norm = trace_norm(2, &a)?;
println!("{norm}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
4
```

- **Method:** sums the absolute values of the eigenvalues.

### `operator_norm`

- **In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.

- **Call:**

```rust
pub fn operator_norm<T: Float>(
    d: usize,
    a: &[Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

  - `d` (`usize`, count): the matrix size. Limits: 1 to 16.
  - `a` (`&[Complex<T>]`, matrix unit): the Hermitian matrix, row by row. Limits: length `d * d`; finite entries; Hermitian.

- **Result:** type `T`. one number, 0 or more, in the unit of `a`.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian. The error names the first bad argument. Correct that argument.
  - `Error::NoValue`: the eigen calculation did not finish in 64 Jacobi sweeps. Check that the entries have a normal size and that the matrix is Hermitian.

- **Example:**

```rust
use ricemath_diamond::{Complex, operator_norm};
let zero = Complex::<f64>::zero();
let a = [Complex::new(1.0, 0.0), zero, zero, Complex::new(-3.0, 0.0)];
let norm = operator_norm(2, &a)?;
println!("{norm}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
3
```

- **Method:** takes the largest absolute value of the eigenvalues.

### `helstrom_success`

- **In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.

- **Call:**

```rust
pub fn helstrom_success<T: Float>(
    d: usize,
    prior: T,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

  - `d` (`usize`, count): the state size. Limits: 1 to 16.
  - `prior` (`T`, none): your first guess for the first channel or state. Limits: from 0 to 1, finite.
  - `rho` (`&[Complex<T>]`, none): the first state, row by row. Limits: length `d * d`; finite; Hermitian; you must give trace 1 and no negative eigenvalue.
  - `sigma` (`&[Complex<T>]`, none): the second state, row by row. Limits: length `d * d`; finite; Hermitian; same conditions as `rho`.

- **Result:** type `T`. the best success probability, a number from 0 to 1. Only the shape of the inputs is checked. You must give states with trace 1 and no negative eigenvalue.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `d` is outside 1 to 16; `prior` is not finite or is outside 0 to 1; `rho` or `sigma` has the wrong length, a number that is not finite or is not Hermitian. The error names the first bad argument. Correct that argument.
  - `Error::NoValue`: the eigen calculation did not finish in 64 Jacobi sweeps. Check that the entries have a normal size and that the matrix is Hermitian.

- **Example:**

```rust
use ricemath_diamond::{Complex, helstrom_success};
let zero = Complex::<f64>::zero();
let one = Complex::<f64>::one();
// A state that is surely 0, against a fully mixed state.
let rho = [one, zero, zero, zero];
let half = Complex::new(0.5, 0.0);
let sigma = [half, zero, zero, half];
let success = helstrom_success(2, 0.5, &rho, &sigma)?;
println!("{success}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
0.75
```

- **Method:** the Helstrom formula, one half of 1 plus the trace norm of the weighted difference of the states, with a limit of 1.

### `choi_from_kraus`

- **In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.

- **Call:**

```rust
pub fn choi_from_kraus<T: Float>(
    d_in: usize,
    d_out: usize,
    kraus: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

  - `d_in` (`usize`, count): the input size. Limits: 1 to 16.
  - `d_out` (`usize`, count): the output size. Limits: 1 to 16; `d_in * d_out` at most 16.
  - `kraus` (`&[Complex<T>]`, none): the Kraus operators: blocks of `d_out` rows and `d_in` columns, row by row. Limits: one or more whole blocks; finite.
  - `out` (`&mut [Complex<T>]`, none): room for the result. Limits: length at least `(d_in * d_out)^2`.

- **Result:** type `()`. the Choi matrix in `out`, with no scaling. The function does not check that the channel keeps the trace.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `d_in` or `d_out` is out of range, or the product is more than 16; `kraus` is empty, has a length that is not a whole number of blocks, or has a number that is not finite; or `out` is too short. The error names the first bad argument. Correct that argument.

- **Example:**

```rust
use ricemath_diamond::{Complex, choi_from_kraus};
// A bit-flip channel: keep the qubit with weight 0.9, flip it with
// weight 0.1.
let zero = Complex::<f64>::zero();
let one = Complex::<f64>::one();
let keep = one.scale(0.9_f64.sqrt());
let flip = one.scale(0.1_f64.sqrt());
let kraus = [keep, zero, zero, keep, zero, flip, flip, zero];
let mut j = [Complex::zero(); 16];
choi_from_kraus(2, 2, &kraus, &mut j)?;
let diagonal: Vec<f64> = (0..4)
    .map(|i| j.get(i * 4 + i).map_or(0.0, |z| z.re))
    .collect();
println!("{diagonal:?}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
[0.8999999999999999, 0.1, 0.1, 0.8999999999999999]
```

- **Method:** adds, for each Kraus block, the product of the block entries with the conjugate entries.

### `choi_of_unitary`

- **In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.

- **Call:**

```rust
pub fn choi_of_unitary<T: Float>(
    d: usize,
    u: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

  - `d` (`usize`, count): the gate size. Limits: 1 to 16; `d * d` at most 16.
  - `u` (`&[Complex<T>]`, none): the unitary, row by row. Limits: length `d * d`; finite; unitary within 2^-12 per entry.
  - `out` (`&mut [Complex<T>]`, none): room for the result. Limits: length at least `d^4`.

- **Result:** type `()`. the Choi matrix in `out`, with no scaling. Its trace is `d`.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `d` is out of range, or `d * d` is more than 16; `u` has the wrong length, has a number that is not finite or is not unitary; or `out` is too short. The error names the first bad argument. Correct that argument.

- **Example:**

```rust
use ricemath_diamond::{Complex, choi_of_unitary};
let zero = Complex::<f64>::zero();
let one = Complex::<f64>::one();
let z = [one, zero, zero, -one];
let mut j = [Complex::zero(); 16];
choi_of_unitary(2, &z, &mut j)?;
// The trace of the Choi matrix is d, here 2.
let trace: f64 =
    (0..4).map(|i| j.get(i * 4 + i).map_or(0.0, |z| z.re)).sum();
println!("{trace}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
2
```

- **Method:** the Kraus form with one block, `u`.

### `choi_output_trace`

- **In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.

- **Call:**

```rust
pub fn choi_output_trace<T: Float>(
    d_in: usize,
    d_out: usize,
    j: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

  - `d_in` (`usize`, count): the input size. Limits: 1 to 16.
  - `d_out` (`usize`, count): the output size. Limits: 1 to 16; `d_in * d_out` at most 16.
  - `j` (`&[Complex<T>]`, matrix unit): the Choi matrix, row by row. Limits: length `(d_in * d_out)^2`; finite.
  - `out` (`&mut [Complex<T>]`, same as the input): room for the result. Limits: length at least `d_in * d_in`.

- **Result:** type `()`. a `d_in` by `d_in` matrix in `out`. It is the identity for a Choi matrix with no scaling of a channel that keeps the trace.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length or a number that is not finite; or `out` is too short. The error names the first bad argument. Correct that argument.

- **Example:**

```rust
use ricemath_diamond::{Complex, choi_of_unitary, choi_output_trace};
let zero = Complex::<f64>::zero();
let one = Complex::<f64>::one();
let z = [one, zero, zero, -one];
let mut j = [Complex::zero(); 16];
choi_of_unitary(2, &z, &mut j)?;
let mut traced = [Complex::zero(); 4];
choi_output_trace(2, 2, &j, &mut traced)?;
// A channel that keeps the trace gives the identity matrix.
let real_parts: Vec<f64> = traced.iter().map(|z| z.re).collect();
println!("{real_parts:?}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
[1.0, 0.0, 0.0, 1.0]
```

- **Method:** adds the entries of `j` that have the same output index.

### `diamond_bounds`

- **In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.

- **Call:**

```rust
pub fn diamond_bounds<T: Float>(
    d_in: usize,
    d_out: usize,
    j: &[Complex<T>],
) -> Result<DiamondBounds<T>, Error>
```

- **Inputs:**

  - `d_in` (`usize`, count): the input size. Limits: 1 to 16.
  - `d_out` (`usize`, count): the output size. Limits: 1 to 16; `d_in * d_out` at most 16.
  - `j` (`&[Complex<T>]`, none): the Choi matrix, row by row. Limits: length `(d_in * d_out)^2`; finite; Hermitian.

- **Result:** type `DiamondBounds<T>`. The struct `DiamondBounds<T>` has two public fields: `lower: T` is the lower bound `||J||_1 / d_in`, and `upper: T` is the upper bound `lambda_max(Tr_out |J|)`. Both have no unit. a `DiamondBounds` value with a `lower` and an `upper` number, with no unit. The two numbers can differ.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length, a number that is not finite or is not Hermitian. The error names the first bad argument. Correct that argument.
  - `Error::NoValue`: the eigen calculation did not finish in 64 Jacobi sweeps. Check that the entries have a normal size and that the matrix is Hermitian.

- **Example:**

```rust
use ricemath_diamond::{Complex, choi_of_unitary, diamond_bounds};
let zero = Complex::<f64>::zero();
let one = Complex::<f64>::one();
let z = [one, zero, zero, -one];
let mut j = [Complex::zero(); 16];
choi_of_unitary(2, &z, &mut j)?;
let bounds = diamond_bounds(2, 2, &j)?;
println!("{bounds:?}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
DiamondBounds { lower: 1.0, upper: 1.0 }
```

- **Method:** the lower limit is the trace norm of `j` over `d_in`; the upper limit is the largest eigenvalue of the output trace of the absolute value of `j`, and never below the lower limit.

### `diamond_distance_bounds`

- **In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.

- **Call:**

```rust
pub fn diamond_distance_bounds<T: Float>(
    d_in: usize,
    d_out: usize,
    j1: &[Complex<T>],
    j2: &[Complex<T>],
) -> Result<DiamondBounds<T>, Error>
```

- **Inputs:**

  - `d_in` (`usize`, count): the input size. Limits: 1 to 16.
  - `d_out` (`usize`, count): the output size. Limits: 1 to 16; `d_in * d_out` at most 16.
  - `j1` (`&[Complex<T>]`, none): the first Choi matrix, row by row. Limits: length `(d_in * d_out)^2`; finite; Hermitian.
  - `j2` (`&[Complex<T>]`, none): the second Choi matrix, row by row. Limits: length `(d_in * d_out)^2`; finite; Hermitian.

- **Result:** type `DiamondBounds<T>`. a `DiamondBounds` value with a `lower` and an `upper` number, with no unit. Equal inputs give 0 and 0.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `d_in` or `d_out` is out of range, or the product is more than 16; `j1` or `j2` has the wrong length, a number that is not finite or is not Hermitian. The error names the first bad argument. Correct that argument.
  - `Error::NoValue`: the eigen calculation did not finish in 64 Jacobi sweeps. Check that the entries have a normal size and that the matrix is Hermitian.

- **Example:**

```rust
use ricemath_diamond::{
    Complex, choi_of_unitary, diamond_distance_bounds,
};
let zero = Complex::<f64>::zero();
let one = Complex::<f64>::one();
let identity = [one, zero, zero, one];
let z = [one, zero, zero, -one];
let mut j_identity = [Complex::zero(); 16];
let mut j_z = [Complex::zero(); 16];
choi_of_unitary(2, &identity, &mut j_identity)?;
choi_of_unitary(2, &z, &mut j_z)?;
let bounds = diamond_distance_bounds(2, 2, &j_identity, &j_z)?;
println!("{bounds:?}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
DiamondBounds { lower: 2.0, upper: 2.0 }
```

- **Method:** the bounds of `diamond_bounds` for the difference `j1 - j2`.

### `diamond_lower_at`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.

- **Call:**

```rust
pub fn diamond_lower_at<T: Float>(
    d_in: usize,
    d_out: usize,
    j: &[Complex<T>],
    sigma: &[Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

  - `d_in` (`usize`, count): the input size. Limits: 1 to 16.
  - `d_out` (`usize`, count): the output size. Limits: 1 to 16; `d_in * d_out` at most 16.
  - `j` (`&[Complex<T>]`, none): the Choi matrix of the difference of two channels, row by row. Limits: length `(d_in * d_out)^2`; finite; Hermitian.
  - `sigma` (`&[Complex<T>]`, none): the input state, row by row. Limits: length `d_in * d_in`; finite; Hermitian; trace 1 within 2^-12; no clearly negative eigenvalue.

- **Result:** type `T`. one number with no unit. It is a lower limit; it can be below the true value.

- **Errors:**

  - `Error::InvalidInput`: the call fails when a size is out of range; `j` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; the trace of `sigma` is not 1 within 2^-12; `sigma` has a clearly negative eigenvalue. The error names the first bad argument. Correct that argument.
  - `Error::NoValue`: the eigen calculation did not finish in 64 Jacobi sweeps. Check that the entries have a normal size and that the matrix is Hermitian.

- **Example:**

```rust
use ricemath_diamond::{Complex, choi_of_unitary, diamond_lower_at};
let zero = Complex::<f64>::zero();
let one = Complex::<f64>::one();
let identity = [one, zero, zero, one];
let z = [one, zero, zero, -one];
let mut j_identity = [Complex::zero(); 16];
let mut j_z = [Complex::zero(); 16];
choi_of_unitary(2, &identity, &mut j_identity)?;
choi_of_unitary(2, &z, &mut j_z)?;
let diff: Vec<Complex<f64>> =
    j_z.iter().zip(&j_identity).map(|(a, b)| *a - *b).collect();
// The input state is the fully mixed state I/2.
let half = Complex::new(0.5, 0.0);
let sigma = [half, zero, zero, half];
let lower = diamond_lower_at(2, 2, &diff, &sigma)?;
println!("{lower}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
2.0000000000000004
```

- **Method:** takes the trace norm of the output of `j` with the square root of `sigma` on both sides of the input part.

### `diamond_lower_product`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.

- **Call:**

```rust
pub fn diamond_lower_product<T: Float>(
    d_in: usize,
    d_out: usize,
    j: &[Complex<T>],
    ket: &[Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

  - `d_in` (`usize`, count): the input size. Limits: 1 to 16.
  - `d_out` (`usize`, count): the output size. Limits: 1 to 16; `d_in * d_out` at most 16.
  - `j` (`&[Complex<T>]`, none): the Choi matrix of the difference of two channels, row by row. Limits: length `(d_in * d_out)^2`; finite; Hermitian.
  - `ket` (`&[Complex<T>]`, none): the amplitudes of the pure input state. Limits: length `d_in`; finite; squared length 1 within 2^-12.

- **Result:** type `T`. one number with no unit. It is a lower limit; it can be below the true value.

- **Errors:**

  - `Error::InvalidInput`: the call fails when a size is out of range; `j` has the wrong length, a number that is not finite or is not Hermitian; `ket` has the wrong length, a number that is not finite or a squared length that is not 1 within 2^-12. The error names the first bad argument. Correct that argument.
  - `Error::NoValue`: the eigen calculation did not finish in 64 Jacobi sweeps. Check that the entries have a normal size and that the matrix is Hermitian.

- **Example:**

```rust
use ricemath_diamond::{Complex, choi_of_unitary, diamond_lower_product};
let zero = Complex::<f64>::zero();
let one = Complex::<f64>::one();
let identity = [one, zero, zero, one];
let z = [one, zero, zero, -one];
let mut j_identity = [Complex::zero(); 16];
let mut j_z = [Complex::zero(); 16];
choi_of_unitary(2, &identity, &mut j_identity)?;
choi_of_unitary(2, &z, &mut j_z)?;
let diff: Vec<Complex<f64>> =
    j_z.iter().zip(&j_identity).map(|(a, b)| *a - *b).collect();
// The input state is the ket (|0> + |1>) / sqrt(2).
let amplitude = Complex::new(0.5_f64.sqrt(), 0.0);
let ket = [amplitude, amplitude];
let lower = diamond_lower_product(2, 2, &diff, &ket)?;
println!("{lower}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
2.0000000000000004
```

- **Method:** forms the output matrix for the input `ket` and takes its trace norm.

### `unitary_discrimination_from_phases`

- **In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.

- **Call:**

```rust
pub fn unitary_discrimination_from_phases<T: Float>(
    prior: T,
    phases: &[T],
) -> Result<T, Error>
```

- **Inputs:**

  - `prior` (`T`, none): your first guess for the first channel or state. Limits: from 0 to 1, finite.
  - `phases` (`&[T]`, rad): eigenphases of the first gate's conjugate times the second gate. Limits: length 1 to 16; finite angles.

- **Result:** type `T`. the best success probability, from 0 to 1. For equal gates, it is the larger of the prior and 1 minus the prior.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `prior` is not finite or is outside 0 to 1; or `phases` is empty, has more than 16 values, or has a value that is not finite. The error names the first bad argument. Correct that argument.

- **Example:**

```rust
use ricemath_diamond::unitary_discrimination_from_phases;
let phases = [0.0_f64, core::f64::consts::FRAC_PI_2];
let success = unitary_discrimination_from_phases(0.5, &phases)?;
println!("{success:.6}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
0.853553
```

- **Method:** a formula from the prior and the sine of half of the shortest arc that holds the phases.

### `unitary_discrimination_qubit`

- **In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.

- **Call:**

```rust
pub fn unitary_discrimination_qubit<T: Float>(
    prior: T,
    u: &[Complex<T>],
    v: &[Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

  - `prior` (`T`, none): your first guess for the first channel or state. Limits: from 0 to 1, finite.
  - `u` (`&[Complex<T>]`, none): the first gate, a 2 by 2 matrix, row by row. Limits: length 4; finite; unitary within 2^-12 per entry.
  - `v` (`&[Complex<T>]`, none): the second gate, a 2 by 2 matrix, row by row. Limits: length 4; finite; unitary within 2^-12 per entry.

- **Result:** type `T`. the best success probability, from 0 to 1.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `prior` is not finite or is outside 0 to 1; or `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. The error names the first bad argument. Correct that argument.

- **Example:**

```rust
use ricemath_diamond::{Complex, unitary_discrimination_qubit};
// The identity gate against the S gate.
let zero = Complex::<f64>::zero();
let one = Complex::<f64>::one();
let identity = [one, zero, zero, one];
let s_gate = [one, zero, zero, Complex::new(0.0, 1.0)];
let success = unitary_discrimination_qubit(0.5, &identity, &s_gate)?;
println!("{success:.6}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
0.853553
```

- **Method:** the same formula as for phases, with the half gap of the two eigenvalues of the conjugate of `u` times `v`.

### `pauli_twirl`

- **In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.

- **Call:**

```rust
pub fn pauli_twirl<T: Float>(
    n: usize,
    j: &[Complex<T>],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `n` (`usize`, count): the number of qubits. Limits: 1 or 2.
  - `j` (`&[Complex<T>]`, none): the Choi matrix of the channel, row by row. Limits: length `d^4` with `d = 2^n`; finite; Hermitian.
  - `out` (`&mut [T]`, none): room for the result. Limits: length at least `4^n`.

- **Result:** type `()`. the probabilities in `out`, in the order I, X, Y, Z for each qubit. They have no unit. The function does not check that the channel is valid.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `n` is not 1 or 2; `j` has the wrong length, a number that is not finite or is not Hermitian; or `out` is too short. The error names the first bad argument. Correct that argument.

- **Example:**

```rust
use ricemath_diamond::{Complex, choi_from_kraus, pauli_twirl};
// The bit-flip channel of the example of choi_from_kraus.
let zero = Complex::<f64>::zero();
let one = Complex::<f64>::one();
let keep = one.scale(0.9_f64.sqrt());
let flip = one.scale(0.1_f64.sqrt());
let kraus = [keep, zero, zero, keep, zero, flip, flip, zero];
let mut j = [Complex::zero(); 16];
choi_from_kraus(2, 2, &kraus, &mut j)?;
let mut probabilities = [0.0_f64; 4];
pauli_twirl(1, &j, &mut probabilities)?;
println!("{probabilities:.6?}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
[0.900000, 0.100000, 0.000000, 0.000000]
```

- **Method:** projects the Choi matrix on each Pauli operation.

### `average_gate_fidelity`

- **In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.

- **Call:**

```rust
pub fn average_gate_fidelity<T: Float>(
    d: usize,
    j: &[Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

  - `d` (`usize`, count): the system size (the dimension, not the number of qubits). Limits: 1 to 4.
  - `j` (`&[Complex<T>]`, none): the Choi matrix of the channel, row by row. Limits: length `d^4`; finite; Hermitian.

- **Result:** type `T`. a number with no unit, up to 1. The function does not check that the channel is valid.

- **Errors:**

  - `Error::InvalidInput`: the call fails when `d` is outside 1 to 4; or `j` has the wrong length, a number that is not finite or is not Hermitian. The error names the first bad argument. Correct that argument.

- **Example:**

```rust
use ricemath_diamond::{Complex, average_gate_fidelity, choi_of_unitary};
// The Pauli Z gate against the identity.
let zero = Complex::<f64>::zero();
let one = Complex::<f64>::one();
let z = [one, zero, zero, -one];
let mut j = [Complex::zero(); 16];
choi_of_unitary(2, &z, &mut j)?;
let fidelity = average_gate_fidelity(2, &j)?;
println!("{fidelity:.6}");
Ok::<(), ricemath_diamond::Error>(())
```

```text
0.333333
```

- **Method:** finds the process fidelity from the diagonal terms of `j`, then uses `(d * F + 1) / (d + 1)`.

### `uncertain::pauli_channel_diamond_u`

Use `uncertain::pauli_channel_diamond_u(n, &p, &q)` for the dimensionless distance
between two lists of independent measured Pauli probabilities. Each list has `4^n`
entries of `num_core::measured::Measured<f64>`, with `n` in `1..=4`.
The result holds the plain value, its standard deviation and an optional limit warning.
An uncertain tie has no derivative and gives an error. Correlated probability errors
require propagation by the caller.

```rust
use num_core::measured::Measured;
use ricemath_diamond::uncertain::pauli_channel_diamond_u;
let p = [Measured::new(0.2, 0.001).unwrap(); 4];
let q = [Measured::new(0.3, 0.002).unwrap(); 4];
let result = pauli_channel_diamond_u(1, &p, &q).unwrap();
assert!(result.std_dev > 0.0);
```

Precision: the value is bit-identical to `pauli_channel_diamond`; the standard
deviation uses the analytic first-order rule for independent inputs.

### `uncertain::pauli_diagonal_diamond_u`

Use an exact qubit count and `4^n` independent measured signed coefficients.
An uncertain zero has no single derivative.

```rust
use num_core::measured::Measured;
use ricemath_diamond::uncertain::pauli_diagonal_diamond_u;
let c = [Measured::new(-0.2, 0.001).unwrap(); 4];
let result = pauli_diagonal_diamond_u(1, &c).unwrap();
assert!(result.std_dev > 0.0);
```

Precision: the dimensionless value preserves the plain f64 result bits. The standard
deviation uses first-order propagation for independent inputs.

### `uncertain::weyl_channel_diamond_u`

Use an exact dimension and two lists of `d^2` independent measured weights.
An uncertain tie has no derivative; weights near zero or one can give a limit warning.
Correlated normalized weights need caller propagation.

```rust
use num_core::measured::Measured;
use ricemath_diamond::uncertain::weyl_channel_diamond_u;
let p = [Measured::new(0.2, 0.001).unwrap(); 9];
let q = [Measured::new(0.3, 0.002).unwrap(); 9];
let result = weyl_channel_diamond_u(3, &p, &q).unwrap();
assert!(result.std_dev > 0.0);
```

Precision: the dimensionless value preserves the plain f64 result bits. The standard
deviation uses first-order propagation for independent inputs.

### `uncertain::qubit_ptm_diamond_u`

Use two arrays of three independent measured PTM diagonal entries in x, y, z order.
An uncertain corner gives an error.

```rust
use num_core::measured::Measured;
use ricemath_diamond::uncertain::qubit_ptm_diamond_u;
let a = [0.6, 0.2, 0.1].map(|v| Measured::new(v, 0.001).unwrap());
let b = [Measured::new(0.0, 0.001).unwrap(); 3];
let result = qubit_ptm_diamond_u(&a, &b).unwrap();
assert!(result.std_dev > 0.0);
```

Precision: the dimensionless value preserves the plain f64 result bits. The standard
deviation uses first-order propagation for independent inputs.

## Errors

Each function returns a `Result`. The error type is the non-exhaustive [Error](https://github.com/ricemath/ricemath-diamond/blob/main/src/error.rs) enum when it fails.

- `Error::InvalidInput { name, reason }` names the first invalid argument, in signature order.
  Causes: invalid dimensions or slice lengths, non-finite entries, a failed Hermitian or unitary check, or a parameter outside its range.
- `Error::NoValue { reason }` means that an eigen decomposition did not converge in 64 Jacobi sweeps.
  This error can come from norms, square roots, bounds, input witnesses and state discrimination.
- The closed-form unitary and Pauli functions, Choi construction, partial trace, twirl and average fidelity give input errors only.



## Number types

For a function named `name`, the plain call takes `f64`; `name_f32` takes `f32` and rounds each input one time. `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. A ratio call returns an exact `Fraction` when its list gives an exact formula; other ratio calls convert the inputs once and return the plain function’s `f64` result. An integer that `f64` cannot hold, such as `9_007_199_254_740_993_i64`, is an error.

For example, `depolarizing_diamond(2, 0.0_f64, 1.0)` returns `2.0`; the same call with `0.0_f32` returns `2.0_f32`. The ratio call `depolarizing_diamond_ratio(2, 0_i64, 1_i64)` returns `2.0`. A measured-number call uses the same inputs and returns the same distance, `2.0`. The full list is in `docs/number-forms.tsv`.

Matrices are row-major `Complex<T>` slices. `MAX_DIM = 16`, and dimensions are in `1..=MAX_DIM`.
A Choi matrix requires `d_in*d_out <= MAX_DIM`.
It uses the input-first index `i*d_out + a`, with `J = sum_ij |i><j| tensor Phi(|i><j|)`.
Input slices have the exact documented lengths.
Output slices need at least the required length. Extra entries do not change.
Twirling accepts 1 or 2 qubits. Average gate fidelity accepts `d` in `1..=4`.

Hermitian checks accept differences up to `64*eps*m`. Here `m` is the largest absolute real or imaginary component.
The calculation then reads the lower triangle and the real diagonal.
Unitary checks use the tolerance `2^-12`.
`psd_sqrt` and `diamond_lower_at` set eigenvalues in `[-c,c]` to zero, with `c = 8*d*eps*max|lambda|` for the decomposed matrix.
Values below `-c` are errors.
`diamond_lower_at` checks trace one and positivity.
`diamond_lower_product` checks that the ket norm is one, with the tolerance `2^-12`.

You are responsible for the other physical conditions:

- `helstrom_success` checks Hermiticity, but not positivity or trace.
- Each Pauli channel weight must be in `[0,1]`. The crate does not check their sum.
- PTM diagonals and depolarizing strengths must only be finite.
- The crate does not check Kraus inputs for trace preservation.
- Choi bounds, twirl and fidelity do not prove that a channel is physical.

The specification files in the `spec/` folder give the checks of each function.

The sealed `Float` trait supports `f32` and `f64`.
Select one with an input suffix, for example `0.0_f32` or `0.0_f64`.
Matrix entries use `Complex<f32>` or `Complex<f64>`.
The library allocates no memory. It uses output slices that you supply and work arrays on the stack.

## Accuracy

[The validation report](https://github.com/ricemath/ricemath-diamond/blob/main/docs/validation-report.json) covers all 23 functions.
It has 317 rows for each float type: 79 cases that must give an error and 238 comparisons of values.

- The expected values come from a calculation with mpmath at 60 digits. A second, independent calculation checked them when the test data were made.
- A comparison with numpy in `float64` gives a coarse second check. Tests of mathematical properties give a third check.
- The error bound of each case is `k*eps*scale`, with `k` and the scale chosen for that case.
  Here `eps` is `2^-52` for `f64` and `2^-23` for `f32`.
- These bounds check the tested cases. They are not general error guarantees.
- The report gives the largest error of each function in units of `eps*scale`.
  The largest error against its allowed factor is 9.549 / 128 for `f64` and 7.634 / 64 for `f32`.
- The numpy comparison is not an independent SDP solution. The report has no comparison with an SDP solver.

## Sources

The code is new. It follows the mathematics of these methods:

- The diamond norm and the Choi representation: J. Watrous, *The Theory of Quantum Information*.
- Pauli twirl and gate fidelity: M. A. Nielsen and I. L. Chuang, *Quantum Computation and Quantum Information*.
- Discrimination of states and of unitary channels: C. W. Helstrom, *Quantum Detection and Estimation Theory*.
- The cyclic complex Jacobi method for eigenvalues: G. H. Golub and C. F. Van Loan, *Matrix Computations*.

The authors did not read these four books for this crate. Each citation has the value `none` in the column "Read" of the citation table in [PROVENANCE.md](https://github.com/ricemath/ricemath-diamond/blob/main/PROVENANCE.md).
The expected values came from mpmath 1.4.1 and numpy 2.5.5 (both BSD-3-Clause). Their source code was not read to write the Rust code.
[PROVENANCE.md](https://github.com/ricemath/ricemath-diamond/blob/main/PROVENANCE.md) and [NOTICE](https://github.com/ricemath/ricemath-diamond/blob/main/NOTICE) give the details.
They also record the shared files from `ricemath-qinfo` (MIT OR Apache-2.0, same copyright holder).

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](https://github.com/ricemath/ricemath-diamond/blob/main/Cargo.toml).

## Release notes

### ricemath-diamond 0.1.1 (2026-12-08)

- Version 0.1.1 of the crate on crates.io. The functions are the same as in 0.1.0.

### ricemath-diamond 0.1.0 (2026-12-07)

- First release. Diamond-norm math for `f32` and `f64` without an SDP solver. It has `no_std`, no allocation and no unsafe code. The only dependency is `libm`.
- Shared API: the sealed `Float` trait, `Complex`, `Error`, `DiamondBounds`, `MAX_DIM` and `VERSION`.
- 23 of the 37 functions are exported at the crate root. All 37 are exported from their modules.
- Accuracy: the results are compared with an independent high-precision calculation and with numpy.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-diamond/blob/main/CHANGELOG.md).

## Help

If you find a fault or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-diamond/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
