//! Offline contract checks for C archive builds and tag-only release publication.
#![cfg(test)]

use std::fs;
use std::path::Path;

const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];
const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";

fn workflow() -> std::io::Result<String> {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/c-release.yml"),
    )
}

fn pins_are_full_hashes(text: &str) -> bool {
    let mut count = 0;
    for line in text.lines() {
        let line = line.trim().trim_start_matches("- ");
        if let Some(action) = line.strip_prefix("uses:") {
            count += 1;
            let Some((_, revision)) = action.trim().split_once('@') else {
                return false;
            };
            let hash = revision.split_whitespace().next().unwrap_or_default();
            if hash.len() != 40 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return false;
            }
        }
    }
    count >= 3
}

fn release_is_tag_push_only(text: &str) -> bool {
    let Some((_, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let job_conditions: Vec<_> = release
        .lines()
        .filter(|line| line.starts_with("    if:"))
        .collect();
    job_conditions == [RELEASE_IF]
        && release.contains("    needs: build\n")
        && !text
            .split_once("\n  release:\n")
            .unwrap_or_default()
            .0
            .contains("gh release")
}

#[test]
fn given_workflow_when_checked_then_builds_five_targets_and_releases_only_tag_pushes()
-> std::io::Result<()> {
    let text = workflow()?;
    for required in [
        "on:\n  push:\n    tags: [\"v*\", \"c-v*\"]\n  workflow_dispatch:",
        "permissions:\n  contents: read",
        "fail-fast: false",
        "cargo build --offline --locked --release --target",
        "rustup target add",
        "capi/include/ricemath_diamond.h",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "libricemath_diamond_capi.so",
        "libricemath_diamond_capi.a",
        "libricemath_diamond_capi.dylib",
        "ricemath_diamond_capi.dll.lib",
        "ricemath_diamond_capi.lib",
        "ubuntu-24.04-arm",
        "macos-14",
        "windows-latest",
        "gzip.GzipFile",
        "mtime=0",
        "zipfile.ZipFile",
        r#"newline="\n""#,
        "sha256sum -c \"$archive.sha256\"",
        "test \"${tag#v}\" = \"$version\"",
        "SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "contents: write",
        "secrets.GITHUB_TOKEN",
    ] {
        assert!(
            text.contains(required),
            "missing workflow contract: {required}"
        );
    }
    for target in TARGETS {
        assert!(text.contains(target), "missing target: {target}");
    }
    assert!(pins_are_full_hashes(&text));
    assert!(release_is_tag_push_only(&text));
    Ok(())
}

#[test]
fn given_unsafe_mutations_when_checked_then_manual_publication_and_unpinned_actions_fail()
-> std::io::Result<()> {
    let text = workflow()?;
    for replacement in [
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "    if: always()",
        "",
    ] {
        assert!(!release_is_tag_push_only(
            &text.replace(RELEASE_IF, replacement)
        ));
    }
    assert!(!release_is_tag_push_only(&text.replace(
        RELEASE_IF,
        &format!("{RELEASE_IF}\n    if: always()"),
    )));
    let unpinned = text.replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7.0.1",
    );
    assert!(!pins_are_full_hashes(&unpinned));
    Ok(())
}

#[test]
fn given_c_docs_when_read_then_archive_names_targets_and_verification_are_present()
-> std::io::Result<()> {
    let docs = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md"))?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-diamond/releases",
        "ricemath-diamond-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(
            docs.contains(required),
            "missing archive documentation: {required}"
        );
    }
    for target in TARGETS {
        assert!(docs.contains(target), "missing documented target: {target}");
    }
    Ok(())
}
