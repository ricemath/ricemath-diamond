//! XLL export coverage defers a number form only when its plain UDF exists.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import test from 'node:test';

const root = new URL('../', import.meta.url);
const source = readFileSync(new URL('excel-xll/tests/harness.c', root), 'utf8');
const header = readFileSync(new URL('capi/include/ricemath_diamond.h', root), 'utf8');
mkdirSync(new URL('target/', root), { recursive: true });
const scratch = mkdtempSync(new URL('target/xll-number-forms-', root));
const start = source.includes('static int deferred_number_form(')
  ? source.indexOf('static int deferred_number_form(')
  : source.indexOf('static void exports_have_rows(');
const end = source.indexOf('int main(', start);
assert.ok(start >= 0 && end > start, 'XLL header coverage functions exist');
const driver = `
#include <stdio.h>
#include <string.h>
#include <stddef.h>
typedef void *HMODULE;
static int failures;
static const char *missing;
static const char *const names[] = {
#define UDF(c, id, shape, help) "xll_" #c,
#include "udf_list.h"
#undef UDF
};
#define UDF_COUNT (sizeof(names) / sizeof(names[0]))
static void check(int ok) { if (!ok) { ++failures; } }
static void *GetProcAddress(HMODULE dll, const char *name) {
    if (missing != NULL && strcmp(name, missing) == 0) { return NULL; }
    for (size_t i = 0; i < UDF_COUNT; ++i) {
        if (strcmp(name, names[i]) == 0) { return dll; }
    }
    return NULL;
}
${source.slice(start, end)}
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    missing = argc > 2 ? argv[2] : NULL;
    exports_have_rows((void *)&failures, argv[1]);
    return failures == 0 ? 0 : 1;
}
`;
const driverPath = join(scratch, 'coverage.c');
const executable = join(scratch, 'coverage');
writeFileSync(driverPath, driver);
const compiled = spawnSync('cc', ['-std=c11', '-Wall', '-Wextra', '-Werror',
  '-Iexcel-xll/src', driverPath, '-o', executable], { cwd: root, encoding: 'utf8', timeout: 10000 });
assert.equal(compiled.status, 0, compiled.error?.message ?? compiled.stderr);

function run(text, missing) {
  const input = join(scratch, 'header.h');
  writeFileSync(input, text);
  return spawnSync(executable, [input, ...(missing ? [missing] : [])], {
    cwd: root, encoding: 'utf8', timeout: 1000,
  });
}

test('Given all C forms, when XLL coverage runs, then their plain UDFs suffice', () => {
  const result = run(header);
  assert.equal(result.status, 0, result.error?.message ?? result.stderr);
});

for (const suffix of ['_f32', '_ratio', '_i64']) {
  test(`Given an orphan ${suffix} form, when XLL coverage runs, then it fails`, () => {
    const result = run(`${header}\nint32_t rm_diamond_unknown${suffix}(void);\n`);
    assert.equal(result.status, 1, result.error?.message ?? result.stderr);
    assert.match(result.stderr, new RegExp(`no UDF row for C export rm_diamond_unknown${suffix}`));
  });
}

test('Given an unknown suffix, when XLL coverage runs, then it fails', () => {
  const result = run(`${header}\nint32_t rm_diamond_depolarizing_diamond_other(void);\n`);
  assert.equal(result.status, 1, result.error?.message ?? result.stderr);
  assert.match(result.stderr, /no UDF row for C export rm_diamond_depolarizing_diamond_other/);
});

test('Given a missing plain UDF, when XLL coverage runs, then it still fails', () => {
  const result = run(header, 'xll_depolarizing_diamond');
  assert.equal(result.status, 1, result.error?.message ?? result.stderr);
  for (const suffix of ['', '_f32', '_ratio', '_i64']) {
    assert.ok(result.stderr.includes(`no UDF row for C export rm_diamond_depolarizing_diamond${suffix}\n`));
  }
});
