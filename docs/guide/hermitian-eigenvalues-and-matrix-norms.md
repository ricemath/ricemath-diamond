# Compute Hermitian eigenvalues, matrix norms, and square roots

Compute Hermitian eigenvalues, eigenvectors, trace norms, operator (spectral) norms, and positive semidefinite matrix square roots with the cyclic complex Jacobi method. Eigenvalues and norms retain matrix units; square roots have the square root of those units.

## Decompose a matrix and compute its norms

Put this body in a function returning `Result<(), Box<dyn core::error::Error>>`; it prints the result.

```rust
use ricemath_diamond::{Complex, hermitian_eigen, hermitian_eigenvalues, operator_norm, psd_sqrt, trace_norm,};
use std::io::Write;
let zero = Complex::<f64>::zero();
let a = [Complex::real(1.0), zero, zero, Complex::real(4.0)];
let mut values = [0.0; 2];
let mut spectrum = [0.0; 2];
let mut vectors = [zero; 4];
let mut root = [zero; 4];
hermitian_eigen(2, &a, &mut values, &mut vectors)?;
hermitian_eigenvalues(2, &a, &mut spectrum)?;
psd_sqrt(2, &a, &mut root)?;
let trace = trace_norm(2, &a)?;
let operator = operator_norm(2, &a)?;
assert!(values.iter().zip(spectrum).all(|(a, b)| (*a - b).abs() <= f64::EPSILON));
assert!(trace >= operator);
assert!(root.iter().zip([1.0, 0.0, 0.0, 2.0]).all(|(a, b)| (*a - Complex::real(b)).abs() <= f64::EPSILON));
writeln!(std::io::stdout(), "Eigenvalues: {values:?}; trace norm: {trace}; operator norm: {operator}")?;
Ok(())
```

Eigenvalues are ascending. `hermitian_eigen` writes eigenvectors as columns of a row-major matrix. Use `hermitian_eigenvalues` when only the spectrum is needed. The trace norm sums absolute eigenvalues; the operator norm takes their largest absolute value.

## Inputs

| Name | Unit | Valid range and checks | Outside it |
|---|---|---|---|
| `d` | dimension count | `1..=MAX_DIM = 16` | `InvalidInput`, name `d` |
| `a` | matrix units | Exactly `d*d` finite row-major Hermitian entries | `InvalidInput`, name `a` |
| `values` | matrix units | At least `d` output entries | `InvalidInput`, name `values` |
| `vectors` | dimensionless | At least `d*d` output entries | `InvalidInput`, name `vectors` |
| `out` (square root) | square root of matrix units | At least `d*d` output entries | `InvalidInput`, name `out` |

Hermitian checks allow discrepancies up to `64*eps*m`, with `m` the largest absolute real or imaginary component; computation uses the lower triangle and real diagonal. `psd_sqrt` treats eigenvalues in `[-c,c]` as zero, with `c = 8*d*eps*max|lambda|`; values below `-c` give `InvalidInput`, name `a`.

## Handle errors

Eigen and square-root calls return `Result<(), Error>`; norms return `Result<T, Error>`. Propagate errors with `?`. Correct the named input on `InvalidInput`. `NoValue` means Jacobi did not converge within 64 sweeps. Keep a fallback when matching the non-exhaustive error enum.

## Accuracy

[Validation report](../validation-report.json), measured `worst` in `eps*scale` units:

| Function | f64 worst / k | f32 worst / k |
|---|---|---|
| `hermitian_eigenvalues` | 1.348 / 32 | 1.563 / 32 |
| `hermitian_eigen` | 0.822 / 32 | 0.667 / 32 |
| `psd_sqrt` | 3.500 / 32 | 2.721 / 32 |
| `trace_norm` | 1.835 / 32 | 0.929 / 32 |
| `operator_norm` | 0.935 / 32 | 1.928 / 32 |

Here `k` is the largest fixture factor. Bounds are `k*eps*scale`, with `eps = 2^-52` for f64 or `2^-23` for f32 and scale `max(1, max|oracle output|, input 2-norm)` ([PLAN C9](../../PLAN.md#design-points)). Fixture checks are not universal error guarantees.

## Pitfalls

- Norms accept indefinite Hermitian matrices; square roots require positive semidefiniteness within the cutoff. These calls do not compute a general non-Hermitian matrix norm.
- Eigenvector phases and bases of degenerate eigenspaces are not unique. Compare residuals and orthogonality, rather than individual entries. Unused output tails stay unchanged.
- Select `Complex<f32>` or `Complex<f64>` through the input. The cutoff depends on that type's epsilon.

## Related

See [state discrimination](helstrom-state-and-channel-discrimination.md), [Choi bounds](diamond-norm-bounds-from-choi-matrix.md), [eigen specifications](../../spec/eigen.yaml), and [norm specifications](../../spec/norms.yaml).
