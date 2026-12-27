#!/usr/bin/env bash
# Builds the WebAssembly module and copies it, with the licence files, into wasm/js/ for `npm pack`
# and `npm publish`. The copied files are git-ignored; a built .wasm is never committed.
# Usage: wasm/build-npm.sh   (from any folder)
set -euo pipefail
# The same tool folder as tools/gate.sh.
export PATH="$HOME/.cargo/bin:$PATH"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cargo build --release --locked --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml"
target="$(cargo metadata --format-version 1 --no-deps --manifest-path "$root/wasm/Cargo.toml" | node -e 'let s="";process.stdin.on("data",(d)=>{s+=d}).on("end",()=>{process.stdout.write(JSON.parse(s).target_directory)})')"
cp "$target/wasm32-unknown-unknown/release/ricemath_diamond_wasm.wasm" "$root/wasm/js/ricemath_diamond_wasm.wasm"
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$file" "$root/wasm/js/$file"
  cmp "$root/$file" "$root/wasm/js/$file"
done
echo "build-npm: wasm/js/ricemath_diamond_wasm.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE"
