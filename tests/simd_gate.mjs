//! The ARM64 gate checks available tools and reports one skip when a tool is absent.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import test from "node:test";

const gate = readFileSync(new URL("../tools/gate.sh", import.meta.url), "utf8");
const section = gate.split("# ARM64 SIMD checks begin.\n")[1]?.split("# ARM64 SIMD checks end.")[0];
assert.ok(section);

function run(target, emulator, compiler, fail = false) {
  // Shell functions isolate the optional step without invoking a compiler or emulator.
  return execFileSync("bash", ["-c", `
set -euo pipefail
J='-j 2'
step() { :; }
rustup() { echo '${target ? "aarch64-unknown-linux-gnu" : "x86_64-unknown-linux-gnu"}'; }
command() {
  case "$*" in
    '-v qemu-aarch64') return ${emulator ? 0 : 1};;
    '-v aarch64-linux-gnu-gcc') return ${compiler ? 0 : 1};;
    *) return 1;;
  esac
}
cargo() {
  echo "cargo $*"
  if [ "$1" = test ]; then
    test "$CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER" = aarch64-linux-gnu-gcc
    [[ "$CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER" == qemu-aarch64* ]]
  fi
  return ${fail ? 1 : 0}
}
${section}
printf 'GATE GREEN\\n'
`], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
}

test("Given no ARM64 tool, when the step runs, then it skips once and ends green", () => {
  for (const tools of [[false, false, false], [true, false, true], [true, true, false]]) {
    const output = run(...tools);
    assert.equal(output.match(/^SKIPPED:/gm)?.length, 1);
    assert.ok(output.endsWith("GATE GREEN\n"));
    assert.ok(!output.includes("cargo test"));
  }
});

test("Given ARM64 tools, when the step runs, then it lints and tests both modes", () => {
  const output = run(true, true, true);
  assert.equal(output.match(/^cargo clippy /gm)?.length, 2);
  assert.equal(output.match(/^cargo test /gm)?.length, 2);
  assert.ok(output.includes("--no-default-features --features simd"));
  assert.ok(output.includes("--test batch --test batch_simd"));
  assert.ok(!output.includes("SKIPPED:"));
  assert.ok(output.endsWith("GATE GREEN\n"));
});

test("Given a failed ARM64 check, when the step runs, then the gate fails", () => {
  assert.throws(() => run(true, true, true, true));
});
