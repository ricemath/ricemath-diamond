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

// Reuse the list's examples; use the existing native fixture transcript for matrix forms
// whose shared inventory has no scalar example.
const { examples } = await import('./number-form-examples.mjs');
const transcript = readFileSync(process.env.RICEMATH_DIAMOND_RESULTS ?? 'target/wasm/fixture_results.tsv', 'utf8');
const fromBits = text => {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt('0x' + text));
  return view.getFloat64(0);
};
const samples = new Map(examples);
const validSamples = new Map();
for (const row of transcript.split('\n').filter(line => line.startsWith('R\tf64\t'))) {
  const [, , id, , args, , status] = row.split('\t');
  const name = m.functionNames[Number(id)];
  if (status === '0' && !validSamples.has(name)) validSamples.set(name, args.split(',').map(fromBits));
  if (status === '0' && !samples.has(name)) samples.set(name, validSamples.get(name));
}
const resultOf = fn => {
  try { return fn(); } catch (e) {
    if (!(e instanceof DiamondError)) throw e;
    return { code: e.code, input: e.input };
  }
};
const exact = value => {
  if (Number.isInteger(value)) return BigInt(value);
  let den = 1n;
  let num = value;
  while (!Number.isInteger(num)) { num *= 2; den *= 2n; }
  return {num: BigInt(num), den};
};
// The ABI puts counts before lists; explicit length prefixes stay ordinary numbers.
function ratioArgs(name, args, integers = false) {
  const counts = new Set(['n', 'd', 'd_in', 'd_out', 'copies']);
  const source = readFileSync('wasm/js/diamond.js', 'utf8');
  const raw = new RegExp("\\['\\w+', '" + name + "', '([^']+)'" ).exec(source)[1].split(' ');
  const scalarCount = raw.filter(param => counts.has(param) || param === 'prior' || (['p', 'q'].includes(param) && ['depolarizing_diamond', 'dephasing_diamond', 'depolarizing_discrimination'].includes(name)) || (name === 'schatten_norm' && param === 'p')).length;
  // All real lists in Ratio functions are at the end, with a prefix for each list except the last.
  const listCount = raw.length - scalarCount;
  const flat = args.flat(Infinity);
  const real = value => exact(integers ? Math.trunc(value) : value);
  let at = 0;
  const out = [];
  for (let i = 0; i < scalarCount; i += 1) out.push(counts.has(raw[i]) ? flat[at++] : real(flat[at++]));
  for (let i = 0; i < listCount; i += 1) {
    const per = ['unitary_discrimination_qubit', 'helstrom_success', 'schatten_norm'].includes(name) ? 2 : 1;
    const length = i < listCount - 1 ? flat[at++] : (flat.length - at) / per;
    if (i < listCount - 1) out.push(length);
    out.push(flat.slice(at, at + length * per).map(real));
    at += length * per;
  }
  return out;
}
for (const [, name, , f32, , ratio] of rows) {
  if (!m.functionNames.includes(name)) continue;
  const member = camel(name);
  const args = samples.get(name);
  assert.ok(args, 'missing example or fixture for ' + name);
  if (f32 !== '-') test(`Given ${name} example, F32 equals the native single precision call`, () => {
    const expected = resultOf(() => {
      const r = m.f32[member](...args);
      if (typeof r === 'number') return Math.fround(r);
      if ('lower' in r) return {lower: Math.fround(r.lower), upper: Math.fround(r.upper)};
      return r.map(Math.fround);
    });
    for (const type of ['f64', 'f32']) assert.deepEqual(resultOf(() => m[type][member + 'F32'](...args)), expected);
  });
  if (ratio !== '-') test(`Given ${name} example, mixed and integer Ratio inputs equal plain inputs`, () => {
    for (const integers of [false, true]) {
      const exactArgs = ratioArgs(name, args, integers);
      const rounded = value => Array.isArray(value) ? value.map(rounded) : typeof value === 'bigint' ? Number(value) : typeof value === 'object' ? Number(value.num) / Number(value.den) : value;
      const plain = exactArgs.map(rounded);
      for (const type of ['f64', 'f32']) assert.deepEqual(resultOf(() => m[type][member + 'Ratio'](...exactArgs)), resultOf(() => m[type][member](...plain)));
    }
  });
}

for (const [, name, , , , ratio] of rows) {
  if (ratio === '-' || !m.functionNames.includes(name)) continue;
  test(`Given valid ${name} fixture inputs, Ratio succeeds and rejects bad exact values`, () => {
    const member = camel(name);
    const args = validSamples.get(name);
    assert.ok(args, 'no successful fixture for ' + name);
    const converted = ratioArgs(name, args);
    for (const type of ['f64', 'f32']) assert.deepEqual(m[type][member + 'Ratio'](...converted), m[type][member](...args));
    for (const bad of [2n ** 53n + 1n, {num: 1n, den: 0n}, 2n ** 63n]) {
      let changed = false;
      const change = value => {
        if (Array.isArray(value)) return value.map(change);
        if (changed || typeof value === 'number') return value;
        changed = true;
        return bad;
      };
      const invalid = converted.map(change);
      assert.ok(changed, name);
      assert.throws(() => m.f64[member + 'Ratio'](...invalid), DiamondError);
    }
  });
}
