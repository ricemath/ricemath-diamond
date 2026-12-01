# Compare Pauli and depolarizing noise by diamond distance

Compute dimensionless diamond distances for Pauli channels, diagonal Pauli transfer matrices (PTMs), and depolarizing noise with exact closed forms. Distances use the full diamond norm, without a factor of one half.

## Compare two noise models

Put this body in a function returning `Result<(), Box<dyn core::error::Error>>`; it prints the result.

```rust
use ricemath_diamond::{depolarizing_diamond, pauli_channel_diamond};
use std::io::Write;
// Dimensionless Pauli probabilities in I, X, Y, Z order; one qubit.
let identity = [1.0_f64, 0.0, 0.0, 0.0];
let bit_flip = [0.0, 1.0, 0.0, 0.0];
let distance = pauli_channel_diamond(1, &identity, &bit_flip)?;
// Dimension count 2; dimensionless depolarizing strengths.
let depolarizing = depolarizing_diamond(2, 0.0_f64, 1.0)?;
assert!((0.0..=2.0).contains(&distance));
writeln!(std::io::stdout(), "Pauli: {distance}; depolarizing: {depolarizing}")?;
Ok(())
```

`pauli_channel_diamond` sums `|p_P - q_P|`. For a signed Pauli-diagonal map, `pauli_diagonal_diamond` sums `|c_P|`. `qubit_ptm_diamond` takes the three diagonal entries for X, Y, Z. Depolarizing distance is `2*|p-q|*(d*d-1)/(d*d)`.

## Inputs

| Name | Unit | Valid range and checks | Outside it |
|---|---|---|---|
| `n` | qubit count | 1 to 4 for Pauli coefficient/probability calls | `InvalidInput`, name `n` |
| `c` | dimensionless | Exactly `4^n` finite signed coefficients | `InvalidInput`, name `c` |
| `p`, `q` (Pauli) | probability | Exactly `4^n` finite entries in `[0,1]` each | `InvalidInput`, name `p` or `q` |
| `a`, `b` (PTM) | dimensionless | Exactly 3 finite entries each | `InvalidInput`, name `a` or `b` |
| `d` | dimension count | 1 to `MAX_DIM = 16` | `InvalidInput`, name `d` |
| `p`, `q` (depolarizing) | dimensionless | Finite strengths | `InvalidInput`, name `p` or `q` |

## Handle errors

Propagate `Result<T, Error>` with `?`. For `Error::InvalidInput { name, reason }`, correct the named input. These functions do not return `NoValue`. Keep a fallback when matching the non-exhaustive `Error` enum.

## Accuracy

[Validation report](../validation-report.json), measured `worst` in `eps*scale` units:

| Function | f64 worst / k | f32 worst / k |
|---|---|---|
| `pauli_diagonal_diamond` | 0.000 / 32 | 0.915 / 32 |
| `pauli_channel_diamond` | 0.000 / 32 | 1.083 / 32 |
| `qubit_ptm_diamond` | 0.000 / 32 | 0.438 / 32 |
| `depolarizing_diamond` | 0.000 / 32 | 0.170 / 32 |

Here `k` is the largest fixture factor for the function. Fixture bounds are `k*eps*scale`; `eps` is `2^-52` for f64 and `2^-23` for f32. Scale is `max(1, max|oracle output|, input 2-norm)` ([PLAN C9](../../PLAN.md#design-points)). Rounded zero measurements do not imply exact floating-point arithmetic; these are not universal error guarantees.

## Pitfalls

- Depolarizing means `rho -> (1-p)*rho + p*Tr(rho)*I/d`. Other strength conventions give different distances. For `d = 1` the formula gives zero.
- Pauli weights are checked individually, not for sum one. Ensure normalized probabilities yourself. PTM diagonals and depolarizing strengths are checked only for finiteness; physicality is your responsibility.
- These PTM formulas apply only to diagonal channels. Use Choi bounds for other channels. f32 can round away small differences between nearly equal inputs; use f64 when needed.

## Related

See [unitary distances](unitary-channel-diamond-distance.md), [Choi bounds](diamond-norm-bounds-from-choi-matrix.md), [Pauli specifications](../../spec/pauli.yaml), and [`pauli_twirl`](../../spec/twirl.yaml) for reducing a channel to Pauli probabilities.
