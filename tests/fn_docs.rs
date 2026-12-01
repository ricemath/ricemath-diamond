//! Given public functions, the documentation gate reports missing rustdoc sections.
#[cfg(test)]
mod common;

use std::process::Command;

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
    let faults = check_source("pub fn missing() {}\n");
    assert!(faults.contains("sample.rs:1"), "{faults}");
    for section in ["# Usage", "# Examples", "# See also"] {
        assert!(faults.contains(section), "{faults}");
    }
}

#[test]
fn given_multiline_result_when_checked_then_errors_is_required() {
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
    let source = "impl C {\n/// # Usage\n/// # Examples\n/// # See also\n#[cfg_attr(\n feature = \"std\",\n must_use\n)]\npub const fn new() -> Self { Self }\n}\npub(crate) fn private() {}\nfn helper() {}";
    assert_eq!(check_source(source).trim(), "");
}

#[test]
fn given_comments_strings_and_fenced_headings_when_checked_then_only_real_items_count() {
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
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run documentation checker");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_missing_docs_when_main_runs_then_exit_is_one() {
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
    let source = "/// # Usage\n/// # Examples\n/// # See also\npub fn apply<F: Fn() -> Result<(), ()>>(f: F) -> bool { true }";
    assert_eq!(check_source(source).trim(), "");
    let source = source.replace(
        "<F: Fn() -> Result<(), ()>>(f: F)",
        "(f: impl Fn() -> Result<(), ()>)",
    );
    assert_eq!(check_source(&source).trim(), "");
}
