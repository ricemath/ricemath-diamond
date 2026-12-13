/** Replay each formula example of docs/excel.md through the registered functions. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { test } from "node:test";
import { load } from "../../wasm/js/diamond.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const root = resolve(import.meta.dirname, "../..");
const path = process.env.RICEMATH_DIAMOND_WASM;
assert.ok(path, "RICEMATH_DIAMOND_WASM must name the wasm module");
setEngine(await load(readFileSync(path)));
const table = functions as unknown as Record<string, (...args: unknown[]) => unknown>;

function splitTop(text: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < text.length; i += 1) {
    const c = text.charAt(i);
    if (c === "{") depth += 1;
    if (c === "}") depth -= 1;
    if (c === "," && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts;
}

function argument(text: string): unknown {
  if (!text.startsWith("{")) return Number(text);
  return text
    .slice(1, -1)
    .split(";")
    .map((row: string): number[] => row.split(",").map(Number));
}

function show(value: unknown): string {
  if (typeof value === "number") return value.toPrecision(12);
  const rows = value as number[][];
  return rows
    .map((row: number[]): string => row.map((x: number): string => x.toPrecision(12)).join(", "))
    .join("; ");
}

function evaluate(formula: string): string {
  const m = /^=DIAMOND\.(\w+)\((.*)\)$/.exec(formula.trim());
  assert.ok(m?.[1] !== undefined && m[2] !== undefined, `bad formula ${formula}`);
  const fn = table[m[1].toLowerCase()];
  assert.ok(fn, `unknown function ${m[1]}`);
  try {
    return show(fn(...splitTop(m[2]).map(argument)));
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    return error.message;
  }
}

await test("Given docs/excel.md, when each example formula is replayed, then the output equals the page", (): void => {
  const doc = readFileSync(resolve(root, "docs/excel.md"), "utf8");
  const blocks = [...doc.matchAll(/```excel\n([\s\S]*?)```\s*```text\n([\s\S]*?)```/g)];
  assert.ok(blocks.length >= 39, "too few example blocks");
  for (const block of blocks) {
    const formula = block[1] ?? "";
    assert.equal(evaluate(formula), (block[2] ?? "").trim(), formula);
  }
});

await test("Given docs/excel.md, when its function sections are counted, then each function has one", (): void => {
  const doc = readFileSync(resolve(root, "docs/excel.md"), "utf8");
  const ids = JSON.parse(readFileSync(resolve(root, "excel/generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  for (const { id } of ids.functions) {
    assert.ok(doc.includes(`**Call:** \`=DIAMOND.${id}(`), id);
  }
});
