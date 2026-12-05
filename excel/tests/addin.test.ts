/** Metadata, manifest and registration contracts, without Excel. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

const root = resolve(import.meta.dirname, "../..");
function run(cwd: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, ["excel/tools/addin.mjs", ...args], {
    cwd,
    encoding: "utf8",
  });
}
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "diamond-addin-"));
  cpSync(join(root, "excel"), join(dir, "excel"), { recursive: true });
  return dir;
}
function replace(dir: string, file: string, from: string, to: string): void {
  const path = join(dir, "excel", file);
  writeFileSync(path, readFileSync(path, "utf8").replace(from, to));
}

test("Given generated metadata, when checked, then all 37 functions match", () => {
  assert.equal(run(root, "functions-json", "--check").status, 0);
  const text = readFileSync(join(root, "excel/generated/functions.json"), "utf8");
  assert.equal((JSON.parse(text) as { functions: unknown[] }).functions.length, 37);
  assert.ok(text.endsWith("\n"));
});
test("Given changed parameter text, when checked, then name and differing line are reported", () => {
  const dir = sandbox();
  replace(dir, "src/functions.ts", "@param d_in Input dimension", "@param d_in Changed dimension");
  const result = run(dir, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /CHOI_FROM_KRAUS.*line/);
});
test("Given missing descriptions, when generated, then the function is named", () => {
  for (const [from, to] of [
    ["Construct the dimensionless Choi matrix from Kraus operators.", ""],
    ["@param d_out Output dimension, integer 1..16.", "@param d_out"],
  ]) {
    const dir = sandbox();
    assert.ok(from !== undefined && to !== undefined);
    replace(dir, "src/functions.ts", from, to);
    const result = run(dir, "functions-json");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /CHOI_FROM_KRAUS/);
  }
});
test("Given manifest mutations, when checked, then invalid namespace, resource, XML and version fail", () => {
  assert.equal(run(root, "check-manifest").status, 0);
  for (const [from, to] of [
    ["DIAMOND", "WRONG"],
    ["functions.html", "missing.html"],
    ["</OfficeApp>", "</Wrong>"],
    ["0.1.0.0", "0.2.0.0"],
  ]) {
    const dir = sandbox();
    assert.ok(from !== undefined && to !== undefined);
    replace(dir, "manifest.xml", from, to);
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
test("Given registration, when Office is ready, then every metadata id is associated", async () => {
  const metadata = JSON.parse(
    readFileSync(join(root, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  const ids: string[] = [];
  let ready: (() => Promise<void>) | undefined;
  Object.assign(globalThis, {
    Office: {
      onReady: (fn: () => Promise<void>): void => {
        ready = fn;
      },
    },
    CustomFunctions: {
      associate: (id: string): void => {
        ids.push(id);
      },
    },
  });
  await import("../src/register.ts");
  assert.ok(ready);
  const source = readFileSync(join(root, "excel/src/register.ts"), "utf8");
  const mapped = [...source.matchAll(/^  ([A-Z_]+): functions\./gm)].map((m) => m[1]);
  assert.deepEqual(mapped.sort(), metadata.functions.map((f) => f.id).sort());
  assert.equal(ids.length, 0);
});
