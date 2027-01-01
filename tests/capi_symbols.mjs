//! The C export check follows the generated header and rejects symbol drift.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const root = new URL('../', import.meta.url);
const gate = readFileSync(new URL('tools/gate.sh', root), 'utf8');
const section = gate.split('step "C library: header names equal the exported symbols"\n')[1]
  ?.split('\nstep ')[0];
assert.ok(section, 'C export check is present');
const header = readFileSync(new URL('capi/include/ricemath_diamond.h', root), 'utf8');
const names = [...header.matchAll(/^(?:int32_t |size_t |const char \*)(rm_diamond_[a-z0-9_]+)\(/gm)]
  .map((match) => match[1]);
assert.ok(names.some((name) => name.endsWith('_ratio')));
assert.ok(names.some((name) => name.endsWith('_i64')));

function run(symbols, emptyHeader = false) {
  // Replace only external input and scratch-file tools; execute the actual gate step.
  return spawnSync('bash', ['-c', `
set -euo pipefail
mkdir() { :; }
sed() {
  if [ "$#" -eq 3 ]; then
    if [ "$EMPTY_HEADER" = 1 ]; then return 0; fi
    command sed "$@"
  else
    command sed "$@"
  fi
}
nm() { printf '%s' "$SYMBOLS"; }
${section.replaceAll('target/capi/header-names.txt', '/dev/fd/3')
    .replaceAll('target/capi/symbols.txt', '/dev/fd/4')}
`], {
    cwd: root,
    encoding: 'utf8',
    env: { ...process.env, SYMBOLS: symbols.map((name) => `00000000 T ${name}\n`).join(''),
      EMPTY_HEADER: emptyHeader ? '1' : '0' },
    timeout: 5000,
  });
}

test('Given every C form, when exports match the header, then the check passes', () => {
  const result = run(names);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
