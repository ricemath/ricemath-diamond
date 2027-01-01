// Test of the npm page wasm/js/README.md.
// Usage: node --test wasm/tests/readme.mjs
// The .wasm file is RICEMATH_DIAMOND_WASM, else target/wasm/ricemath_diamond_wasm.wasm (made by tools/gate.sh).
// Standard library only.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test, after } from 'node:test';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm', 'js');
const text = readFileSync(join(js, 'README.md'), 'utf8');
const wasmPath = resolve(root, process.env.RICEMATH_DIAMOND_WASM ?? 'target/wasm/ricemath_diamond_wasm.wasm');

const SECTIONS = ['# @ricemath/diamond, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions', '## Errors',
  '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];
const OLD_NAME = 'ricemath-diamond-rust';

// The headings of level 1 and 2 outside code blocks, in order.
const headings = (src) => {
  let fenced = false;
  const found = [];
  for (const line of src.split('\n')) {
    if (line.startsWith('```')) fenced = !fenced;
    else if (!fenced && /^#{1,2} /.test(line)) found.push(line.trimEnd());
  }
  return found;
};
// The fenced blocks of the page: language and text.
const blocks = (src) => [...src.matchAll(/^```(\w*)\n([\s\S]*?)\n```$/gm)].map((b) => ({ lang: b[1], code: b[2] }));
// The links of the page: Markdown targets and bare URLs.
const links = (src) => {
  const found = [];
  src.split('\n').forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)\s]*)\)|<([a-z][a-z0-9+.-]*:[^>\s]*)>|\b((?:https?|ftp):\/\/[^\s)>`]+)/gi)) {
      found.push({ line: i + 1, url: m[1] ?? m[2] ?? m[3] });
    }
  });
  return found;
};
// The lines that name the old repository.
const oldNames = (src) => src.split('\n').flatMap((line, i) => (line.includes(OLD_NAME) ? [`line ${i + 1}: ${line}`] : []));

test('the sections are in the order of the row', () => {
  assert.deepEqual(headings(text), SECTIONS);
});

test('every link starts with https://', () => {
  const all = links(text);
  assert.ok(all.length > 0, 'the page has no link');
  for (const { line, url } of all) assert.ok(url.startsWith('https://') || /^#[a-z0-9-]+$/.test(url), `line ${line}: link ${url} does not start with https://`);
  assert.ok(all.some((l) => l.url === 'https://github.com/ricemath/ricemath-diamond/blob/main/docs/wasm.md'), 'no link to docs/wasm.md');
  assert.ok(all.some((l) => l.url === 'https://github.com/ricemath/ricemath-diamond/issues'), 'no link to the issues page');
});

test('no line names ricemath-diamond-rust, and a line that does is named', () => {
  assert.deepEqual(oldNames(text), [], 'wasm/js/README.md names the old repository');
  const bad = oldNames(`a\nsee https://github.com/ricemath/${OLD_NAME}\n`);
  assert.deepEqual(bad, [`line 2: see https://github.com/ricemath/${OLD_NAME}`]);
});

test('every function of the package has a section', () => {
  const names = readFileSync(join(js, 'diamond.d.ts'), 'utf8').matchAll(/^ {2}(\w+)\(\.\.\.args: Arg\[\]\): \w+;/gm);
  const found = [...names].map((n) => n[1]).filter(name => !/(F32|Ratio)$/.test(name));
  assert.equal(found.length, 37);
  for (const name of found) {
    const at = text.indexOf(`\n### ${name}\n`);
    assert.ok(at >= 0, `no section for ${name}`);
    const sec = text.slice(at + 1).split('\n### ')[0];
    for (const key of ['**In plain words:**', '**Call:**', '**Inputs:**', '**Result:**', '**Errors:**', '**Example:**', '**Method:**']) {
      assert.ok(sec.includes(key), `${name}: no ${key}`);
    }
  }
});

test('each example block runs and prints the text block after it', () => {
  const all = blocks(text);
  const shared = all.find((b, i) => b.lang === 'js' && b.code.includes('const matrix =')).code;
  const dir = mkdtempSync(join(tmpdir(), 'ricemath-diamond-readme-'));
  after(() => rmSync(dir, { recursive: true }));
  copyFileSync(join(js, 'diamond.js'), join(dir, 'diamond.js'));
  copyFileSync(wasmPath, join(dir, 'ricemath_diamond_wasm.wasm'));
  writeFileSync(join(dir, 'package.json'), '{"name":"readme-example","private":true,"type":"module"}\n');
  let count = 0;
  all.forEach((b, i) => {
    const next = all[i + 1];
    if (b.lang !== 'js' || next?.lang !== 'text') return;
    const code = b.code.includes("from '@ricemath/diamond'") ? b.code : `${shared}\n${b.code}`;
    writeFileSync(join(dir, 'example.mjs'), code.replace("from '@ricemath/diamond'", "from './diamond.js'"));
    const out = execFileSync(process.execPath, [join(dir, 'example.mjs')], { cwd: dir, encoding: 'utf8' });
    assert.equal(out.trimEnd(), next.code, `example ${count + 1} prints other text`);
    count += 1;
  });
  assert.ok(count >= 39, `only ${count} examples ran`);
});
