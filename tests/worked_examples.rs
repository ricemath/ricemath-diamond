//! Worked examples of docs/pages/examples.md: each Rust block runs and gives the printed result of its page.

use core::error::Error as StdError;

fn ex_gate_phase_drift() -> Result<String, ricemath_diamond::Error> {
    use ricemath_diamond::unitary_diamond_from_phases;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let phases = [0.0_f64, 0.1];
    let distance = unitary_diamond_from_phases(&phases)?;
    println!("{distance:.6}");
    Ok(out)
}

fn ex_state_trace_norm() -> Result<String, ricemath_diamond::Error> {
    use ricemath_diamond::{Complex, trace_norm};
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let zero = Complex::<f64>::zero();
    let difference = [Complex::new(0.6, 0.0), zero, zero, Complex::new(-0.6, 0.0)];
    let norm = trace_norm(2, &difference)?;
    println!("{norm:.6}");
    Ok(out)
}

fn ex_helstrom_guess() -> Result<String, ricemath_diamond::Error> {
    use ricemath_diamond::{Complex, helstrom_success};
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let zero = Complex::<f64>::zero();
    let rho = [Complex::new(0.9, 0.0), zero, zero, Complex::new(0.1, 0.0)];
    let sigma = [Complex::new(0.1, 0.0), zero, zero, Complex::new(0.9, 0.0)];
    let success = helstrom_success(2, 0.5, &rho, &sigma)?;
    println!("{success:.6}");
    Ok(out)
}

/// The printed results of the examples, in the order of the page.
fn worked_outputs() -> Vec<Result<String, ricemath_diamond::Error>> {
    vec![
        ex_gate_phase_drift(),
        ex_state_trace_norm(),
        ex_helstrom_guess(),
    ]
}

/// Gives the trimmed non-empty lines of a text.
fn lines_of(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

/// Returns the fenced blocks of a section as (language, body) pairs.
fn blocks_of(section: &str) -> Vec<(String, String)> {
    let mut blocks = Vec::new();
    let mut open: Option<(String, String)> = None;
    for line in section.lines() {
        if let Some((lang, mut body)) = open.take() {
            if line.trim_end() == "```" {
                blocks.push((lang, body));
            } else {
                body.push_str(line);
                body.push('\n');
                open = Some((lang, body));
            }
        } else if let Some(lang) = line.strip_prefix("```") {
            open = Some((lang.trim().to_string(), String::new()));
        }
    }
    blocks
}

/// Checks one page against the outputs and the source files. An error names the first mismatch.
fn check_page(page: &str, rust_source: &str, pyi: &str, outputs: &[String]) -> Result<(), String> {
    let source_lines = lines_of(rust_source);
    let sections: Vec<&str> = page.split("\n## ").skip(1).collect();
    if sections.len() != outputs.len() {
        return Err(format!(
            "{} examples, expected {}",
            sections.len(),
            outputs.len()
        ));
    }
    for (number, (section, expected)) in sections.iter().zip(outputs).enumerate() {
        let blocks = blocks_of(section);
        let rust = blocks
            .iter()
            .find(|(lang, _)| lang == "rust")
            .map(|(_, b)| b.clone());
        let python = blocks
            .iter()
            .find(|(lang, _)| lang == "python")
            .map(|(_, b)| b.clone());
        let text = blocks
            .iter()
            .find(|(lang, _)| lang == "text")
            .map(|(_, b)| b.clone());
        let (Some(rust), Some(python), Some(text)) = (rust, python, text) else {
            return Err(format!(
                "example {}: needs a rust, a python and a text block",
                number + 1
            ));
        };
        if text.trim_end() != expected.trim_end() {
            return Err(format!(
                "example {}: printed {:?}, code gives {:?}",
                number + 1,
                text.trim_end(),
                expected.trim_end()
            ));
        }
        for line in lines_of(&rust) {
            if !source_lines.contains(&line) {
                return Err(format!(
                    "example {}: rust line not in tests/worked_examples.rs: {line}",
                    number + 1
                ));
            }
        }
        for name in python.split("diamond.").skip(1) {
            let ident: String = name
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if !pyi.contains(&format!("def {ident}(")) {
                return Err(format!(
                    "example {}: python function {ident} not in the stub",
                    number + 1
                ));
            }
        }
    }
    Ok(())
}

fn read_or_skip(relative: &str) -> Option<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(relative)).ok()
}

#[test]
fn worked_example_results_match_the_page() -> Result<(), Box<dyn StdError>> {
    // Given the page, when the Rust examples run, then each printed block equals its result.
    let Some(page) = read_or_skip("docs/pages/examples.md") else {
        eprintln!("docs/pages/examples.md is not in this crate; the check is skipped");
        return Ok(());
    };
    let (Some(source), Some(pyi)) = (
        read_or_skip("tests/worked_examples.rs"),
        read_or_skip("python/pyrmathdiamond/__init__.pyi"),
    ) else {
        eprintln!("the source or the Python stub is not in this crate; the check is skipped");
        return Ok(());
    };
    let mut outputs = Vec::new();
    for result in worked_outputs() {
        outputs.push(result?);
    }
    check_page(&page, &source, &pyi, &outputs).map_err(|e| -> Box<dyn StdError> { e.into() })
}

#[test]
fn worked_example_wrong_number_fails() -> Result<(), Box<dyn StdError>> {
    // Given a page with a wrong printed number, when it is checked, then the check fails.
    let Some(page) = read_or_skip("docs/pages/examples.md") else {
        return Ok(());
    };
    let (Some(source), Some(pyi)) = (
        read_or_skip("tests/worked_examples.rs"),
        read_or_skip("python/pyrmathdiamond/__init__.pyi"),
    ) else {
        return Ok(());
    };
    let mut outputs = Vec::new();
    for result in worked_outputs() {
        outputs.push(result?);
    }
    let wrong = page.replacen("0.900000", "0.900001", 1);
    if wrong == page {
        return Err("the page has no 0.900000 to change".into());
    }
    match check_page(&wrong, &source, &pyi, &outputs) {
        Err(_) => Ok(()),
        Ok(()) => Err("a wrong number passed the check".into()),
    }
}
