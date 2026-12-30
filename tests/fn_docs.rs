//! Given public functions, the documentation gate reports missing rustdoc sections.
#[cfg(test)]
mod common;

use std::process::Command;

/// True when `python3` can start; otherwise prints the SKIP reason.
fn python_available() -> bool {
    if Command::new("python3").arg("--version").output().is_ok() {
        return true;
    }
    println!("SKIP: python3 cannot start on this machine");
    false
}

fn check_source(source: &str) -> String {
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy, sys; m = runpy.run_path('tools/lint/check_fn_docs.py'); print('\\n'.join(m['check_source'](sys.argv[1], 'sample.rs')))",
            source,
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run documentation checker");
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).expect("UTF-8 diagnostics")
}

#[test]
fn given_missing_sections_when_checked_then_each_is_reported() {
    if !python_available() {
        return;
    }
    let faults = check_source("pub fn missing() {}\n");
    assert!(faults.contains("sample.rs:1"), "{faults}");
    for section in ["# Usage", "# Examples", "# See also"] {
        assert!(faults.contains(section), "{faults}");
    }
}

#[test]
fn given_multiline_result_when_checked_then_errors_is_required() {
    if !python_available() {
        return;
    }
    let docs = "/// # Usage\n/// # Examples\n/// # See also\n";
    let source = format!(
        "{docs}#[must_use]\npub fn fallible<T>(\n value: T,\n) -> core::result::Result<T, ()> {{ Ok(value) }}"
    );
    let faults = check_source(&source);
    assert!(faults.contains("# Errors"), "{faults}");
    assert!(!faults.contains("# Usage"), "{faults}");
    assert_eq!(check_source(&format!("/// # Errors\n{source}")).trim(), "");
}

#[test]
fn given_documented_methods_and_private_helpers_when_checked_then_pass() {
    if !python_available() {
        return;
    }
    let source = "impl C {\n/// # Usage\n/// # Examples\n/// # See also\n#[cfg_attr(\n feature = \"std\",\n must_use\n)]\npub const fn new() -> Self { Self }\n}\npub(crate) fn private() {}\nfn helper() {}";
    assert_eq!(check_source(source).trim(), "");
}

#[test]
fn given_comments_strings_and_fenced_headings_when_checked_then_only_real_items_count() {
    if !python_available() {
        return;
    }
    let source = "// pub fn comment() {}\n/* outer /* pub fn nested() {} */ */\nconst TEXT: &str = r#\"pub fn string() {}\"#;\n/// ```rust\n/// # Usage\n/// # Examples\n/// # See also\n/// pub fn example() {}\n/// ```\npub fn actual() {}";
    let faults = check_source(source);
    assert!(faults.contains("actual"), "{faults}");
    assert_eq!(faults.lines().count(), 1, "{faults}");
    for section in ["# Usage", "# Examples", "# See also"] {
        assert!(faults.contains(section), "{faults}");
    }
}

#[test]
fn given_crate_when_documentation_checker_runs_then_it_passes() {
    if !python_available() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run documentation checker");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_missing_docs_when_main_runs_then_exit_is_one() {
    if !python_available() {
        return;
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy, sys; from unittest.mock import patch; m = runpy.run_path('tools/lint/check_fn_docs.py'); p = patch('pathlib.Path.read_text', return_value='pub fn undocumented() {}'); p.start(); sys.exit(m['main']())",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run checker with undocumented source");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("undocumented: missing # Usage"));
}

#[test]
fn given_result_in_callback_when_return_is_infallible_then_errors_is_optional() {
    if !python_available() {
        return;
    }
    let source = "/// # Usage\n/// # Examples\n/// # See also\npub fn apply<F: Fn() -> Result<(), ()>>(f: F) -> bool { true }";
    assert_eq!(check_source(source).trim(), "");
    let source = source.replace(
        "<F: Fn() -> Result<(), ()>>(f: F)",
        "(f: impl Fn() -> Result<(), ()>)",
    );
    assert_eq!(check_source(&source).trim(), "");
}

/// The text of a joined file, from `tools/parts.py --show`: a fresh clone has not written it.
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect(name)
}

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

fn spec_files() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(format!("{}/spec", env!("CARGO_MANIFEST_DIR")))
        .expect("spec dir")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .filter(|n| {
            std::path::Path::new(n)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("yaml"))
        })
        .collect();
    v.sort();
    v
}

fn spec_functions() -> Vec<String> {
    let mut out = Vec::new();
    for f in spec_files() {
        for line in read(&format!("spec/{f}")).lines() {
            if let Some(rest) = line.strip_prefix("functions:") {
                out.extend(
                    rest.trim()
                        .trim_matches(&['[', ']'][..])
                        .split(',')
                        .map(|s| s.trim().to_string()),
                );
            }
        }
    }
    out
}

#[test]
fn given_public_functions_when_docs_checked_then_precision_rule_and_read_status_are_stated() {
    let lib = read("src/lib.rs");
    assert!(lib.contains("Arithmetic precision: a general algorithm runs in the float type `T`"));
    assert!(lib.contains("published `f64` coefficient"));
    assert!(lib.contains("`read: none`"));
    for f in spec_files() {
        let text = read(&format!("spec/{f}"));
        let sources = text.matches("  - source:").count();
        assert!(sources > 0, "{f}: no citation");
        assert_eq!(
            sources,
            text.matches("    locator:").count(),
            "{f}: locator"
        );
        assert_eq!(
            sources,
            text.matches("    read:").count(),
            "{f}: read status"
        );
        // No spec claims a source was read: the seed read none of them.
        assert!(
            !text.contains("read: full") && !text.contains("read: yes"),
            "{f}"
        );
    }
    let src: String = [
        "bounds", "choi", "discrim", "eigen", "norms", "pauli", "twirl", "unitary", "witness",
    ]
    .iter()
    .map(|m| read(&format!("src/{m}.rs")))
    .collect();
    for name in spec_functions() {
        assert!(
            src.contains(&format!("pub fn {name}")),
            "{name}: no public function"
        );
    }
}

#[test]
fn given_spec_inventory_when_release_wording_checked_then_counts_agree() {
    assert_eq!(spec_functions().len(), 37);
    let lib = read("src/lib.rs");
    assert!(lib.contains("37 public numerical functions"));
    assert!(lib.contains("23 are\n//! available at the crate root"));
    assert!(!lib.contains("All 23 functions"));
    // The root re-export lines name exactly 23 functions.
    let start = lib.find("pub use bounds").expect("root re-exports");
    let end = lib.find("pub const VERSION").expect("version");
    let block = &lib[start..end];
    let root = spec_functions()
        .iter()
        .filter(|f| {
            block
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .any(|w| w == f.as_str())
        })
        .count();
    assert_eq!(root, 23, "root re-exports");
    let log = joined("CHANGELOG.md");
    assert!(log.contains("23 of the 37 functions are exported at the crate root"));
}
