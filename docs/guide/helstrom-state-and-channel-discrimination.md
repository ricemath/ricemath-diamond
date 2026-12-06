# Distinguish quantum states and unitary channels

Compute the dimensionless Helstrom success probability for distinguishing two quantum states, or the best discrimination probability for two unitary channels, with a prior probability.

## Compare orthogonal states and unitary channels

Put this body in a function returning `Result<(), Box<dyn core::error::Error>>`; it prints the result.

```rust
use ricemath_diamond::{Complex, helstrom_success, unitary_discrimination_from_phases, unitary_discrimination_qubit,};
use std::io::Write;
let one = Complex::<f64>::one();
let zero = Complex::zero();
let rho = [one, zero, zero, zero];
let sigma = [zero, zero, zero, one];
let prior = 0.5_f64;
let states = helstrom_success(2, prior, &rho, &sigma)?;
let identity = [one, zero, zero, one];
let z = [one, zero, zero, -one];
let channels = unitary_discrimination_qubit(prior, &identity, &z)?;
let phases = [0.0, core::f64::consts::PI];
let from_phases = unitary_discrimination_from_phases(prior, &phases)?;
assert!((states - 1.0).abs() <= f64::EPSILON);
assert!((channels - from_phases).abs() <= f64::EPSILON);
assert!((channels - 1.0).abs() <= f64::EPSILON);
writeln!(std::io::stdout(), "State success: {states}; channel success: {channels}")?;
Ok(())
```

The prior `w` weights `rho` or the first unitary channel; the second has probability `1-w`. Helstrom's state formula is `(1 + ||w*rho - (1-w)*sigma||_1)/2`, capped at one. Unitary channel calls optimize over inputs using the relative-unitary eigenphase arc. With equal priors, channel success is `(1 + diamond_distance/2)/2`.

## Inputs

| Name | Unit | Valid range and checks | Outside it |
|---|---|---|---|
| `d` (states) | dimension count | `1..=MAX_DIM = 16` | `InvalidInput`, name `d` |
| `prior` | probability | Finite in `[0,1]` | `InvalidInput`, name `prior` |
| `rho`, `sigma` | dimensionless | Exactly `d*d` finite row-major Hermitian entries | `InvalidInput` with that name |
| `phases` | radians | 1 to 16 finite eigenphases of `U^dagger V` | `InvalidInput`, name `phases` |
| `u`, `v` | dimensionless | Four finite row-major entries each; qubit unitaries within `2^-12` | `InvalidInput` with that name |

State Hermiticity tolerance is `64*eps*m`, with `m` the largest absolute real or imaginary component; computation uses the lower triangle and real diagonal. State positivity and trace one are the caller's responsibility.

## Handle errors

Calls return `Result<T, Error>`; propagate with `?`. Correct the named argument on `InvalidInput`. Only the state call can return `NoValue`, if Jacobi does not converge within 64 sweeps. Include a fallback for the non-exhaustive error enum.

## Accuracy

[Validation report](../validation-report.json), measured `worst` in `eps*scale` units:

| Function | f64 worst / k | f32 worst / k |
|---|---|---|
| `helstrom_success` | 0.500 / 32 | 0.495 / 32 |
| `unitary_discrimination_from_phases` | 0.313 / 32 | 0.202 / 32 |
| `unitary_discrimination_qubit` | 0.250 / 32 | 0.347 / 32 |

Here `k` is the largest fixture factor. Bounds are `k*eps*scale`, with `eps = 2^-52` for f64 or `2^-23` for f32 and scale `max(1, max|oracle output|, input 2-norm)`, excluding the leading prior ([PLAN C9](../../PLAN.md#design-points)). Fixture checks are not universal error guarantees.

## Pitfalls

- Equal states or equal channels give the larger prior, not necessarily one half. Priors zero and one give one for physical inputs.
- The state call uses fixed states. The unitary calls optimize over channel inputs; they do not accept general noisy channels. Use Choi bounds for those.
- Supply phases of `U^dagger V`, not the separate spectra of U and V. Global phase does not change a channel. Select f32 or f64 through your inputs; use f64 when small differences matter.

## Related

See [unitary diamond distances](unitary-channel-diamond-distance.md), [matrix norms](hermitian-eigenvalues-and-matrix-norms.md), [state specification](../../spec/norms.yaml), and [unitary discrimination specification](../../spec/discrim.yaml).
