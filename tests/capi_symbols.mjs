//! The C export check follows the generated header and rejects symbol drift.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import test from "node:test";

const root = new URL("../", import.meta.url);
const gate = readFileSync(new URL("tools/gate.sh", root), "utf8");
const section = gate
  .split('step "C library: header names equal the exported symbols"\n')[1]
  ?.split("\nstep ")[0];
assert.ok(section, "C export check is present");
const header = readFileSync(
  new URL("capi/include/ricemath_diamond.h", root),
  "utf8",
);
const names = [
  ...header.matchAll(
    /^(?:int32_t |size_t |const char \*)(rm_diamond_[a-z0-9_]+)\(/gm,
  ),
].map((match) => match[1]);
for (const ending of ["_f32", "_ratio", "_i64"]) {
  assert.ok(names.some((name) => name.endsWith(ending)));
}

function run(symbols, emptyHeader = false) {
  const parent = new URL("target/", root);
  mkdirSync(parent, { recursive: true });
  const scratch = mkdtempSync(new URL("capi-symbols-", parent));
  try {
    // Replace external inputs and scratch paths; execute the actual gate step.
    return spawnSync(
      "bash",
      [
        "-c",
        `
set -euo pipefail
sed() {
  if [ "$#" -eq 3 ] && [ "$EMPTY_HEADER" = 1 ]; then return 0; fi
  command sed "$@"
}
nm() { printf '%s' "$SYMBOLS"; }
${section
  .replaceAll("target/capi/header-names.txt", '"$SCRATCH/header"')
  .replaceAll("target/capi/symbols.txt", '"$SCRATCH/symbols"')}
`,
      ],
      {
        cwd: root,
        encoding: "utf8",
        env: {
          ...process.env,
          SYMBOLS: symbols.map((name) => `00000000 T ${name}\n`).join(""),
          SCRATCH: scratch,
          EMPTY_HEADER: emptyHeader ? "1" : "0",
        },
        timeout: 5000,
      },
    );
  } finally {
    rmSync(scratch, { recursive: true });
  }
}

test("Given every C form, when exports match the header, then the check passes", () => {
  const result = run(names);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

const missing = (ending) =>
  names.filter((name) => name !== names.find((item) => item.endsWith(ending)));
for (const [what, symbols, empty] of [
  ["missing f32 form", missing("_f32"), false],
  ["missing ratio form", missing("_ratio"), false],
  ["missing i64 form", missing("_i64"), false],
  ["extra export", [...names, "rm_diamond_unknown"], false],
  ["duplicate export", [...names, names[0]], false],
  ["empty header and library", [], true],
]) {
  test(`Given ${what}, when exports are checked, then the check fails`, () => {
    const result = run(symbols, empty);
    assert.equal(result.status, 1, result.stdout + result.stderr);
  });
}
