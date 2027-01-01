# Methods of src/uncertain.rs

These wrappers define first-order propagation for independent measured inputs. They evaluate the
existing plain function once for the reported value. They do not supply a new derivation of the
plain channel formulas, whose source gaps remain recorded under their own names. No outside source
text was read for the propagation rule supplied in the task.

Derivation: write each input as `x_i + e_i`. The linear term of the plain function is
`sum_i (df/dx_i) e_i`. Independent errors have zero cross covariance, hence its variance is
`sum_i (df/dx_i)^2 s_i^2`. Accumulating `hypot` of the slope times each input standard deviation
computes its square root without forming squares that could overflow. The numerical slope helper
compares both sides and two step widths, using a one-sided estimate at a domain boundary. A slope
that fails these checks yields an unavailable error. Zero standard deviations require no slope.
This is a local first-order approximation, not a guarantee for large errors or correlated inputs.

## depolarizing_discrimination_u

`prior`, `p` and `q` are measured dimensionless inputs; dimension `d` is exact. The value is the
unchanged result of `depolarizing_discrimination`. In the `d=2`, `c0>0`, `c1<0` region of its
absolute-value expression, the result is `prior - 3 prior p/4 + 3(1-prior)q/4`. Its derivatives are
`1 - 3(p+q)/4`, `-3 prior/4` and `3(1-prior)/4`; tests use these independently of the slope helper.

## depolarizing_diamond_u

`p` and `q` are measured dimensionless inputs; dimension `d` is exact. The plain value is unchanged.
For `p != q`, the two derivative magnitudes of `2 |p-q| (d^2-1)/d^2` are `2(d^2-1)/d^2`.
The independent-input standard deviation is therefore that factor times `hypot(s_p, s_q)`.
For `d=1` the function is constant. For other dimensions a measured corner gives an error.

## dephasing_diamond_u

`p` and `q` are measured dimensionless inputs; dimension `d` is exact. The plain value is unchanged.
For `p != q`, the two derivative magnitudes of `2 |p-q| (d-1)/d` are `2(d-1)/d`.
The independent-input standard deviation is therefore that factor times `hypot(s_p, s_q)`.
For `d=1` the function is constant. For other dimensions a measured corner gives an error.

Precision: the value is the plain f64 result bit for bit. The tests in `tests/uncertain.rs` bound
relative deviation errors by `1e-6` against the derivatives above, in both orders of `p` and `q`
and for multiple dimensions. They also check zero uncertainty, invalid inputs and domain boundaries.

## pauli_channel_diamond_u

The measured inputs are two lists of dimensionless Pauli weights; the qubit count is exact.
The plain value is computed by `pauli_channel_diamond` in the same summation order.
For each nonzero difference, differentiating `|p_i-q_i|` gives opposite signs with magnitude one.
Independent-input variance is therefore `sum_i (s_p_i^2 + s_q_i^2)`, accumulated with `libm::hypot`.
An uncertain weight at a tie has no single derivative and gives an unavailable error; an exact
tie contributes no variance. A non-finite combined deviation is also unavailable. An interval
of two standard deviations outside `[0, 1]` gives a near-limit warning, first for `p`, then `q`.
Normalized weight errors may be correlated; the independent-input form does not model them.
No outside source was read: the derivative follows directly from the existing sum definition.

Precision: `tests/uncertain_pauli_channel.rs` compares value bits to the plain function and bounds
relative error by `1e-6` against the analytic derivative for all supported qubit counts. It also
checks exact and uncertain ties, mixed exact inputs, invalid input order, domain limits and overflow.

## pauli_diagonal_diamond_u

The norm is `sum_i |c_i|`; for nonzero coefficients each derivative has magnitude one.
For independent coefficients the variance is `sum_i s_i^2`. An uncertain zero has no
single derivative; an exact zero contributes no variance. The value calls the plain function.

## weyl_channel_diamond_u

The distance is `sum_i |p_i-q_i|`; each derivative away from a tie has magnitude one.
The independent-input variance is `sum_i (s_p_i^2+s_q_i^2)`. Uncertain ties are unavailable;
exact ties are accepted. A two-standard-deviation interval beyond `[0, 1]` gives a warning.
Normalized weights may be correlated; this independent-input form does not model that covariance.

## qubit_ptm_diamond_u

Six independent real diagonal entries form fixed arrays for the plain function. Checked
numerical slopes propagate their deviations. In the linear piece with differences `(0.6, 0.2, 0.1)`
the distance equals the first difference, so its only nonzero derivatives are `+1` and `-1`.
In the piece with differences `(0.3, 0.2, 0.2)` all six derivative magnitudes are one half.

Precision: all three values preserve the plain f64 result bits. Tests in
`tests/uncertain_rest_3.rs` compare standard deviations with these analytic derivatives at
relative tolerance `1e-6`, and cover exact inputs, corners, invalid inputs and domain limits.
No outside source was read; these derivatives follow from the existing definitions.
