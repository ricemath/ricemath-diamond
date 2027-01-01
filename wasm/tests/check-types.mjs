// Check of the names of wasm/js/diamond.d.ts against wasm/js/diamond.js and the module.
// Usage: node wasm/tests/check-types.mjs <module.wasm>
// Standard library only.
import { readFileSync } from 'node:fs';
import { load } from '../js/diamond.js';

const [wasmPath = process.env.RICEMATH_DIAMOND_WASM ?? 'target/wasm/ricemath_diamond_wasm.wasm'] = process.argv.slice(2);
if (!wasmPath) {
  console.error('usage: node check-types.mjs <module.wasm>');
  process.exit(2);
}
const here = new URL('../js/', import.meta.url);
const source = readFileSync(new URL('diamond.js', here), 'utf8');
const declarations = readFileSync(new URL('diamond.d.ts', here), 'utf8');
const pack = JSON.parse(readFileSync(new URL('package.json', here), 'utf8'));
const faults = [];

const names = (text, pattern) => [...text.matchAll(pattern)].map((x) => x[1]).sort();
const missing = (a, b) => a.filter((x) => !b.includes(x));
const compare = (what, a, b, left, right) => {
  for (const x of missing(a, b)) faults.push(`${what}: ${x} is in ${left} and not in ${right}`);
  for (const x of missing(b, a)) faults.push(`${what}: ${x} is in ${right} and not in ${left}`);
};

// Value exports: only the forms `export const|function|class`; the names equal the real ones.
if (/^export\s*\{|^export\s+default/m.test(source)) faults.push('diamond.js has `export {` or `export default`');
const written = names(source, /^export\s+(?:async\s+)?(?:const|let|var|function|class)\s+(\w+)/gm);
const real = Object.keys(await import(new URL('diamond.js', here).href)).sort();
compare('value exports', written, real, 'the source', 'the module object');
const declared = names(declarations, /^export\s+(?:declare\s+)?(?:const|function|class)\s+(\w+)/gm);
compare('declarations', real, declared, 'diamond.js', 'diamond.d.ts');

// The members of `Functions` are the keys of the f64 object (and of f32), without `call`.
const body = /export interface Functions \{([^]*?)\n\}/.exec(declarations)?.[1] ?? '';
const members = names(body, /^\s+(\w+)\(/gm);
const m = await load(readFileSync(wasmPath));
for (const type of ['f64', 'f32']) {
  const keys = Object.keys(m[type]).filter((k) => k !== 'call').sort();
  compare(`Functions and ${type}`, members, keys, 'diamond.d.ts', 'the module');
}
if (!/export interface Precision[^{]*\{[^}]*\bcall\(/.test(declarations)) faults.push('Precision has no `call`');
const plainMembers = members.filter(name => !/(F32|Ratio)$/.test(name));
if (plainMembers.length !== m.functionNames.length) {
  faults.push(`Functions has ${members.length} members, the module ${m.functionNames.length} functions`);
}

// D5.4: the raw entry points of the module are exactly the declared ABI, and each one is called.
const ENTRY = ['args', 'call', 'call_f32', 'result_ptr', 'result_len', 'error_ptr', 'function_count',
  'function_name', 'status_name', 'version'].map((n) => `rm_diamond_wasm_${n}`);
// The module also carries the linked C symbols (rm_diamond_* without `wasm_`); only the wasm ABI is compared.
const exported = Object.keys(m.exports).filter((k) => k.startsWith('rm_diamond_wasm_')).sort();
compare('wasm entry points', [...ENTRY].sort(), exported, 'the ABI list', 'the module');
if (!(m.exports.memory instanceof WebAssembly.Memory)) faults.push('the module exports no memory');
const x = /** @type {Record<string, Function>} */ (/** @type {unknown} */ (m.exports));
const cText = (/** @type {number} */ p) => {
  const bytes = new Uint8Array(m.exports.memory.buffer);
  return new TextDecoder().decode(bytes.subarray(p, bytes.indexOf(0, p)));
};
const count = x.rm_diamond_wasm_function_count();
if (count !== 37) faults.push(`function_count is ${count}, B37 needs 37`);
const camel = (/** @type {string} */ s) => s.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
for (let i = 0; i < count; i += 1) {
  const name = cText(x.rm_diamond_wasm_function_name(i));
  if (name !== m.functionNames[i]) faults.push(`function_name(${i}) is ${name}, load has ${m.functionNames[i]}`);
  if (!/^[a-z][a-z0-9_]*$/.test(name)) faults.push(`function_name(${i}) ${name} is not snake_case`);
  if (!members.includes(camel(name))) faults.push(`${name} has no lowerCamelCase member ${camel(name)}`);
}
if (cText(x.rm_diamond_wasm_version()) !== m.version || m.version === '') faults.push('version differs');
if (cText(x.rm_diamond_wasm_status_name(0)) !== 'ok') faults.push('status_name(0) is not ok');
if (x.rm_diamond_wasm_args(16777217) !== 0) faults.push('args above the limit does not answer 0');
// Raw call of depolarizing_diamond(2, 0, 0) in both precisions: status 0, one result value 0.
const depol = m.functionNames.indexOf('depolarizing_diamond');
for (const call of ['rm_diamond_wasm_call', 'rm_diamond_wasm_call_f32']) {
  const at = x.rm_diamond_wasm_args(3);
  new Float64Array(m.exports.memory.buffer, at, 3).set([2, 0, 0]);
  const status = x[call](depol);
  const len = x.rm_diamond_wasm_result_len();
  const out = new Float64Array(m.exports.memory.buffer, x.rm_diamond_wasm_result_ptr(), len);
  if (status !== 0 || len !== 1 || out[0] !== 0) faults.push(`${call}: raw depolarizing call ${status}/${len}/${out[0]}`);
  // Invalid d: the error buffer holds the field name `d` and status 257.
  new Float64Array(m.exports.memory.buffer, x.rm_diamond_wasm_args(3), 3).set([0, 0, 0]);
  const bad = x[call](depol);
  if (bad !== 257 || x.rm_diamond_wasm_error_ptr() === 0) faults.push(`${call}: raw invalid call ${bad}`);
  if (x[call](count) !== 100) faults.push(`${call}: function number ${count} is not BAD_CALL`);
}
// Copy counts are integers in both precisions.
for (const type of ['f64', 'f32']) {
  const n = m[type].copiesForPerfectDiscrimination([0, 0.5]);
  if (!Number.isInteger(n) || n < 1) faults.push(`${type}.copiesForPerfectDiscrimination gives ${n}`);
}

// package.json: publishable (no "private"), version of the root Cargo.toml, the packaged files, no dependencies.
if ('private' in pack) faults.push('package.json has "private"');
const cargo = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8');
const crateVersion = /^version = "([^"]+)"/m.exec(cargo)?.[1];
if (pack.version !== crateVersion) faults.push(`package.json version ${pack.version}, Cargo.toml ${crateVersion}`);
for (const file of ['diamond.js', 'diamond.d.ts', 'ricemath_diamond_wasm.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
  if (!Array.isArray(pack.files) || !pack.files.includes(file)) faults.push(`package.json "files" has no ${file}`);
}
if (pack.publishConfig?.access !== 'public') faults.push('package.json publishConfig.access is not public');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  if (pack[key] !== undefined) faults.push(`package.json has ${key}`);
}

if (faults.length > 0) {
  for (const f of faults) console.error(`types check: ${f}`);
  process.exit(1);
}
console.log(`types check: ${real.length} value exports and ${members.length} functions equal`);
