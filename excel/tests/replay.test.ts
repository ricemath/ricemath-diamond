import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/diamond.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, numbers, results } from "./lib/fixtures.ts";
const rows = results();
const path = process.env.RICEMATH_DIAMOND_WASM;
assert.ok(path, "RICEMATH_DIAMOND_WASM must name the wasm module");
const diamond = await load(readFileSync(path));
setEngine(diamond);
const added =
  "hermitian_eigen psd_sqrt diamond_bounds diamond_distance_bounds trace_norm operator_norm helstrom_success schatten_norm state_fidelity pauli_diagonal_diamond pauli_channel_diamond qubit_ptm_diamond depolarizing_diamond weyl_channel_diamond dephasing_diamond weyl_channel_choi pauli_twirl".split(
    " ",
  );
// Decode the numbered-call ABI into worksheet scalars and nested ranges.
function argumentsOf(name: string, values: number[]): (number | number[][])[] {
  const args = [...values];
  const scalar = (): number => {
    const value = args.shift();
    assert.ok(value !== undefined);
    return value;
  };
  const range = (count: number = args.length): number[][] => {
    const flat = args.splice(0, count);
    const middle = Math.floor(flat.length / 2);
    return [flat.slice(0, middle), flat.slice(middle)];
  };
  if (["depolarizing_diamond", "dephasing_diamond", "depolarizing_discrimination"].includes(name))
    return args;
  if (["unitary_diamond_from_phases", "copies_for_perfect_discrimination"].includes(name))
    return [range()];
  if (name === "unitary_diamond_copies_from_phases") {
    const copies = scalar();
    return [range(), copies];
  }
  if (name === "unitary_diamond_qubit") return [range(2 * scalar()), range()];
  if (name.includes("discrimination")) {
    const prior = scalar();
    if (name === "unitary_discrimination_from_phases") return [prior, range()];
    if (name === "unitary_discrimination_qubit") return [prior, range(2 * scalar()), range()];
    if (name === "unitary_discrimination_copies_from_phases") {
      const copies = scalar();
      return [prior, range(), copies];
    }
    if (name === "pauli_channel_discrimination") return [prior, scalar(), range(scalar()), range()];
    if (name === "qubit_ptm_discrimination") return [prior, range(scalar()), range()];
  }
  if (name === "qubit_ptm_diamond") return [range(scalar()), range()];
  const d = scalar();
  if (name === "helstrom_success") return [d, scalar(), range(2 * scalar()), range()];
  if (name === "schatten_norm") {
    const p = scalar();
    return [d, range(), p];
  }
  if (["pauli_channel_diamond", "weyl_channel_diamond", "state_fidelity"].includes(name)) {
    return [d, range(scalar() * (name === "state_fidelity" ? 2 : 1)), range()];
  }
  if (
    [
      "choi_from_kraus",
      "choi_output_trace",
      "diamond_bounds",
      "diamond_distance_bounds",
      "diamond_lower_at",
      "diamond_lower_product",
    ].includes(name)
  ) {
    const out = scalar();
    return ["diamond_distance_bounds", "diamond_lower_at", "diamond_lower_product"].includes(name)
      ? [d, out, range(2 * scalar()), range()]
      : [d, out, range()];
  }
  return [d, range()];
}
await test("every f64 wrapper member has exactly one custom function", (): void => {
  const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const member of Object.keys(diamond.f64).filter((name): boolean => name !== "call")) {
    // Excel cells carry numbers, not bigint ratios; precision is selected by the existing wrapper.
    if (/(F32|Ratio)$/.test(member)) {
      const plain = member.replace(/(F32|Ratio)$/, "");
      const base = plain.replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`);
      assert.equal(typeof functions[base as keyof typeof functions], "function", member);
      continue;
    }
    const name = member.replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`);
    assert.equal(
      typeof functions[name as keyof typeof functions],
      "function",
      `missing custom function for ${member}`,
    );
    assert.equal(
      source.match(new RegExp(`@customfunction ${name.toUpperCase()}\\b`, "g"))?.length,
      1,
      member,
    );
  }
});
await test("all 17 earlier custom functions exist", (): void => {
  for (const name of added)
    assert.equal(typeof functions[name as keyof typeof functions], "function", name);
});
await test("all fixture files are represented in the native replay", (): void => {
  const files = fixtures();
  assert.equal(files.length, 12);
  assert.equal(files[0]?.length, 317);
  assert.equal(files[1]?.length, 317);
  assert.equal(files[2]?.length, 34);
  assert.equal(files[3]?.length, 34);
  const expected = files
    .filter((_, i: number): boolean => i % 2 === 0)
    .flat()
    .filter(
      (row: Record<string, string>): boolean =>
        !(row.function === "weyl_channel_choi" && row.variant === "short"),
    );
  assert.equal(rows.length, expected.length);
});
await test("every bound f64 R line returns native bits or its Excel error", (t): void => {
  let replayed = 0;
  for (const row of rows) {
    const [, , id, label, input, output, status, detail] = row;
    assert.ok(id && label && input && output && status && detail);
    const name = diamond.functionNames[Number(id)];
    assert.ok(name);
    const fn = functions[name as keyof typeof functions];
    assert.equal(typeof fn, "function", `missing custom function for ${name}`);
    const args = argumentsOf(name, numbers(input));
    const invoke = (): unknown => Reflect.apply(fn, undefined, args);
    if (Number(status) !== 0) {
      const kind = Number(status) & 255;
      const code = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(
        invoke,
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(code) &&
          (detail === "-" || error.message.includes(`${detail}:`)),
        `${name} ${label}`,
      );
    } else {
      const actual = invoke();
      assert.ok(typeof actual === "number" || Array.isArray(actual));
      const flat = typeof actual === "number" ? [actual] : (actual as number[][]).flat();
      assert.deepEqual(flat.map(bits), output === "-" ? [] : output.split(","), `${name} ${label}`);
      if (Array.isArray(actual)) {
        const width = name.includes("bounds") ? 2 : 1;
        assert.ok((actual as number[][]).every((r: number[]): boolean => r.length === width));
      }
    }
    replayed += 1;
  }
  assert.equal(replayed, rows.length);
  for (const name of diamond.functionNames)
    assert.ok(
      rows.some((row): boolean => diamond.functionNames[Number(row[2])] === name),
      `missing R lines for ${name}`,
    );
  t.diagnostic(`Excel replay: ${String(replayed)} f64 lines; all wrapper members covered`);
});
await test("integer arguments reject fractions, nonfinite values and out-of-range counts", (): void => {
  for (const n of [0, 1.5, NaN, Infinity, 17]) {
    for (const invoke of [
      (): number => functions.pauli_diagonal_diamond(n, []),
      (): number[][] => functions.pauli_twirl(n, []),
      (): number[][] => functions.weyl_channel_choi(n, []),
    ])
      assert.throws(invoke, /#NUM!/);
  }
  assert.throws((): number => functions.pauli_diagonal_diamond(5, []), /#NUM!.*n:/);
  assert.throws((): number[][] => functions.pauli_twirl(3, []), /#NUM!.*n:/);
  assert.throws((): number[][] => functions.weyl_channel_choi(5, []), /#NUM!.*d:/);
});
