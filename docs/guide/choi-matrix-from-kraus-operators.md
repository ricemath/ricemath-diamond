# Build Choi matrices from Kraus operators

Build a dimensionless quantum channel Choi matrix from Kraus operators, then take the output partial trace to check trace preservation. The convention is input first: `J = sum_ij |i><j| tensor Phi(|i><j|)`.

## Build and check an identity channel

Put this body in a function returning `Result<(), Box<dyn core::error::Error>>`; it prints the result.

```rust
use ricemath_diamond::{Complex, choi_from_kraus, choi_of_unitary, choi_output_trace};
use std::io::Write;
// One dimensionless 2 by 2 Kraus operator: the identity channel.
let one = Complex::<f64>::one();
let zero = Complex::zero();
let kraus = [one, zero, zero, one];
let mut choi = [zero; 16];
choi_from_kraus(2, 2, &kraus, &mut choi)?;
let mut unitary_choi = [zero; 16];
choi_of_unitary(2, &kraus, &mut unitary_choi)?;
assert!(choi.iter().zip(unitary_choi).all(|(a, b)| (*a - b).abs() <= f64::EPSILON));
let mut output_trace = [zero; 4];
choi_output_trace(2, 2, &choi, &mut output_trace)?;
assert!(output_trace.iter().zip(kraus).all(|(a, b)| (*a - b).abs() <= f64::EPSILON));
writeln!(std::io::stdout(), "Choi: {choi:?}; output trace: {output_trace:?}")?;
Ok(())
```

For a trace-preserving channel the output partial trace is the input identity matrix. `choi_of_unitary` constructs the same Choi matrix directly from a unitary.

## Inputs

Let `D = d_in*d_out`. Every matrix slice is row-major.

| Name | Unit | Valid range and checks | Outside it |
|---|---|---|---|
| `d_in`, `d_out` | dimension counts | Each in `1..=16`, product at most `MAX_DIM = 16` | `InvalidInput`; product failure names `d_out` |
| `kraus` | dimensionless for channels | Nonempty multiple of `D` finite entries; consecutive `d_out` by `d_in` blocks | `InvalidInput`, name `kraus` |
| `d`, `u` (unitary form) | count; dimensionless | `d` in `1..=4`; exactly `d*d` finite entries; unitarity within `2^-12` | `InvalidInput`, name `d` or `u` |
| `j` (partial trace) | dimensionless for channels | Exactly `D*D` finite entries; need not be Hermitian | `InvalidInput`, name `j` |
| `out` | output matrix units | At least `D*D` entries for construction, `d_in*d_in` for partial trace | `InvalidInput`, name `out` |

## Handle errors

Calls return `Result<(), Error>` and fill your output slices. Propagate errors with `?`. For `Error::InvalidInput { name, reason }`, correct dimensions, lengths or entries. These calls do not return `NoValue`. Include a fallback when matching non-exhaustive `Error`.

## Accuracy

[Validation report](../validation-report.json), measured `worst` in `eps*scale` units:

| Function | f64 worst / k | f32 worst / k |
|---|---|---|
| `choi_from_kraus` | 0.289 / 32 | 0.352 / 32 |
| `choi_of_unitary` | 0.000 / 32 | 0.259 / 32 |
| `choi_output_trace` | 0.000 / 32 | 0.172 / 32 |

Here `k` is the largest fixture factor for the function. Fixture bounds are `k*eps*scale`; `eps` is `2^-52` for f64 and `2^-23` for f32. Scale is `max(1, max|oracle output|, input 2-norm)` ([PLAN C9](../../PLAN.md#design-points)). These fixture measurements are not universal error guarantees.

## Pitfalls

- A joint row index is `i*d_out + a`, with input index `i` and output index `a`. Do not swap systems or divide this Choi matrix by `d_in`.
- Kraus construction does not check trace preservation. Check `Tr_out J` against identity with a floating-point tolerance. For a channel, `Tr J = d_in`, not one.
- Output entries beyond the required length remain unchanged. Use `Complex<f32>` for f32 or `Complex<f64>` for f64; rounding affects sums of Kraus contributions.

## Related

See [diamond bounds from Choi matrices](diamond-norm-bounds-from-choi-matrix.md), [unitary distances](unitary-channel-diamond-distance.md), and [Choi specifications](../../spec/choi.yaml).
