# Bound a channel diamond norm from its Choi matrix

Compute dimensionless lower and upper diamond-norm bounds for a Hermiticity-preserving quantum map from its Choi matrix, or diamond-distance bounds for two channels. General maps return an interval, with no SDP solver.

## Bound an identity channel and its distance to Pauli X

Put this body in a function returning `Result<(), Box<dyn core::error::Error>>`; it prints the result.

```rust
use ricemath_diamond::{Complex, choi_of_unitary, diamond_bounds, diamond_distance_bounds};
use std::io::Write;
let one = Complex::<f64>::one();
let zero = Complex::zero();
let identity = [one, zero, zero, one];
let x = [zero, one, one, zero];
// Dimensionless, input-first Choi matrices for two qubit channels.
let mut j_identity = [zero; 16];
let mut j_x = [zero; 16];
choi_of_unitary(2, &identity, &mut j_identity)?;
choi_of_unitary(2, &x, &mut j_x)?;
let norm = diamond_bounds(2, 2, &j_identity)?;
let distance = diamond_distance_bounds(2, 2, &j_identity, &j_x)?;
assert!(norm.lower <= norm.upper);
assert!(distance.lower <= distance.upper);
writeln!(std::io::stdout(), "Norm: {norm:?}; distance: {distance:?}")?;
Ok(())
```

The bounds are `lower = ||J||_1/d_in` and `upper = max(lambda_max(Tr_out |J|), lower)`, using the cyclic complex Jacobi method. Distance bounds apply them to `J1-J2`. They meet mathematically for Pauli-diagonal maps and `d_in = 1`; floating-point results can differ by rounding.

## Inputs

All matrix entries and results are dimensionless for quantum channels; let `D = d_in*d_out`.

| Name | Unit | Valid range and checks | Outside it |
|---|---|---|---|
| `d_in`, `d_out` | dimension counts | Each in `1..=16`, product at most `MAX_DIM = 16` | `InvalidInput`; product failure names `d_out` |
| `j`, or `j1`, `j2` | dimensionless | Exactly `D*D` finite row-major entries; Hermitian | `InvalidInput` with that name |

Hermitian discrepancies may be at most `64*eps*m`, where `m` is the largest absolute real or imaginary component. Computation then uses the lower triangle and real diagonal. Use input-first Choi index `i*d_out + a`.

## Handle errors

Propagate `Result<DiamondBounds<T>, Error>` with `?`. On `Error::InvalidInput { name, reason }`, correct the named argument. `Error::NoValue { reason }` means Jacobi did not converge within 64 sweeps; report failure instead of treating it as a norm. Include a fallback when matching non-exhaustive `Error`.

## Accuracy

[Validation report](../validation-report.json), measured `worst` in `eps*scale` units:

| Function | f64 worst / k | f32 worst / k |
|---|---|---|
| `diamond_bounds` | 9.549 / 128 | 7.634 / 64 |
| `diamond_distance_bounds` | 7.071 / 64 | 6.868 / 64 |

Here `k` is the largest fixture factor for the function. Fixture bounds are `k*eps*scale`; `eps` is `2^-52` for f64 and `2^-23` for f32. Scale is `max(1, max|oracle output|, input 2-norm)` ([PLAN C9](../../PLAN.md#design-points)). These fixture measurements are not universal error guarantees or certified rounding enclosures.

## Pitfalls

- The gap `upper-lower` describes the mathematical bound gap, not floating-point error. Do not report the lower value as an exact general diamond norm.
- Bounds check Hermiticity, not complete positivity or trace preservation. An arbitrary accepted Choi matrix need not describe a physical channel.
- f32 has larger epsilon; subtraction of nearly equal Choi matrices can lose small channel differences. Use f64 when needed. Zero maps and dimensions equal to one are valid edge cases.
- To improve a lower bound with a chosen input, use `diamond_lower_at` (reference state) or `diamond_lower_product` (normalized ket); see their separate input rules in the witness spec.

## Related

See [build Choi matrices](choi-matrix-from-kraus-operators.md), [exact Pauli distances](pauli-depolarizing-diamond-distance.md), [bounds specifications](../../spec/bounds.yaml), and [chosen-input lower bounds](../../spec/witness.yaml).
