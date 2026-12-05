/** Check the user document against the runnable example and generated metadata. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { test } from "node:test";

const root = resolve(import.meta.dirname, "../..");
const marker = "<!-- expected output of excel/examples/example.ts -->";
function document(): string {
  return readFileSync(resolve(root, "docs/excel.md"), "utf8");
}
function outputBlock(doc: string): string {
  const block = /```text\n([\s\S]*?)```/.exec(doc.slice(doc.indexOf(marker) + marker.length));
  assert.ok(doc.includes(marker) && block?.[1], "missing marked example output");
  return block[1];
}
function compareLines(actual: string, expected: string): void {
  const lines = actual.split("\n");
  const wanted = expected.split("\n");
  for (let i = 0; i < Math.max(lines.length, wanted.length); i++) {
    assert.equal(lines[i], wanted[i], `example output line ${String(i + 1)}`);
  }
}
await test("Given the Excel document, when read, then owner steps and all required sections exist", (): void => {
  const doc = document();
  for (const section of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(doc.includes(`## ${section}\n`), section);
  }
  assert.match(doc, /Owner steps/);
  assert.doesNotMatch(doc, /TODO/);
});
await test("Given the wasm module, when the example runs, then each documented output line matches", (): void => {
  const path = process.env.RICEMATH_DIAMOND_WASM;
  assert.ok(path, "RICEMATH_DIAMOND_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", path],
    { cwd: root, encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareLines(result.stdout, outputBlock(document()));
});
await test("Given a changed output line, when compared, then the differing line is named", (): void => {
  const doc = document();
  const expected = outputBlock(doc);
  const lines = expected.trimEnd().split("\n");
  for (const [index, line] of lines.entries()) {
    const changed = outputBlock(doc.replace(line, "changed output"));
    assert.throws(
      (): void => {
        compareLines(expected, changed);
      },
      new RegExp(`example output line ${String(index + 1)}\\b`),
    );
  }
  assert.throws((): void => {
    compareLines(expected, `${expected}extra line\n`);
  }, /example output line/);
});
await test("Given the example source, when read, then the document contains the exact TypeScript", (): void => {
  const source = readFileSync(resolve(root, "excel/examples/example.ts"), "utf8");
  const block = /```ts\n([\s\S]*?)```/.exec(document());
  assert.ok(block?.[1], "missing TypeScript example");
  assert.equal(block[1], source);
});
await test("Given functions.json, when the document is checked, then every Excel id has a table row", (): void => {
  const metadata = JSON.parse(
    readFileSync(resolve(root, "excel/generated/functions.json"), "utf8"),
  ) as { functions: { id: string }[] };
  const doc = document();
  for (const { id } of metadata.functions) {
    assert.ok(doc.includes(`| \`DIAMOND.${id}\` |`), id);
  }
});
