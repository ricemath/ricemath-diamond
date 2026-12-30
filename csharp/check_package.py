"""Check a RiceMath.Diamond .nupkg: metadata, the version of Cargo.toml, the C library.

Usage: check_package.py <package.nupkg> <Cargo.toml> <rid>
"""

import re
import sys
import zipfile
from pathlib import Path

NO_DEPENDENCY = "<dependency "


def main(argv: list[str]) -> None:
    """Fail with an assertion when the package lacks a required field or file."""
    package, cargo, rid = argv
    cargo_text = Path(cargo).read_text(encoding="utf-8")
    match = re.search(r'^version = "([^"]+)"', cargo_text, re.MULTILINE)
    assert match, "no version in Cargo.toml"
    version = match.group(1)
    with zipfile.ZipFile(package) as archive:
        names = archive.namelist()
        specs = [n for n in names if n.endswith(".nuspec")]
        nuspec = archive.read(specs[0]).decode("utf-8")
    wanted = (
        "<id>RiceMath.Diamond</id>",
        f"<version>{version}</version>",
        '<license type="expression">MIT OR Apache-2.0</license>',
        "<readme>README.md</readme>",
        "<projectUrl>https://ricemath.com/</projectUrl>",
        "<repository ",
    )
    for want in wanted:
        assert want in nuspec, f"nuspec lacks {want}"
    assert NO_DEPENDENCY not in nuspec, "package has a dependency"
    required = (
        "README.md",
        "lib/net10.0/RiceMath.Diamond.dll",
        "lib/net10.0/RiceMath.Diamond.xml",
    )
    for name in required:
        assert name in names, f"{name} missing"
    prefix = f"runtimes/{rid}/native/"
    native = [n for n in names if n.startswith(prefix) and "ricemath_diamond_capi" in n]
    assert native, f"no C library for {rid}"
    sys.stdout.write(f"nuget package ok: {package} {version}\n")


if __name__ == "__main__":
    main(sys.argv[1:])
