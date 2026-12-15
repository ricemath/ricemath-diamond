# Batch benchmarks

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64, with AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
These measurements use the release profile and the `std` and `simd` features.
The selected kernel was `avx2`. NEON speed was not measured.

Run this command from the repository root to repeat the measurements:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --features simd --bench batch -- --ignored --nocapture
```

The program uses the Rust test harness. It needs no new dependency.
It measures each batch function for `f32` and `f64`.
Each cell is the median of seven samples, in nanoseconds per element.
Each sample processes at least 200,000 elements, in complete batches.
Each path has one warm-up call. Input and output arrays are allocated before timing.
The timer includes input checks and output writes. It excludes array allocation.
Black boxes keep the inputs and outputs visible to the compiler.
The scalar loop calls each scalar function through a function pointer.
The scalar batch uses `force_scalar_kernel(true)` in the same binary.
The SIMD batch uses `force_scalar_kernel(false)`.
The program checks output bits against the scalar results before each batch timing.

All inputs are finite and in the interval from 0 to 1.
For lane `i`, `p = (i % 127) / 128` and `q = ((17*i + 11) % 127) / 128`.
The dimension is 2. The discrimination prior is 0.375.
Error lanes and other dimensions can have different costs.

| Function | Type | Elements | Scalar loop ns/element | Scalar batch ns/element | SIMD batch ns/element |
|---|---|---|---|---|---|
| `depolarizing_diamond_batch` | f32 | 64 | 17.302 | 15.905 | 9.144 |
| `depolarizing_diamond_batch` | f32 | 1000 | 16.683 | 14.933 | 8.014 |
| `depolarizing_diamond_batch` | f32 | 100000 | 13.517 | 11.037 | 5.701 |
| `dephasing_diamond_batch` | f32 | 64 | 14.261 | 8.604 | 5.928 |
| `dephasing_diamond_batch` | f32 | 1000 | 13.945 | 9.992 | 5.071 |
| `dephasing_diamond_batch` | f32 | 100000 | 13.397 | 9.957 | 5.180 |
| `depolarizing_discrimination_batch` | f32 | 64 | 19.094 | 15.485 | 8.634 |
| `depolarizing_discrimination_batch` | f32 | 1000 | 18.956 | 15.131 | 8.267 |
| `depolarizing_discrimination_batch` | f32 | 100000 | 19.118 | 15.106 | 8.329 |
| `depolarizing_diamond_batch` | f64 | 64 | 12.709 | 7.375 | 8.069 |
| `depolarizing_diamond_batch` | f64 | 1000 | 12.935 | 8.593 | 7.815 |
| `depolarizing_diamond_batch` | f64 | 100000 | 13.261 | 9.116 | 8.073 |
| `dephasing_diamond_batch` | f64 | 64 | 12.643 | 14.491 | 11.560 |
| `dephasing_diamond_batch` | f64 | 1000 | 17.380 | 13.945 | 10.954 |
| `dephasing_diamond_batch` | f64 | 100000 | 13.344 | 9.130 | 8.022 |
| `depolarizing_discrimination_batch` | f64 | 64 | 20.037 | 18.734 | 20.354 |
| `depolarizing_discrimination_batch` | f64 | 1000 | 31.122 | 16.975 | 16.737 |
| `depolarizing_discrimination_batch` | f64 | 100000 | 18.975 | 17.595 | 14.824 |

The gain is modest for several `f64` cases. At 64 elements, the SIMD batch
is slower than the scalar batch for depolarizing distance and discrimination.
At 100,000 elements, SIMD discrimination in `f64` is about 1.19 times as fast
as the scalar batch. A vector width does not promise the same speed gain.
These are elapsed-time samples. Processor load and clock speed can change them.
The table test checks the format and coverage; it sets no speed threshold.

To check the document and README without timing, run:

```sh
nice -n 10 cargo test --offline --locked -j 2 --features simd --bench batch
```
