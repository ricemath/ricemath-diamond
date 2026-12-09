// Test of the npm page wasm/js/README.md.
// Usage: node --test wasm/tests/readme.mjs [path of the .wasm file]
// The .wasm file is the first argument after "--", else RICEMATH_DIAMOND_WASM, else target/wasm/ricemath_diamond_wasm.wasm.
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
const wasmPath = resolve(root, process.argv[2] ?? process.env.RICEMATH_DIAMOND_WASM ?? 'target/wasm/ricemath_diamond_wasm.wasm');

const SECTIONS = ['# @ricemath/diamond', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];
const OLD_NAME = 'ricemath-diamond-rust';

// The headings outside code blocks, in order.
const headings = (src) => {
  let fenced = false;
  const found = [];
  for (const line of src.split('\n')) {
    if (line.startsWith('```')) fenced = !fenced;
    else if (!fenced && /^#{1,6} /.test(line)) found.push(line.trimEnd());
  }
  return found;
};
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
  for (const { line, url } of all) assert.ok(url.startsWith('https://'), `line ${line}: link ${url} does not start with https://`);
  assert.ok(all.some((l) => l.url === 'https://github.com/ricemath/ricemath-diamond/blob/HEAD/docs/wasm.md'), 'no link to docs/wasm.md');
});

test('no line names ricemath-diamond-rust, and a line that does is named', () => {
  assert.deepEqual(oldNames(text), [], 'wasm/js/README.md names the old repository');
  const bad = oldNames(`a\nsee https://github.com/ricemath/${OLD_NAME}\n`);
  assert.deepEqual(bad, [`line 2: see https://github.com/ricemath/${OLD_NAME}`]);
});

test('the first Node example runs and prints the output of its comments', () => {
  const section = text.split('\n## Example (Node)\n')[1]?.split('\n## ')[0];
  assert.ok(section, 'no section "Example (Node)"');
  const block = section.match(/```js\n([\s\S]*?)\n```/);
  assert.ok(block, 'no js code block in "Example (Node)"');
  const code = block[1];
  // A comment alone on its line is expected output.
  const expected = code.split('\n').filter((l) => l.trimStart().startsWith('//')).map((l) => l.trim().replace(/^\/\/ ?/, ''));
  assert.ok(expected.length > 0, 'the example has no expected output in comments');
  assert.ok(code.includes("from '@ricemath/diamond'"), 'the example does not import @ricemath/diamond');

  // The built package: diamond.js with the .wasm file next to it, as in the tarball.
  const dir = mkdtempSync(join(tmpdir(), 'ricemath-diamond-readme-'));
  after(() => rmSync(dir, { recursive: true }));
  copyFileSync(join(js, 'diamond.js'), join(dir, 'diamond.js'));
  copyFileSync(wasmPath, join(dir, 'ricemath_diamond_wasm.wasm'));
  writeFileSync(join(dir, 'package.json'), '{"name":"readme-example","private":true,"type":"module"}\n');
  writeFileSync(join(dir, 'example.mjs'), code.replace("from '@ricemath/diamond'", "from './diamond.js'"));
  const out = execFileSync(process.execPath, [join(dir, 'example.mjs')], { cwd: dir, encoding: 'utf8' });
  assert.deepEqual(out.trimEnd().split('\n'), expected);
});
