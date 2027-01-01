//! Number-form coverage and rejection boundaries from the shared inventory.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { load, DiamondError } from '../js/diamond.js';
const m = await load(readFileSync(process.env.RICEMATH_DIAMOND_WASM ?? 'target/wasm/ricemath_diamond_wasm.wasm'));
const rows = readFileSync('docs/number-forms.tsv', 'utf8').trim().split('\n').slice(1).map(line => line.split('\t'));
const page = readFileSync('wasm/js/README.md', 'utf8');
const camel = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
test('Given the inventory, every available form exists or has a page reason', () => {
  for (const [, name, , f32, , ratio] of rows) {
    for (const [kind, state] of [['F32', f32], ['Ratio', ratio]]) {
      if (state === '-') continue;
      if (!m.functionNames.includes(name)) { assert.ok(page.includes(`\`${name}\``), name); continue; }
      for (const precision of ['f64', 'f32']) assert.equal(typeof m[precision][camel(name) + kind], 'function', name + kind);
    }
  }
});
test('Given rounded ratios, unsafe integers, bad denominators and bad types fail', () => {
  for (const precision of ['f64', 'f32']) {
    const fn = m[precision].depolarizingDiamondRatio;
    for (const value of [2n ** 53n + 1n, {num: 1n, den: 0n}, 2n ** 63n, -(2n ** 63n) - 1n, {num: 1, den: 2n}, 0.5]) {
      assert.throws(() => fn(2, value, 0n), DiamondError);
    }
    assert.equal(fn(2, {num: 1n, den: 2n}, 0n), 0.75);
    assert.equal(fn(2, {num: 2n, den: -4n}, {num: -1n, den: 2n}), 0);
  }
});
test('Given an input above f32 range, F32 reports the core error', () => {
  assert.throws(() => m.f64.unitaryDiamondFromPhasesF32([2 ** 128]), DiamondError);
});
