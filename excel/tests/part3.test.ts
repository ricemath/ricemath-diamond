import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/diamond.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";
const path = process.env.RICEMATH_DIAMOND_WASM;
assert.ok(path, "RICEMATH_DIAMOND_WASM must name the wasm module");
const diamond = await load(readFileSync(path));
setEngine(diamond);
type Input = number | number[][];
function casesFor(angle: number): [string, Input[], Input[]][] {
  const phases = [[0], [angle]];
  const u = [
    [1, 0, 0, 0],
    [0, 0, 1, 0],
  ];
  const v = [
    [1, 0, 0, 0],
    [0, 0, Math.cos(angle), Math.sin(angle)],
  ];
  const j = [Array.from(diamond.f64.choiOfUnitary(2, v))];
  const sigma = [
    [0.5, 0, 0, 0],
    [0, 0, 0.5, 0],
  ];
  const ket = [
    [1, 0],
    [0, 0],
  ];
  const p = [
    [1, 0],
    [0, 0],
  ];
  const q = [[0.25], [0.25, 0.25, 0.25]];
  const a = [[1], [1, 1]];
  const b = [[0, 0, 0]];
  return [
    ["average_gate_fidelity", [2, j], [2, j]],
    ["pauli_transfer_matrix", [1, j], [1, j]],
    ["process_fidelity", [2, j], [2, j]],
    ["unitarity", [1, j], [1, j]],
    ["unitary_diamond_from_phases", [phases], [phases]],
    ["unitary_diamond_qubit", [u, v], [4, u, v]],
    ["unitary_discrimination_from_phases", [0.3, phases], [0.3, phases]],
    ["unitary_discrimination_qubit", [0.3, u, v], [0.3, 4, u, v]],
    ["unitary_diamond_copies_from_phases", [phases, 3], [3, phases]],
    ["unitary_discrimination_copies_from_phases", [0.3, phases, 3], [0.3, 3, phases]],
    ["copies_for_perfect_discrimination", [phases], [phases]],
    ["pauli_channel_discrimination", [angle / 2, 1, p, q], [angle / 2, 1, 4, p, q]],
    ["depolarizing_discrimination", [0.3, 2, angle / 2, 0], [0.3, 2, angle / 2, 0]],
    ["qubit_ptm_discrimination", [angle / 2, a, b], [angle / 2, 3, a, b]],
    ["diamond_lower_at", [2, 2, j, sigma], [2, 2, 16, j, sigma]],
    ["diamond_lower_product", [2, 2, j, ket], [2, 2, 16, j, ket]],
  ];
}
await test("part 3 functions match f64 wrapper bits for two valid inputs", (): void => {
  for (const angle of [0.25, 2]) {
    for (const [name, args, raw] of casesFor(angle)) {
      const member = name.replace(/_([a-z])/g, (_match, letter: string): string =>
        letter.toUpperCase(),
      );
      const fn = functions[name as keyof typeof functions];
      assert.equal(typeof fn, "function", name);
      const actual: unknown = Reflect.apply(fn, undefined, args);
      const expected: unknown = Reflect.apply(
        diamond.f64[member as keyof typeof diamond.f64].bind(diamond.f64),
        undefined,
        raw,
      );
      const flat = (value: unknown): number[] => {
        if (typeof value === "number") return [value];
        if (value instanceof Float64Array) return Array.from(value);
        assert.ok(Array.isArray(value));
        return (value as number[][]).flat();
      };
      assert.deepEqual(flat(actual).map(bits), flat(expected).map(bits), name);
      if (Array.isArray(actual))
        assert.ok((actual as number[][]).every((r): boolean => r.length === 1));
    }
  }
});
await test("each part 3 module maps invalid input to an Excel error", (): void => {
  for (const [name, args, field] of [
    ["average_gate_fidelity", [0, []], "d"],
    ["unitary_diamond_from_phases", [[]], "phases"],
    ["unitary_discrimination_from_phases", [-1, [[0]]], "prior"],
    ["diamond_lower_product", [1, 1, [[1, 0]], [[0, 0]]], "ket"],
  ] as [string, Input[], string][]) {
    assert.throws(
      (): unknown => Reflect.apply(functions[name as keyof typeof functions], undefined, args),
      new RegExp(`#NUM!.*${field}:`),
    );
  }
});
await test("copy counts reject invalid integers and accept the wrapper maximum", (): void => {
  for (const copies of [-1, 0, 0.5, NaN, Infinity, 16777217]) {
    assert.throws(
      (): number => functions.unitary_diamond_copies_from_phases([[0, 1]], copies),
      /#NUM!.*copies:/,
    );
    assert.throws(
      (): number => functions.unitary_discrimination_copies_from_phases(0.5, [[0, 1]], copies),
      /#NUM!.*copies:/,
    );
  }
  assert.equal(
    bits(functions.unitary_diamond_copies_from_phases([[0, 1]], 16777216)),
    bits(diamond.f64.unitaryDiamondCopiesFromPhases(16777216, [[0, 1]])),
  );
});
