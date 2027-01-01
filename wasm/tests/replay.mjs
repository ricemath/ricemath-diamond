// Replay of the fixture rows under Node: every `R` line of the native example is called through
// `call` of the module, and status, bits (NaN by bits) and detail field must equal the native ones.
// Usage: node wasm/tests/replay.mjs <module.wasm> <fixture_results.tsv>
// Standard library only.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, DiamondError } from '../js/diamond.js';

const [wasmPath = process.env.RICEMATH_DIAMOND_WASM ?? 'target/wasm/ricemath_diamond_wasm.wasm',
  tsvPath = process.env.RICEMATH_DIAMOND_RESULTS ?? 'target/wasm/fixture_results.tsv'] = process.argv.slice(2);
if (!wasmPath || !tsvPath) {
  console.error('usage: node replay.mjs <module.wasm> <fixture_results.tsv>');
  process.exit(2);
}
const MAX_PRINTED = 20;
const differences = [];
const note = (text) => differences.push(text);

const bytes = readFileSync(wasmPath);
const module = await WebAssembly.compile(bytes);
const imports = WebAssembly.Module.imports(module);
if (imports.length !== 0) {
  note(`the module has imports: ${imports.map((i) => `${i.module}.${i.name}`).join(', ')}`);
}
const m = await load(module);

const view = new DataView(new ArrayBuffer(8));
const toBits = (x) => {
  view.setFloat64(0, x);
  return view.getBigUint64(0).toString(16).padStart(16, '0');
};
const fromBits = (hex) => {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
};
const list = (text) => (text === '-' ? [] : text.split(','));
const bitsOf = (values) => Array.from(values, toBits);
const same = (a, b) => a.length === b.length && a.every((x, i) => x === b[i]);

const lines = readFileSync(tsvPath, 'utf8').split('\n').filter((l) => l !== '');
const last = lines[lines.length - 1] ?? '';
const end = last.startsWith('END ') ? Number(last.slice(4)) : -1;
const rows = lines.filter((l) => l.startsWith('R\t'));
if (end !== rows.length) note(`the file has ${rows.length} rows, the END line says ${end}`);

const seen = { f64: new Set(), f32: new Set() };
const samples = new Map();
let equal = 0;
rows.forEach((line, index) => {
  const [, type, number, kase, argText, resultText, statusText, detail] = line.split('\t');
  const precision = m[type];
  const name = m.functionNames[Number(number)];
  const at = `row ${index + 1} ${type} ${name} ${kase}`;
  if (precision === undefined || name === undefined) {
    note(`${at}: unknown type or function number`);
    return;
  }
  if (Number(statusText) === 0) seen[type].add(Number(number));
  const args = list(argText).map(fromBits);
  let status = 0;
  let field = '-';
  let result = [];
  try {
    result = bitsOf(precision.call(name, args));
  } catch (e) {
    if (!(e instanceof DiamondError)) throw e;
    status = e.status;
    field = e.input === '' ? '-' : e.input;
  }
  if (Number(statusText) === 0 && !samples.has(`${type}:${name}`)) {
    samples.set(`${type}:${name}`, { args, want: list(resultText) });
  }
  const want = list(resultText);
  if (status !== Number(statusText)) note(`${at}: status ${status}, native ${statusText}`);
  else if (field !== detail) note(`${at}: detail field ${field}, native ${detail}`);
  else if (!same(result, want)) note(`${at}: bits ${result.join(',')}, native ${want.join(',')}`);
  else equal += 1;
});

for (const type of ['f64', 'f32']) {
  m.functionNames.forEach((name, number) => {
    if (!seen[type].has(number)) note(`no ${type} row for function ${number} ${name}`);
  });
}

// Given every declared named member, when called in either precision, then its bits
// match the native core transcript, including all eigenvectors and output arrays.
for (const type of ['f64', 'f32']) {
  const precision = m[type];
  const members = Object.keys(precision).filter((name) => name !== 'call' && !/(F32|Ratio)$/.test(name));
  assert.equal(members.length, m.functionNames.length);
  for (const name of m.functionNames) {
    const member = name.replace(/_([a-z])/g, (_, letter) => letter.toUpperCase());
    assert.ok(members.includes(member), `missing member ${type}.${member}`);
    const sample = samples.get(`${type}:${name}`);
    assert.ok(sample, `missing successful ${type} ${name} row`);
    const value = precision[member](...sample.args);
    const flat = typeof value === 'number' ? [value]
      : 'lower' in value ? [value.lower, value.upper] : Array.from(value);
    assert.deepEqual(bitsOf(flat), sample.want, `${type}.${member}`);
  }

  // Given several invalid arguments, the first logical argument wins. NoValue
  // is reachable through equal phases without depending on Jacobi convergence.
  for (const [name, args, status, field, code] of [
    ['depolarizing_diamond', [0, NaN, NaN], 257, 'd', 'invalid_input'],
    ['depolarizing_diamond', [2, NaN, NaN], 513, 'p', 'invalid_input'],
    ['depolarizing_diamond', [2, 0, NaN], 769, 'q', 'invalid_input'],
    ['copies_for_perfect_discrimination', [0, 0], 2, '', 'no_value'],
    ['not_a_function', [], 100, '', 'bad_call'],
    ['trace_norm', [], 100, '', 'bad_call'],
    ['depolarizing_diamond', [2, 0, 0, 1], 100, '', 'bad_call'],
  ]) {
    assert.throws(() => precision.call(name, args), (error) => {
      assert.ok(error instanceof DiamondError);
      assert.equal(error.status, status);
      assert.equal(error.input, field);
      assert.equal(error.code, code);
      if (status === 100 && name !== 'not_a_function') assert.equal(error.reason, '');
      else assert.ok(error.reason.length > 0);
      return true;
    });
  }
  assert.deepEqual(bitsOf(precision.call('depolarizing_diamond', [2, 0, 0])),
    bitsOf([0]), 'successful call after errors');
}

// The status-name boundary accepts every ABI class even though wasm call cannot
// emit NullPointer (owned memory), Panic (traps), or Unknown (two core variants).
for (const [kind, code] of ['ok', 'invalid_input', 'no_value', 'null_pointer',
  'panic', 'unknown_error', 'unknown_status'].entries()) {
  const pointer = m.exports.rm_diamond_wasm_status_name(kind + 512);
  const memory = new Uint8Array(m.exports.memory.buffer);
  const end = memory.indexOf(0, pointer);
  assert.equal(new TextDecoder().decode(memory.subarray(pointer, end)), code);
  if (kind !== 0) assert.equal(new DiamondError(kind + 512, 'p', 'boundary').code, code);
}

if (differences.length > 0) {
  for (const text of differences.slice(0, MAX_PRINTED)) console.error(`wasm replay: ${text}`);
  console.error(`wasm replay: ${differences.length} differences`);
  process.exit(1);
}
console.log(`wasm replay: ${equal} fixture rows with equal bits`);
