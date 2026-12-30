# Basics of the repository, and the parts list and the pkg-config file of the C library.
step "repository basics: files, versions, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C library: parts list and pkg-config file"
basics_dir=$(mktemp -d)
cargo build --offline --locked $J --release -p ricemath-diamond-capi
python3 -I tools/make_sbom.py ricemath-diamond-capi "$basics_dir/sbom.cdx.json"
python3 -I -c 'import json, sys; d = json.load(open(sys.argv[1])); assert d["bomFormat"] == "CycloneDX" and d["components"]' "$basics_dir/sbom.cdx.json"
mkdir -p "$basics_dir/pkg/include" "$basics_dir/pkg/lib"
cp capi/include/*.h "$basics_dir/pkg/include/"
cp target/release/libricemath_diamond_capi.so "$basics_dir/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_dir/pkg" ricemath_diamond_capi
PKG_CONFIG_PATH="$basics_dir/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_diamond_capi >/dev/null
# shellcheck disable=SC2046
PKG_CONFIG_PATH="$basics_dir/pkg/lib/pkgconfig" cc -std=c99 capi/examples/example.c $(PKG_CONFIG_PATH="$basics_dir/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_diamond_capi) -lm -o "$basics_dir/example"
LD_LIBRARY_PATH="$basics_dir/pkg/lib" "$basics_dir/example" >/dev/null
