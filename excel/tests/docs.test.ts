/** Check the user document against the runnable example and generated metadata. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { test } from "node:test";
import { load } from "../../wasm/js/diamond.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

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
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(doc.includes(`## ${section}\n`), section);
  }
  for (const section of ["How it works", "Build and sideload", "Lint and tests", "Example"]) {
    assert.ok(doc.includes(`### ${section}\n`), section);
  }
  assert.match(doc, /Owner steps/);
  assert.doesNotMatch(doc, /TODO/);
});
function cellText(formula: string): string {
  const call = /^=DIAMOND\.([A-Z0-9_]+)\((.*)\)$/s.exec(formula);
  assert.ok(call?.[1] !== undefined && call[2] !== undefined, formula);
  const list = call[2].replaceAll("{", "[[").replaceAll("}", "]]").replaceAll(";", "],[");
  const args = JSON.parse(`[${list}]`) as unknown[];
  const name = call[1].toLowerCase() as keyof typeof functions;
  const fn = functions[name] as unknown as (...rest: unknown[]) => number | number[][];
  try {
    const value = fn(...args);
    if (typeof value === "number") return value.toPrecision(12);
    return value.map((row) => row.map((x) => x.toPrecision(12)).join(", ")).join("; ");
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    return error.message;
  }
}
await test("Given each function section, when its formula is replayed, then the cell value matches the page", async (): Promise<void> => {
  const path = process.env.RICEMATH_DIAMOND_WASM;
  assert.ok(path, "RICEMATH_DIAMOND_WASM must name the wasm module");
  setEngine(await load(readFileSync(path)));
  const pattern =
    /```excel\n(=[^\n]*)\n```\s*Cell value \(12 significant digits\):\s*```text\n([^`]*)```/g;
  const found = [...document().matchAll(pattern)];
  assert.ok(found.length >= 38, "too few formula examples");
  for (const [index, hit] of found.entries()) {
    assert.equal(
      cellText(hit[1] ?? ""),
      (hit[2] ?? "").trimEnd(),
      `formula example ${String(index + 1)}`,
    );
  }
  assert.notEqual(cellText("=DIAMOND.TRACE_NORM(2,{1,0,0,0;0,0,3,0})"), "changed");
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
