# Methods of src/batch/kernel.rs

## batch_kernel

Calculates: the name of the lane kernel that the batch functions use. It returns a text, not a number.

Steps the code does: with the cargo feature `simd` on, it asks `crate::simd::avx2()`; when that is true it returns `"avx2"`. Then it asks `crate::simd::neon()`; when that is true it returns `"neon"`. Otherwise, and always without the feature, it returns `"scalar"`. The scalar kernel is also chosen when `force_scalar_kernel(true)` was called, because the processor checks then answer false.

Range and errors: none; it cannot fail.

Source: a definition in this repository; no outside source.

## force_scalar_kernel

Calculates: nothing. It sets a global switch that makes the processor checks of `batch_kernel` answer false (`true`) or lets the processor decide (`false`).

Steps the code does: one call, `crate::simd::force_scalar(on)`. It exists only with the cargo feature `simd`.

Range and errors: none; the setting is global and is meant for tests that compare the scalar and the SIMD kernels.

Source: a definition in this repository; no outside source.
