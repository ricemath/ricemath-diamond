//! Repository check: the binding example inventory of `docs/sverif/report.md` names real files of
//! the other language bindings. These files are not in the crates.io package, so this test is left
//! out of it (`Cargo.toml` `include`) and runs in `tools/gate.sh`.

/// Turns `snake_case` into `lowerCamelCase`.
fn lower_camel(name: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for c in name.chars() {
        if c == '_' {
            up = true;
        } else if up {
            out.extend(c.to_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn binding_inventory_names_usage_example_per_function() {
    let report = include_str!("../docs/sverif/report.md");
    let section = report
        .split_once("## Binding example inventory (R3-5)")
        .expect("binding example inventory section")
        .1
        .split("\n## ")
        .next()
        .unwrap();
    let core: Vec<&str> = report
        .split_once("| Core function | Go cgo | Pure Go replay suite |")
        .unwrap()
        .1
        .split("\n\n")
        .next()
        .unwrap()
        .lines()
        .filter_map(|l| l.strip_prefix("| `")?.split('`').next())
        .collect();
    assert_eq!(core.len(), 37);
    let root = env!("CARGO_MANIFEST_DIR");
    let mut seen = Vec::new();
    for line in section.lines().filter(|l| l.starts_with("| `")) {
        let cols: Vec<_> = line.split('|').map(str::trim).collect();
        assert_eq!(cols.len(), 10, "{line}");
        let name = cols[1].trim_matches('`');
        seen.push(name);
        let names = [name.to_string(), lower_camel(name)];
        for cell in &cols[2..9] {
            for path in cell.split(" / ").map(|p| p.trim_matches('`')) {
                if path == "absent" {
                    continue;
                }
                let text = std::fs::read_to_string(format!("{root}/{path}"))
                    .unwrap_or_else(|_| panic!("{name}: missing example file {path}"));
                // The wasm replay calls functions by number, so only its presence is checked.
                if path.starts_with("wasm/") || path.starts_with("go/") && !path.contains("cgo") {
                    continue;
                }
                assert!(
                    names.iter().any(|n| text.contains(n.as_str())),
                    "{name}: not used in {path}"
                );
            }
        }
    }
    assert_eq!(
        seen, core,
        "binding inventory must list every function in order"
    );
}
