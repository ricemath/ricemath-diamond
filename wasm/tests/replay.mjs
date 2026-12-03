// Replay of the fixture rows under Node: every `R` line of the native example is called through
// `call` of the module, and status, bits (NaN by bits) and detail field must equal the native ones.
// Usage: node wasm/tests/replay.mjs <module.wasm> <fixture_results.tsv>
// Standard library only.
import { readFileSync } from 'node:fs';
import { load, DiamondError } from '../js/diamond.js';

const [wasmPath, tsvPath] = process.argv.slice(2);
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
  seen[type].add(Number(number));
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
  if (type === 'f64' && !samples.has(name)) samples.set(name, args);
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

// Three named members give the bits of `call`: a number, a list and a pair of bounds.
const members = [
  ['traceNorm', 'trace_norm', (r) => [r]],
  ['hermitianEigenvalues', 'hermitian_eigenvalues', (r) => Array.from(r)],
  ['diamondBounds', 'diamond_bounds', (r) => [r.lower, r.upper]],
];
for (const [member, name, flatten] of members) {
  const args = samples.get(name);
  if (args === undefined) {
    note(`no f64 row for ${name}`);
    continue;
  }
  const viaMember = bitsOf(flatten(m.f64[member](...args)));
  const viaCall = bitsOf(m.f64.call(name, args));
  if (!same(viaMember, viaCall)) note(`member ${member}: ${viaMember.join(',')}, call ${viaCall.join(',')}`);
}

if (differences.length > 0) {
  for (const text of differences.slice(0, MAX_PRINTED)) console.error(`wasm replay: ${text}`);
  console.error(`wasm replay: ${differences.length} differences`);
  process.exit(1);
}
console.log(`wasm replay: ${equal} fixture rows with equal bits`);
