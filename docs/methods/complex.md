# Methods of src/complex.rs

## complex

`Complex<T>` is a pair `(re, im)` of floats of type `T`. All methods are definitions of the usual operations on `z = re + i im`; no outside source is needed.

- `new(re, im)`: the pair itself.
- `real(re)`: `(re, 0)`.
- `zero()`: `(0, 0)`. `one()`: `(1, 0)`.
- `conj(z)`: `(re, -im)`.
- `norm_sqr(z)`: `re*re + im*im` (units: the square of the unit of `z`). It does no square root, so it does not overflow earlier than the products do.
- `abs(z)`: the modulus `sqrt(re^2 + im^2)`, computed with the `hypot` function of the `Float` trait, which avoids an overflow of the squares.
- `scale(z, s)`: `(re * s, im * s)`.
- `is_finite(z)`: true when `re` and `im` are both finite.

Range and errors: no method returns an error. A non-finite input gives a non-finite or NaN output by the rules of the float type.
