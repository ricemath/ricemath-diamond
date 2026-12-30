//! The review gate scope: `tools/gate_scope.py --self-test` must pass on this repository.
use std::path::Path;
use std::process::Command;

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
