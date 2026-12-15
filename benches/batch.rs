//! Dependency-free batch timings and checks of the SIMD user documents.

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

use std::fs;

const FUNCTIONS: [&str; 3] = [
    "depolarizing_diamond_batch",
    "dephasing_diamond_batch",
    "depolarizing_discrimination_batch",
];
const HEADER: &str = "| Function | Type | Elements | Scalar loop ns/element | Scalar batch ns/element | SIMD batch ns/element |";

#[test]
fn benchmark_document_has_all_measurements() -> Result<(), std::io::Error> {
    // Given the document, when its table is read, then every function has all three timings.
    let doc = fs::read_to_string("docs/benchmarks.md")?;
    assert!(doc.contains(HEADER));
    assert!(
        doc.contains("cargo test --offline --locked -j 2 --release --features simd --bench batch")
    );
    assert!(doc.contains("Processor family:") && doc.contains("Compiler:"));
    let rows: Vec<Vec<&str>> = doc
        .lines()
        .filter(|line| line.starts_with("| `"))
        .map(|line| line.split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), 18);
    for function in FUNCTIONS {
        for kind in ["f32", "f64"] {
            for size in ["64", "1000", "100000"] {
                let matching: Vec<_> = rows
                    .iter()
                    .filter(|row| {
                        row.get(1) == Some(&format!("`{function}`").as_str())
                            && row.get(2) == Some(&kind)
                            && row.get(3) == Some(&size)
                    })
                    .collect();
                assert_eq!(matching.len(), 1, "{function} {kind} {size}");
                let Some(row) = matching.first() else {
                    return Err(std::io::Error::other("missing timing row"));
                };
                assert_eq!(row.len(), 8);
                for value in row.iter().skip(4).take(3) {
                    let timing = value.parse::<f64>().unwrap_or_default();
                    assert!(timing.is_finite() && timing > 0.0, "bad timing {value}");
                }
            }
        }
    }
    Ok(())
}

#[test]
fn readme_explains_simd_and_equal_bits() -> Result<(), std::io::Error> {
    // Given the README, when it is read, then it enables SIMD and states the bit guarantee.
    let doc = fs::read_to_string("README.md")?;
    assert!(doc.contains("features = [\"simd\"]"));
    assert!(doc.contains("same bits as the scalar function"));
    assert!(doc.contains("AVX2") && doc.contains("NEON"));
    assert!(doc.contains("docs/benchmarks.md"));
    Ok(())
}

#[cfg(feature = "simd")]
mod timing {
    use core::hint::black_box;
    use ricemath_diamond::{Error, Float, batch, discrim, pauli};
    use std::io::{self, Write};
    use std::time::Instant;

    type Lane<T> = Result<T, Error>;
    type Scalar<T> = fn(T, T) -> Lane<T>;
    type Batch<T> = fn(&[T], &[T], &mut [Lane<T>]) -> Result<(), batch::BatchError>;

    fn measure(mut run: impl FnMut(), repeats: u32, size: u32) -> f64 {
        run();
        let mut samples = [0.0_f64; 7];
        for sample in &mut samples {
            let start = Instant::now();
            for _ in 0..repeats {
                run();
            }
            *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(repeats) / f64::from(size);
        }
        samples.sort_by(f64::total_cmp);
        samples.get(3).copied().unwrap_or_default()
    }

    fn suite<T: Float>(kind: &str, writer: &mut impl Write) -> io::Result<()> {
        let cases: [(Scalar<T>, Batch<T>); 3] = [
            (
                |a, b| pauli::depolarizing_diamond(2, a, b),
                |p, q, out| batch::depolarizing_diamond_batch(2, p, q, out),
            ),
            (
                |a, b| pauli::dephasing_diamond(2, a, b),
                |p, q, out| batch::dephasing_diamond_batch(2, p, q, out),
            ),
            (
                |a, b| discrim::depolarizing_discrimination(T::from_f64(0.375), 2, a, b),
                |p, q, out| {
                    batch::depolarizing_discrimination_batch(T::from_f64(0.375), 2, p, q, out)
                },
            ),
        ];
        for (name, (scalar, vector)) in super::FUNCTIONS.into_iter().zip(cases) {
            for size in [64_u32, 1000, 100_000] {
                let len = usize::try_from(size).map_err(io::Error::other)?;
                let p: Vec<T> = (0..len)
                    .map(|i| T::from_usize(i % 127) / T::from_usize(128))
                    .collect();
                let q: Vec<T> = (0..len)
                    .map(|i| T::from_usize((i * 17 + 11) % 127) / T::from_usize(128))
                    .collect();
                let expected: Vec<_> = p.iter().zip(&q).map(|(&a, &b)| scalar(a, b)).collect();
                let mut out = vec![Ok(T::ZERO); len];
                let repeats = (200_000 / size).max(1);
                let loop_ns = measure(
                    || {
                        for ((&a, &b), dest) in
                            black_box(&p).iter().zip(black_box(&q)).zip(&mut out)
                        {
                            *dest = scalar(a, b);
                        }
                        black_box(&out);
                    },
                    repeats,
                    size,
                );
                let mut timings = [0.0; 2];
                for (forced, timing) in [true, false].into_iter().zip(&mut timings) {
                    batch::force_scalar_kernel(forced);
                    assert!(vector(&p, &q, &mut out).is_ok());
                    for (actual, reference) in out.iter().zip(&expected) {
                        assert_eq!(
                            actual.map(|v| v.to_f64().to_bits()),
                            reference.map(|v| v.to_f64().to_bits())
                        );
                    }
                    *timing = measure(
                        || {
                            assert!(
                                vector(black_box(&p), black_box(&q), black_box(&mut out)).is_ok()
                            );
                            black_box(&out);
                        },
                        repeats,
                        size,
                    );
                }
                let [scalar_ns, simd_ns] = timings;
                writeln!(
                    writer,
                    "| `{name}` | {kind} | {size} | {loop_ns:.3} | {scalar_ns:.3} | {simd_ns:.3} |"
                )?;
            }
        }
        batch::force_scalar_kernel(false);
        Ok(())
    }

    #[test]
    #[ignore = "explicit release-mode measurement; normal tests check the documents"]
    fn measure_batches() -> io::Result<()> {
        batch::force_scalar_kernel(false);
        assert_ne!(
            batch::batch_kernel(),
            "scalar",
            "SIMD processor required for this table"
        );
        let mut writer = io::stdout().lock();
        writeln!(writer, "Kernel: {}", batch::batch_kernel())?;
        writeln!(writer, "{}", super::HEADER)?;
        writeln!(writer, "|---|---|---|---|---|---|")?;
        suite::<f32>("f32", &mut writer)?;
        suite::<f64>("f64", &mut writer)
    }
}
