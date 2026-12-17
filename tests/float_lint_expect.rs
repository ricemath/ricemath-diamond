//! Lint exceptions of `src/float.rs`: the two f64 to f32 rounding casts stay documented.

const SOURCE: &str = include_str!("../src/float.rs");
const BASELINE: &str = include_str!("../tools/lint/baseline.txt");

/// Given `src/float.rs`, when its cast exceptions are read, then there are exactly two and each
/// has a non-empty reason.
#[test]
fn float_keeps_the_two_documented_cast_expects() {
    let after: Vec<&str> = SOURCE
        .split("clippy::cast_possible_truncation,")
        .skip(1)
        .collect();
    assert_eq!(after.len(), 2);
    for rest in after {
        let rest = rest.trim_start();
        assert!(rest.starts_with("reason = \""), "no reason: {rest:.40}");
        assert!(!rest.starts_with("reason = \"\""), "empty reason");
    }
}

/// Given the lint baseline, when the line of `src/float.rs` is read, then its count is 2.
#[test]
fn lint_baseline_count_of_float_is_unchanged() {
    let lines: Vec<&str> = BASELINE
        .lines()
        .filter(|line| line.starts_with("src/float.rs "))
        .collect();
    assert_eq!(lines, ["src/float.rs 2"]);
}
