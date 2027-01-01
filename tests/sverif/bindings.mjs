// Recheck existing binding tests with fresh native artifacts; no implementation is repaired.
// Build artifacts and the native transcript as documented in docs/sverif/report.md first.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const root = fileURLToPath(new URL('../../', import.meta.url));
const wasm = 'target/wasm32-unknown-unknown/release/ricemath_diamond_wasm.wasm';
const results = `${root}target/sverif-recheck/fixture_results.tsv`;
const env = {
  ...process.env,
  RICEMATH_DIAMOND_LIB: `${root}target/release/libricemath_diamond_capi.so`,
  RICEMATH_DIAMOND_RESULTS: results,
  PYTHONPATH: `${root}python`,
  CGO_ENABLED: '1',
  GOPROXY: 'off',
  GOMAXPROCS: '2',
};

function check(command, args) {
  const output = execFileSync(command, args, {
    cwd: root,
    env,
    encoding: 'utf8',
    timeout: 55000,
    maxBuffer: 4 * 1024 * 1024,
  });
  const shown = command === 'go'
    ? output.split('\n').filter((line) => /^(=== RUN   [^/]+$|--- |PASS|ok\s)/.test(line)).join('\n') + '\n'
    : output;
  process.stdout.write(shown);
  assert.doesNotMatch(output, /--- SKIP:|\b[1-9][0-9]* skipped\b/, 'a named binding check was skipped');
}

test('wasm declaration inventory', () => {
  check(process.execPath, ['wasm/tests/check-types.mjs', wasm]);
});

test('wasm replay and error translation', () => {
  check(process.execPath, ['wasm/tests/replay.mjs', wasm, results]);
});

test('Python ctypes replay and error translation', () => {
  check('python3', ['-m', 'pytest', '-q', '-p', 'no:cacheprovider',
    'python/tests/test_replay.py', 'python/tests/test_part2.py']);
});

test('Go cgo replay, inventory and error translation', () => {
  check('go', ['-C', 'go', 'test', '-tags', 'ricemath_capi', '-count=1', '-v', '-p', '2',
    '-run', '^(TestAgreement|TestNativeReplay|TestBoundaryErrorOrder|TestStatusClasses|TestPureFunctionInventory)$',
    './cgo']);
});

test('Octave replay, errors and examples', () => {
  check('octave', ['--no-gui', '--no-window-system', '--norc', '--quiet', '--eval',
    "addpath('matlab/src', 'matlab/generated', 'target/sverif-recheck/matlab', 'matlab/tests'); " +
    "names = {'test_replay', 'test_errors', 'test_part1'}; failures = 0; " +
    "for k = 1:numel(names); [passed, total] = test(names{k}, 'quiet'); " +
    "printf('%s: %d of %d passed\\n', names{k}, passed, total); " +
    "failures = failures + max(total - passed, 1 - total); end; assert(failures == 0);"]);
});
