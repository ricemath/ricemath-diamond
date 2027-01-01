// Focused coverage checks for packages that keep their own C-name inventories.
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, readdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
const header = read('capi/include/ricemath_diamond.h');
const names = [...header.matchAll(/^(?:int32_t|const char \*) ?(rm_diamond_\w+)\(/gm)].map((m) => m[1]);

function reasons(language) {
  const rows = read(`${language}/not-in-this-package.tsv`).split('\n').filter((s) => s && !s.startsWith('#'));
  return new Set(rows.map((row) => {
    const [name, reason] = row.split('\t');
    assert.ok(reason, `${language}: no reason for ${name}`);
    assert.ok(names.includes(name), `${language}: unknown exclusion ${name}`);
    return name;
  }));
}

function run(command, args) {
  const result = spawnSync(command, args, { encoding: 'utf8', timeout: 10000 });
  assert.equal(result.status, 0, `${command}: ${result.error ?? ''}\n${result.stdout}\n${result.stderr}`);
}

test('shared coverage checks each of the 12 registered language folders', () => {
  run('python3', ['-I', 'tools/check_language_functions.py']);
});

test('PHP header coverage and its page include explicit number-form deferrals', () => {
  run('php', ['php/tests/coverage.php']);
  run('php', ['php/tests/page.php']);
});

test('Swift header names have a call or an explicit exclusion', () => {
  const omitted = reasons('swift');
  const source = read('swift/Sources/RiceMathDiamond/Diamond.swift');
  for (const name of names) {
    assert.ok(source.includes(`${name}(`) || omitted.has(name), `Swift: ${name}`);
  }
});

test('Kotlin header names have a method or an explicit exclusion', () => {
  const omitted = reasons('kotlin');
  const source = read('kotlin/src/main/kotlin/com/ricemath/diamond/kotlin/Diamond.kt');
  for (const name of names) {
    const base = name.replace(/^rm_diamond_/, '').replace(/_f32$/, '');
    const method = base.replace(/_([a-z])/g, (_, letter) => letter.toUpperCase());
    assert.ok(source.includes(`fun ${method}(`) || omitted.has(name), `Kotlin: ${name}`);
  }
});

test('Java reflection coverage accepts only documented number-form deferrals', () => {
  const output = 'target/java-number-forms/classes';
  const source = 'java/src/main/java/com/ricemath/diamond';
  mkdirSync(output, { recursive: true });
  const inputs = readdirSync(source).filter((name) => name.endsWith('.java')).map((name) => `${source}/${name}`);
  run('javac', ['--release', '22', '-Xlint:all', '-Werror', '-d', output, ...inputs,
    'java/src/test/java/Check.java', 'java/src/test/java/CoverageTest.java']);
  run('java', ['--enable-native-access=ALL-UNNAMED', '-cp', output, 'CoverageTest']);
});
