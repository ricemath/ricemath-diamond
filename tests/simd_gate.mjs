//! The ARM64 gate checks available tools and needs every ARM64 tool and never skips.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import test from "node:test";

const gate = readFileSync(new URL("../tools/gate.sh", import.meta.url), "utf8");
const section = gate.split("# ARM64 SIMD checks begin.\n")[1]?.split("# ARM64 SIMD checks end.")[0];
assert.ok(section);

function run(fail = false) {
  // Shell functions isolate the mandatory step without invoking a compiler or emulator.
  return execFileSync("bash", ["-c", `
set -euo pipefail
J='-j 2'
step() { :; }
QEMU=qemu-aarch64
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

test("Given ARM64 tools, when the step runs, then it lints and tests both modes", () => {
  const output = run();
  assert.equal(output.match(/^cargo clippy /gm)?.length, 2);
  assert.equal(output.match(/^cargo test /gm)?.length, 2);
  assert.ok(output.includes("--no-default-features --features simd"));
  assert.ok(output.includes("--test batch --test batch_simd"));
  assert.ok(!output.includes("SKIPPED"));
  assert.ok(output.endsWith("GATE GREEN\n"));
});

test("Given a failed ARM64 check, when the step runs, then the gate fails", () => {
  assert.throws(() => run(true));
});

const helpers = gate.slice(gate.indexOf("fail() {"), gate.indexOf("# Report all unavailable"));
const prerequisites = `
require_target aarch64-unknown-linux-gnu || exit 1
require_tool aarch64-linux-gnu-gcc || exit 1
${gate.slice(gate.indexOf('  if command -v qemu-aarch64'), gate.indexOf('  if command -v perl'))}
[ "$missing" -eq 0 ] || exit 1
`;
assert.ok(helpers && prerequisites);

function requireArm64(missing) {
  return spawnSync("bash", ["-c", `
set -euo pipefail
missing=0
${helpers}
rustup() {
  if [ "$MISSING" != target ]; then echo aarch64-unknown-linux-gnu; fi
}
command() {
  case "$2:$MISSING" in
    aarch64-linux-gnu-gcc:compiler|qemu-aarch64:primary|qemu-aarch64:emulator|qemu-aarch64-static:emulator) return 1 ;;
    *) return 0 ;;
  esac
}
${prerequisites}
printf 'emulator=%s\\n' "$QEMU"
`], { encoding: "utf8", env: { ...process.env, MISSING: missing }, timeout: 5000 });
}

for (const [missing, name] of [
  ["target", "Rust target aarch64-unknown-linux-gnu"],
  ["compiler", "aarch64-linux-gnu-gcc"],
  ["emulator", "qemu-aarch64 or qemu-aarch64-static"],
]) {
  test(`Given no ARM64 ${missing}, when prerequisites run, then the gate fails and names it`, () => {
    const result = requireArm64(missing);
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes(`MISSING TOOL: ${name}`));
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|emulator=/);
  });
}

for (const [missing, emulator] of [["none", "qemu-aarch64"], ["primary", "qemu-aarch64-static"]]) {
  test(`Given ${emulator}, when prerequisites run, then the gate selects it`, () => {
    const result = requireArm64(missing);
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.equal(result.stdout, `emulator=${emulator}\n`);
  });
}
