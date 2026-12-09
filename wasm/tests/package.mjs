// Test of the npm package @ricemath/diamond: build with wasm/build-npm.sh, `npm pack` in wasm/js,
// install the tarball offline into a temporary folder, import the package from there and check
// load() with no argument and load(bytes) against the recorded fixture results.
// Usage: node --test wasm/tests/package.mjs
// Optional: RICEMATH_DIAMOND_RESULTS=<fixture_results.tsv> (else made by the fixture_results example).
// Standard library only.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync, existsSync, rmSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { test, after } from 'node:test';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm', 'js');
const pack = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));
const WASM = 'ricemath_diamond_wasm.wasm';
const work = mkdtempSync(join(tmpdir(), 'ricemath-diamond-npm-'));
after(() => rmSync(work, { recursive: true }));

// The same tool folder as tools/gate.sh, for cargo.
const env = { ...process.env, PATH: `${join(homedir(), '.cargo', 'bin')}:${process.env.PATH ?? ''}` };
const run = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, env, encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit'] });

// Given the build script, when it runs, then the module and the licence files are in wasm/js/.
run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
for (const file of [WASM, 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
  assert.ok(existsSync(join(js, file)), `build-npm.sh made no wasm/js/${file}`);
}

const packed = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', work], js))[0];
const tarball = join(work, packed.filename);

// The fixture results: the native transcript of the fixture rows.
let resultsPath = process.env.RICEMATH_DIAMOND_RESULTS;
if (!resultsPath) {
  resultsPath = join(work, 'fixture_results.tsv');
  writeFileSync(resultsPath, run('cargo', ['run', '--offline', '--locked', '--quiet', '-p', 'ricemath-diamond-wasm',
    '--example', 'fixture_results'], root));
}
const rows = readFileSync(resultsPath, 'utf8').split('\n').filter((l) => l.startsWith('R\t')).map((l) => l.split('\t'));
// [R, type, number, case, args, results, status, detail]: the first successful f64 row.
const row = rows.find((r) => r[1] === 'f64' && Number(r[6]) === 0 && r[5] !== '-');
assert.ok(row, 'no successful f64 row in the fixture results');

const view = new DataView(new ArrayBuffer(8));
const toBits = (x) => {
  view.setFloat64(0, x);
  return view.getBigUint64(0).toString(16).padStart(16, '0');
};
const fromBits = (hex) => {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
};
const args = row[4] === '-' ? [] : row[4].split(',').map(fromBits);
const want = row[5].split(',');

test('the tarball lists the .wasm file and only files of the "files" list', () => {
  const names = packed.files.map((f) => f.path).sort();
  assert.ok(names.includes(WASM), `no ${WASM} in ${names.join(', ')}`);
  for (const name of names) {
    assert.ok(name === 'package.json' || pack.files.includes(name), `${name} is not in "files"`);
  }
  for (const name of pack.files) assert.ok(names.includes(name), `${name} of "files" is not packed`);
});

test('the installed package: load() and load(bytes) give the recorded results', async () => {
  const app = join(work, 'app');
  mkdirSync(app);
  writeFileSync(join(app, 'package.json'), '{"name":"app","private":true,"type":"module"}\n');
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', tarball], app);
  const installed = join(app, 'node_modules', '@ricemath', 'diamond');
  const diamond = await import(pathToFileURL(join(installed, 'diamond.js')).href);

  const name = (m) => m.functionNames[Number(row[2])];
  const a = await diamond.load();
  assert.equal(a.version, pack.version);
  assert.deepEqual(Array.from(a.f64.call(name(a), args), toBits), want, `load() ${name(a)} ${row[3]}`);

  const b = await diamond.load(readFileSync(join(installed, WASM)));
  assert.deepEqual(Array.from(b.f64.call(name(b), args), toBits), want, `load(bytes) ${name(b)} ${row[3]}`);
});

// Page metadata: the root Cargo.toml names the repository, and the npm fields must agree with it.
const rootCargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
const cargoField = (key) => {
  const match = rootCargo.match(new RegExp(`^${key}\\s*=\\s*"([^"]*)"`, 'm'));
  assert.ok(match, `Cargo.toml has no "${key}" field`);
  return match[1];
};
const repository = cargoField('repository');
const cargoVersion = cargoField('version');

test('package.json "repository.url" is "git+" + the Cargo.toml repository + ".git", with "directory" "wasm/js"', () => {
  assert.equal(pack.repository?.url, `git+${repository}.git`, 'package.json field "repository.url" does not match Cargo.toml "repository"');
  assert.equal(pack.repository?.directory, 'wasm/js', 'package.json field "repository.directory" is not "wasm/js"');
});

test('package.json "homepage" and "bugs.url" start with the Cargo.toml repository', () => {
  assert.ok(typeof pack.homepage === 'string' && pack.homepage.startsWith(repository), 'package.json field "homepage" does not start with the Cargo.toml repository');
  assert.ok(typeof pack.bugs?.url === 'string' && pack.bugs.url.startsWith(repository), 'package.json field "bugs.url" does not start with the Cargo.toml repository');
});

test('package.json "version" equals the Cargo.toml version', () => {
  assert.equal(pack.version, cargoVersion, 'package.json field "version" differs from the Cargo.toml version');
});

test('package.json "keywords" is a non-empty list', () => {
  assert.ok(Array.isArray(pack.keywords) && pack.keywords.length > 0, 'package.json field "keywords" is missing or empty');
});

test('no file of the packed tarball contains the text "ricemath-diamond-rust"', () => {
  const extract = join(work, 'extract');
  mkdirSync(extract);
  run('tar', ['-xzf', tarball, '-C', extract], work);
  const pkgDir = join(extract, 'package');
  for (const file of packed.files.map((f) => f.path)) {
    const text = readFileSync(join(pkgDir, file), 'latin1');
    assert.ok(!text.includes('ricemath-diamond-rust'), `packed file ${file} contains "ricemath-diamond-rust"`);
  }
});
