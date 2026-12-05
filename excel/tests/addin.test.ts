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

await test("Given generated metadata, when checked, then all 37 functions match", () => {
  assert.equal(run(root, "functions-json", "--check").status, 0);
  const text = readFileSync(join(root, "excel/generated/functions.json"), "utf8");
  assert.equal((JSON.parse(text) as { functions: unknown[] }).functions.length, 37);
  assert.ok(text.endsWith("\n"));
});
await test("Given changed parameter text, when checked, then name and differing line are reported", () => {
  const dir = sandbox();
  replace(dir, "src/functions.ts", "@param d_in Input dimension", "@param d_in Changed dimension");
  const result = run(dir, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /CHOI_FROM_KRAUS.*line/);
});
await test("Given missing descriptions, when generated, then the function is named", () => {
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
await test("Given manifest mutations, when checked, then invalid namespace, resource, XML and version fail", () => {
  assert.equal(run(root, "check-manifest").status, 0);
  for (const [from, to] of [
    ["DIAMOND", "WRONG"],
    ["functions.html", "missing.html"],
    ["</OfficeApp>", "</Wrong>"],
    ["0.1.0.0", "0.2.0.0"],
    [
      "https://localhost:3000/excel/src/functions.html",
      "https://example.invalid/excel/src/functions.html",
    ],
  ]) {
    const dir = sandbox();
    assert.ok(from !== undefined && to !== undefined);
    replace(dir, "manifest.xml", from, to);
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
await test("Given registration, when Office is ready, then every metadata id is associated", async () => {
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
      Error,
      ErrorCode: {
        invalidNumber: "invalidNumber",
        notAvailable: "notAvailable",
        invalidValue: "invalidValue",
      },
      associate: (id: string): void => {
        ids.push(id);
      },
    },
  });
  const { registrations } = await import("../src/register.ts");
  assert.ok(ready);
  const mapped = Object.keys(registrations);
  assert.deepEqual(mapped.sort(), metadata.functions.map((f) => f.id).sort());
  assert.equal(ids.length, 0);
  const wasm = readFileSync(
    process.env.RICEMATH_DIAMOND_WASM ?? join(root, "target/wasm/ricemath_diamond_wasm.wasm"),
  );
  Object.assign(globalThis, {
    fetch: (): Promise<Response> => Promise.resolve(new Response(wasm)),
  });
  await ready();
  assert.deepEqual(ids.sort(), mapped.sort());
  assert.throws((): void => {
    registrations.CHOI_OF_UNITARY(0, []);
  }, /invalidNumber/);
});
await test("Given build inputs, when built, then the runtime assets preserve imports", () => {
  const result = run(root, "build", "target/excel/test-dist");
  assert.equal(result.status, 0, String(result.stderr));
  for (const path of [
    "excel/src/register.js",
    "excel/src/engine.js",
    "excel/src/functions.js",
    "wasm/js/diamond.js",
    "excel/src/ricemath_diamond_wasm.wasm",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    assert.ok(readFileSync(join(root, "target/excel/test-dist", path)).length > 0);
  }
});
