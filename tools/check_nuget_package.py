"""Check a .nupkg of RiceMath.Diamond: metadata, version of Cargo.toml, native library. Usage: file Cargo.toml rid."""
import re
import sys
import zipfile

pkg, cargo, rid = sys.argv[1:4]
version = re.search(r'^version = "([^"]+)"', open(cargo, encoding="utf-8").read(), re.M).group(1)
z = zipfile.ZipFile(pkg)
names = z.namelist()
nuspec = z.read([n for n in names if n.endswith(".nuspec")][0]).decode("utf-8")
for want in (
    "<id>RiceMath.Diamond</id>",
    f"<version>{version}</version>",
    '<license type="expression">MIT OR Apache-2.0</license>',
    "<readme>README.md</readme>",
    "<projectUrl>https://ricemath.com</projectUrl>",
    "<repository ",
):
    assert want in nuspec, f"nuspec lacks {want}"
assert "<dependencies>" not in nuspec or "<dependency " not in nuspec, "package has a dependency"
assert "README.md" in names, "README.md missing"
assert "lib/net10.0/RiceMath.Diamond.dll" in names, "assembly missing"
assert "lib/net10.0/RiceMath.Diamond.xml" in names, "XML documentation missing"
assert any(n.startswith(f"runtimes/{rid}/native/") and "ricemath_diamond_capi" in n for n in names), f"no C library for {rid}"
print("nuget package ok:", pkg, version)
