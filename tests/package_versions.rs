//! Every package file that has a version names the same version.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("read file")
}

/// Value after `prefix` on the first line that starts with it, trimmed of quotes and markup.
fn after(path: &str, prefix: &str) -> String {
    let text = read(path);
    let line = text
        .lines()
        .map(str::trim_start)
        .find(|l| l.starts_with(prefix))
        .unwrap_or_else(|| panic!("{path}: no line {prefix}"));
    line[prefix.len()..]
        .trim()
        .trim_matches(|c| matches!(c, '"' | '\'' | ',' | ';' | '<'))
        .split(['<', '"', '\''])
        .next()
        .unwrap_or("")
        .trim()
        .trim_start_matches('v')
        .to_string()
}

/// Version of the lock-file entry `name`.
fn lock(path: &str, name: &str) -> String {
    let text = read(path);
    let key = format!("name = \"{name}\"");
    let mut lines = text.lines();
    while let Some(l) = lines.next() {
        if l == key {
            let v = lines.next().expect("version line");
            return v
                .trim_start_matches("version = ")
                .trim_matches('"')
                .to_string();
        }
    }
    panic!("{path}: no package {name}");
}

#[test]
fn given_package_files_when_versions_read_then_all_equal() {
    let want = env!("CARGO_PKG_VERSION");
    let json = |p: &str| after(p, "\"version\":");
    let found = [
        ("Cargo.toml", after("Cargo.toml", "version =")),
        ("capi/Cargo.toml", after("capi/Cargo.toml", "version =")),
        ("wasm/Cargo.toml", after("wasm/Cargo.toml", "version =")),
        (
            "python/pyo3/Cargo.toml",
            after("python/pyo3/Cargo.toml", "version ="),
        ),
        (
            "python/pyproject.toml",
            after("python/pyproject.toml", "version ="),
        ),
        ("fortran/fpm.toml", after("fortran/fpm.toml", "version =")),
        ("Cargo.lock", lock("Cargo.lock", "ricemath-diamond")),
        (
            "Cargo.lock capi",
            lock("Cargo.lock", "ricemath-diamond-capi"),
        ),
        (
            "Cargo.lock wasm",
            lock("Cargo.lock", "ricemath-diamond-wasm"),
        ),
        (
            "python/pyo3/Cargo.lock",
            lock("python/pyo3/Cargo.lock", "pyrmathdiamond-pyo3"),
        ),
        ("wasm/js/package.json", json("wasm/js/package.json")),
        ("excel/package.json", json("excel/package.json")),
        (
            "excel/manifest.xml",
            after("excel/manifest.xml", "<Version>")
                .strip_suffix(".0")
                .unwrap_or("")
                .to_string(),
        ),
        ("CITATION.cff", after("CITATION.cff", "version:")),
        ("go/diamond.go", after("go/diamond.go", "const Version =")),
        (
            "csharp csproj",
            after("csharp/src/RiceMath.Diamond.csproj", "<Version>"),
        ),
        ("java/pom.xml", after("java/pom.xml", "<version>")),
        ("r/DESCRIPTION", after("r/DESCRIPTION", "Version:")),
        (
            "matlab/pkg/DESCRIPTION",
            after("matlab/pkg/DESCRIPTION", "Version:"),
        ),
        (
            "perl module",
            after("perl/lib/Math/RiceMath/Diamond.pm", "our $VERSION ="),
        ),
    ];
    for (file, got) in &found {
        assert_eq!(got, want, "{file} says {got}, the crate says {want}");
    }
}
