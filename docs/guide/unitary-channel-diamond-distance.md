# Compare unitary quantum gates by diamond distance

Compute the dimensionless diamond-norm distance of two unitary quantum channels from eigenphases in radians or two qubit matrices. The result is the full norm, without a factor of one half.

## Compare identity with a Pauli Z gate

Put this body in a function returning `Result<(), Box<dyn core::error::Error>>`; it prints the result.

```rust
use ricemath_diamond::{Complex, unitary_diamond_from_phases, unitary_diamond_qubit};
use std::io::Write;
// Eigenphases of U^dagger V, in radians: identity versus Pauli Z.
let phases = [0.0_f64, core::f64::consts::PI];
let distance = unitary_diamond_from_phases(&phases)?;
let one = Complex::<f64>::one();
let zero = Complex::zero();
let identity = [one, zero, zero, one];
let z = [one, zero, zero, -one];
let matrix_distance = unitary_diamond_qubit(&identity, &z)?;
assert!((distance - matrix_distance).abs() <= f64::EPSILON);
writeln!(std::io::stdout(), "Full diamond distance: {distance}")?;
Ok(())
```

The shortest-arc method gives `2*sin(a/2)` for arc length `a < pi`, otherwise `2`. Equal phases give zero. The qubit matrix form uses the eigenvalue gap of `U^dagger V`.

## Inputs

| Name | Unit | Valid range and checks | Outside it |
|---|---|---|---|
| `phases` | rad | 1 to `MAX_DIM = 16` finite eigenphases of `U^dagger V` | `InvalidInput`, name `phases` |
| `u`, `v` | dimensionless | Exactly 4 finite row-major entries each; unitarity within `2^-12` per entry of `U^dagger U - I` | `InvalidInput`, name `u` or `v` |

## Handle errors

Both calls return `Result<T, Error>`; propagate errors with `?`, as above. On `Error::InvalidInput { name, reason }`, correct the named input. These closed forms do not return `NoValue`. Match other error variants with a fallback because `Error` is non-exhaustive.

## Accuracy

[Validation report](../validation-report.json), measured `worst` in `eps*scale` units:

| Function | f64 worst / k | f32 worst / k |
|---|---|---|
| `unitary_diamond_from_phases` | 0.285 / 32 | 2.277 / 32 |
| `unitary_diamond_qubit` | 0.500 / 32 | 0.471 / 32 |

Here `k` is the largest fixture factor for the function. Fixture bounds are `k*eps*scale`; `eps` is `2^-52` for f64 and `2^-23` for f32. Scale is `max(1, max|oracle output|, input 2-norm)` ([PLAN C9](../../PLAN.md#design-points)). These fixture measurements are not universal error guarantees.

## Pitfalls

- Supply radians, not degrees, and eigenphases of `U^dagger V`, not of each gate separately. Above dimension two, compute these phases yourself; this crate has no unitary eigen solver.
- Phase reduction modulo `2*pi` occurs in the chosen float type. Error grows with phase magnitude; prefer f64 when f32 cannot resolve a small gap.
- A global phase does not change a channel. Near-equal gates and arcs near `pi` are fixture cases; do not replace the method with a cancellation-prone `1 - cos(a/2)^2` formula.

## Related

See [Pauli noise distances](pauli-depolarizing-diamond-distance.md), [Choi bounds](diamond-norm-bounds-from-choi-matrix.md), [unitary specifications](../../spec/unitary.yaml), and [`unitary_discrimination_from_phases` / `unitary_discrimination_qubit`](../../spec/discrim.yaml) for optimal discrimination with a prior.
