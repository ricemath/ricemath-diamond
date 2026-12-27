//! Linux check: the built shared library has the SONAME lib<name>.so, and a program linked with its full path needs only the short name.
#![cfg(all(test, target_os = "linux"))]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_diamond_capi.so";

/// The built cdylib, from `cargo build -p ricemath-diamond-capi`; empty when it is not there.
fn find_shared_library() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| manifest.join("..").join("target"), PathBuf::from);
    ["debug", "release"]
        .iter()
        .map(|profile| target.join(profile).join(SHORT))
        .find(|path| path.is_file())
        .unwrap_or_default()
}

/// The NEEDED entries and the SONAME that `readelf -d` prints for a file.
fn needed_and_soname(file: &Path) -> (Vec<String>, Option<String>) {
    let Ok(out) = Command::new("readelf").arg("-d").arg(file).output() else {
        return (Vec::new(), None);
    };
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut needed = Vec::new();
    let mut soname = None;
    for line in text.lines() {
        if let Some(rest) = line.split("Shared library: [").nth(1) {
            needed.push(rest.trim_end_matches(']').to_string());
        }
        if let Some(rest) = line.split("Library soname: [").nth(1) {
            soname = Some(rest.trim_end_matches(']').to_string());
        }
    }
    (needed, soname)
}

#[test]
fn shared_library_has_short_soname() {
    let lib = find_shared_library();
    assert!(
        lib.is_file(),
        "build the capi cdylib first: cargo build -p ricemath-diamond-capi"
    );
    let (_, soname) = needed_and_soname(&lib);
    assert_eq!(soname.as_deref(), Some(SHORT));
}

#[test]
fn program_linked_with_full_path_needs_only_short_name() {
    let lib = find_shared_library();
    assert!(
        lib.is_file(),
        "build the capi cdylib first: cargo build -p ricemath-diamond-capi"
    );
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out_dir = lib.parent().unwrap_or(Path::new(".")).join("soname-test");
    let _ = std::fs::create_dir_all(&out_dir);
    let exe = out_dir.join("smoke-full-path");
    let linked = Command::new("cc")
        .args(["-std=c99", "-I"])
        .arg(manifest.join("include"))
        .arg(manifest.join("tests").join("smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status()
        .is_ok_and(|status| status.success());
    assert!(linked, "linking with the full path failed");
    let (needed, _) = needed_and_soname(&exe);
    assert!(
        needed.iter().any(|name| name == SHORT),
        "NEEDED is {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
}
