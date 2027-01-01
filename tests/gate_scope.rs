//! The review gate scope: `tools/gate_scope.py --self-test` must pass on this repository.
use std::path::Path;
use std::process::Command;

#[cfg(test)]
mod common;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_scope.py").is_file() {
        println!("SKIP: tools/gate_scope.py is not in this package");
        return;
    }
    let Ok(output) = Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
    else {
        println!("SKIP: python3 cannot start on this machine");
        return;
    };
    assert!(
        output.status.success(),
        "gate_scope self-test failed: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

fn check_scope(script: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_scope.py").is_file() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(root)
        .output()
        .expect("python3 must run gate scope regression checks");
    assert!(
        output.status.success(),
        "scope regression failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn given_language_change_when_scoped_then_only_its_dependencies_remain() {
    check_scope(
        r#"
import runpy
m = runpy.run_path('tools/gate_scope.py')
assert m['kept'](['kotlin/example.kt']) == {'kotlin', 'java'}
assert m['kept'](['wasm/src/lib.rs']) == {'wasm', 'excel', 'sheets', 'xll'}
short, skipped = m['shorten'](m['GATE'].read_text(), {'php'})
assert 'step "PHP package tests"' in short
assert not ({m['language'](t) for t, _ in m['sections'](short)} - {None, 'php'})
assert 'step "Python lint v1"' in short
assert 'prove -I perl/lib' not in short
assert 'octave --no-gui' not in short
step = 'step "Perl: tests"\nRESULT="value" prove -r perl/t\n'
assert m['split_setup']('Perl: tests', step) == [('Perl: tests', step)]
assert 'step "user pages: plain words, Languages line, footer (standard-library check)"' in short
"#,
    );
}

#[test]
fn given_tests_change_when_scoped_then_rust_runs_without_bindings() {
    check_scope(
        r#"
import runpy
m = runpy.run_path('tools/gate_scope.py')
langs = m['kept'](['tests/gate_scope.rs'])
assert langs == {'rust'}
short, skipped = m['shorten'](m['GATE'].read_text(), langs)
assert 'step "cargo test"' in short
assert 'step "cargo clippy -D warnings"' in short
assert not any(m['language'](t) for t, _ in m['sections'](short))
assert m['kept'](['src/lib.rs']) is None
assert m['kept'](['capi/src/lib.rs']) is None
"#,
    );
}

#[test]
fn given_language_tool_paths_when_scoped_then_ownership_is_recognized() {
    check_scope(
        r#"
import runpy
from unittest.mock import patch
m = runpy.run_path('tools/gate_scope.py')
for path in ['tools/gate.d/80-php.sh', 'tools/language_gaps/php.txt', 'tools/lint/php/rules.toml']:
    assert m['kept']([path]) == {'php'}, path
assert m['kept'](['tools/gate.d/80-shared.sh']) is None
assert m['kept'](['tools/lint/phpstorm.toml']) is None
parts = [m['ROOT'] / ('tools/gate.d/' + name) for name in ['80-php.sh', '81-go.sh', '82-shared.sh']]
with patch('pathlib.Path.glob', return_value=parts):
    short, _ = m['shorten'](m['GATE'].read_text(), {'php'})
assert 'tools/gate.d/80-php.sh' in short
assert 'tools/gate.d/81-go.sh' not in short
assert 'tools/gate.d/82-shared.sh' in short
"#,
    );
}

#[test]
fn given_text_pages_when_scoped_then_repository_checks_still_run() {
    check_scope(
        r#"
import runpy
m = runpy.run_path('tools/gate_scope.py')
langs = m['kept'](['AGENTS.md', 'README.md', 'docs/overview.md'])
assert langs == set()
assert m['kept'](['docs/go.md']) == {'go'}
short, _ = m['shorten'](m['GATE'].read_text(), langs)
assert 'step "user pages: plain words, Languages line, footer (standard-library check)"' in short
assert 'step "SIMD benchmark document and README checks"' in short
assert m['kept'](['an-unknown-file']) is None
assert m['kept'](['php/example.php', 'an-unknown-file']) is None
"#,
    );
}
