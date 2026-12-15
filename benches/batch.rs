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
    assert!(doc.contains("cargo test --offline --locked -j 2 --release --features simd --bench batch"));
    assert!(doc.contains("Processor family:") && doc.contains("Compiler:"));
    let rows: Vec<Vec<&str>> = doc.lines().filter(|line| line.starts_with("| `"))
        .map(|line| line.split('|').map(str::trim).collect()).collect();
    assert_eq!(rows.len(), 18);
    for function in FUNCTIONS {
        for kind in ["f32", "f64"] {
            for size in ["64", "1000", "100000"] {
                let matching: Vec<_> = rows.iter().filter(|row| {
                    row.get(1) == Some(&format!("`{function}`").as_str())
                        && row.get(2) == Some(&kind) && row.get(3) == Some(&size)
                }).collect();
                assert_eq!(matching.len(), 1, "{function} {kind} {size}");
                let row = matching.first().copied().unwrap_or_else(|| unreachable!());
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
