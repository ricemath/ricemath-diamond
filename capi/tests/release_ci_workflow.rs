//! Offline contract check: each job of `release-ci.yml` tests the unpacked crate package.
#![cfg(test)]

use std::fs;
use std::path::Path;

fn workflow() -> std::io::Result<String> {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/release-ci.yml"),
    )
}

/// Text of one job: from its header line to the next job header or the end.
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let start = text.find(&head).map_or(0, |i| i + 1);
    let rest = text.get(start + head.len() - 1..).unwrap_or_default();
    let end = rest
        .match_indices("\n  ")
        .find(|(i, _)| {
            let tail = rest.get(i + 3..).unwrap_or_default();
            !tail.starts_with(' ') && !tail.starts_with('\n')
        })
        .map_or(rest.len(), |(i, _)| i);
    rest.get(..end).unwrap_or_default()
}

#[test]
fn each_job_tests_the_unpacked_package() -> std::io::Result<()> {
    // Given the workflow, when the three jobs are read, then each packages, unpacks and tests.
    let text = workflow()?;
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(body.contains("tar -xzf"), "{name}");
        assert!(body.contains("-* && CARGO_TARGET_DIR="), "{name}");
        assert!(body.contains("package-test"), "{name}");
    }
    assert!(job(&text, "emulated").contains("cross test --release --target"));
    assert!(job(&text, "emulated").contains("CROSS_CONFIG"));
    Ok(())
}

#[test]
fn native_and_alpine_jobs_check_for_exactly_one_crate_file() -> std::io::Result<()> {
    // Given the workflow, when the native and Alpine jobs are read, then each counts the files.
    let text = workflow()?;
    for name in ["native", "musl"] {
        let body = job(&text, name);
        assert!(body.contains("expected exactly one .crate file"), "{name}");
        assert!(body.contains("-ne 1"), "{name}");
    }
    Ok(())
}

#[test]
fn windows_path_goes_through_cygpath() -> std::io::Result<()> {
    // Given the native job, when it runs on Windows, then the unpack folder is a Unix path.
    let text = workflow()?;
    assert!(
        job(&text, "native")
            .contains("\"$RUNNER_OS\" = Windows ]; then pkg_dir=\"$(cygpath -u \"$pkg_dir\")\"")
    );
    Ok(())
}

#[test]
fn cross_config_has_a_table_for_each_emulated_target() -> std::io::Result<()> {
    // Given the cross file, when read, then the two QEMU-sensitive targets use the native runner.
    let config =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/cross.toml"))?;
    for target in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ] {
        assert!(config.contains(&format!("[target.{target}]")), "{target}");
    }
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let table = config
            .split_once(&format!("[target.{target}]"))
            .map_or("", |(_, t)| t);
        assert!(
            table.trim_start().starts_with("runner = \"native\""),
            "{target}"
        );
    }
    Ok(())
}
