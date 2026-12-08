// Check of the names of wasm/js/diamond.d.ts against wasm/js/diamond.js and the module.
// Usage: node wasm/tests/check-types.mjs <module.wasm>
// Standard library only.
import { readFileSync } from 'node:fs';
import { load } from '../js/diamond.js';

const [wasmPath] = process.argv.slice(2);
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
if (members.length !== m.functionNames.length) {
  faults.push(`Functions has ${members.length} members, the module ${m.functionNames.length} functions`);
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
