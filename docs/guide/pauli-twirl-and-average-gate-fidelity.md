# Compute Pauli twirls and average gate fidelity

Compute dimensionless Pauli error probabilities after a Pauli twirl, and average gate fidelity against the identity channel, from a quantum channel's Choi matrix.

## Twirl an identity channel and compute its fidelity

Put this body in a function returning `Result<(), Box<dyn core::error::Error>>`; it prints the result.

```rust
use ricemath_diamond::{Complex, average_gate_fidelity, choi_of_unitary, pauli_twirl};
use std::io::Write;
let one = Complex::<f64>::one();
let zero = Complex::zero();
let identity = [one, zero, zero, one];
let mut j = [zero; 16];
choi_of_unitary(2, &identity, &mut j)?;
let mut probabilities = [0.0_f64; 4];
pauli_twirl(1, &j, &mut probabilities)?;
let fidelity = average_gate_fidelity(2, &j)?;
assert!(probabilities.iter().zip([1.0, 0.0, 0.0, 0.0]).all(|(a, b)| (*a - b).abs() <= f64::EPSILON));
assert!((fidelity - 1.0).abs() <= f64::EPSILON);
writeln!(std::io::stdout(), "Pauli probabilities: {probabilities:?}; average fidelity: {fidelity}")?;
Ok(())
```

Twirling keeps the Pauli transfer matrix diagonal. With `d = 2^n`, `p_P = <<P|J|P>>/d^2`, where `|P>>` has entry `P[a][i]` at `i*d+a`. Average fidelity is `(d*F_pro+1)/(d+1)`, with process fidelity `F_pro = <<I|J|I>>/d^2`.

## Inputs

| Name | Unit | Valid range and checks | Outside it |
|---|---|---|---|
| `n` (twirl) | qubit count | 1 or 2; `d = 2^n` | `InvalidInput`, name `n` |
| `d` (fidelity) | dimension count | `1..=4` | `InvalidInput`, name `d` |
| `j` | dimensionless | Exactly `d^4` finite row-major Hermitian entries; input-first Choi convention | `InvalidInput`, name `j` |
| `out` | probability | At least `4^n` output entries | `InvalidInput`, name `out` |

Hermitian checks allow discrepancies up to `64*eps*m`, with `m` the largest absolute real or imaginary component; computation uses the lower triangle and real diagonal. Outputs use base-4 Pauli order I, X, Y, Z per qubit, with the first qubit most significant. Unused output entries stay unchanged.

## Handle errors

`pauli_twirl` returns `Result<(), Error>`; fidelity returns `Result<T, Error>`. Propagate errors with `?` and correct the named input on `InvalidInput`. Neither call returns `NoValue`. Keep a fallback for the non-exhaustive error enum.

## Accuracy

[Validation report](../validation-report.json), measured `worst` in `eps*scale` units:

| Function | f64 worst / k | f32 worst / k |
|---|---|---|
| `pauli_twirl` | 0.000 / 32 | 0.141 / 32 |
| `average_gate_fidelity` | 0.000 / 32 | 0.155 / 32 |

Here `k` is the largest fixture factor. Bounds are `k*eps*scale`, with `eps = 2^-52` for f64 or `2^-23` for f32 and scale `max(1, max|oracle output|, input 2-norm)` ([PLAN C9](../../PLAN.md#design-points)). Rounded zeros are not exactness claims; fixture checks are not universal error guarantees.

## Pitfalls

- Supply the unnormalized Choi matrix: trace `d` for a channel, not a trace-one density matrix. Complete positivity and trace preservation are assumed, not checked.
- Fidelity is against identity. For a target gate, supply the error channel relative to that target. Average fidelity alone is not a diamond distance.
- `pauli_channel_diamond` compares the resulting twirled channels; that distance need not equal the original channels' distance. Select `Complex<f32>` or `Complex<f64>` through the input.

## Related

See [build Choi matrices](choi-matrix-from-kraus-operators.md), [Pauli distances](pauli-depolarizing-diamond-distance.md), [Choi bounds](diamond-norm-bounds-from-choi-matrix.md), and [twirl and fidelity specifications](../../spec/twirl.yaml).
