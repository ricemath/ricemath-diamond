// Given a missing prerequisite or an unpinned action, when the gate runs, then it fails closed.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const repo = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const gatePath = join(repo, 'tools/gate.sh');
const gateText = readFileSync(gatePath, 'utf8');
const tools = 'c++ cargo cc clang-tidy cppcheck dotnet g++ gcc go gofumpt goimports golangci-lint java javac javadoc nm node perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];
const hash40 = 'a'.repeat(40);

function runGate({ missingTool, missingTarget, rustupFails = false, module } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    for (const tool of tools) {
      if (tool === missingTool) continue;
      let body = 'exit 0';
      if (tool === 'cargo') body = 'echo "unexpected cargo invocation" >&2; exit 73';
      if (tool === 'rustup') {
        body = rustupFails
          ? 'exit 9'
          : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`;
      }
      if (tool === 'perl' && module === 'FFI::Platypus') body = "[[ \"$1\" != '-MFFI::Platypus' ]]";
      if (tool === 'perl' && module === 'Test2::V0') body = "[[ \"$1\" != '-MTest2::V0' ]]";
      if (tool === 'python3' && module === 'pytest') body = 'exit 1';
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    return spawnSync('/bin/bash', [gatePath], {
      env: { HOME: root, PATH: bin },
      encoding: 'utf8',
      timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function assertClosed(result, message) {
  assert.equal(result.error, undefined, result.error && result.error.message);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  const output = result.stdout + result.stderr;
  assert.equal(result.stderr.includes(message), true, output);
  assert.equal(/SKIPPED|GATE GREEN|unexpected cargo invocation/.test(output), false, output);
}

for (const tool of tools) {
  test(`Given no ${tool}, when tools/gate.sh runs, then it exits 1 before cargo`, () => {
    assertClosed(runGate({ missingTool: tool }), `gate: ERROR: required tool ${tool} is not installed`);
  });
}

for (const target of targets) {
  test(`Given no ${target}, when tools/gate.sh runs, then it names that Rust target`, () => {
    assertClosed(
      runGate({ missingTarget: target }),
      `gate: ERROR: required Rust target ${target} is not installed (rustup target add ${target})`,
    );
  });
}

test('Given rustup cannot list targets, when tools/gate.sh runs, then it says so', () => {
  assertClosed(runGate({ rustupFails: true }), 'gate: ERROR: cannot list installed Rust targets');
});

for (const module of ['FFI::Platypus', 'Test2::V0']) {
  test(`Given Perl module ${module} is missing, when tools/gate.sh runs, then it says so`, () => {
    assertClosed(runGate({ module }), `gate: ERROR: required Perl module ${module} is missing`);
  });
}

test('Given Python module pytest is missing, when tools/gate.sh runs, then it says so', () => {
  assertClosed(runGate({ module: 'pytest' }), 'gate: ERROR: required Python module pytest is missing');
});

function pinScript() {
  const start = gateText.indexOf('step "workflow actions are pinned by full commit hash"');
  const end = gateText.indexOf('\nstep ', start + 1);
  assert.equal(start >= 0 && end > start, true);
  return [
    'set -euo pipefail',
    'step() { :; }',
    "fail() { printf 'gate: ERROR: %s\\n' \"$*\" >&2; exit 1; }",
    gateText.slice(start, end),
  ].join('\n');
}

function runPin(dir) {
  return spawnSync('/bin/bash', ['-s'], {
    cwd: dir,
    input: pinScript(),
    encoding: 'utf8',
    timeout: 5000,
  });
}

function withWorkflow(body) {
  const root = mkdtempSync(join(tmpdir(), 'gate-pins-'));
  try {
    if (body !== null) {
      mkdirSync(join(root, '.github/workflows'), { recursive: true });
      if (body !== '') writeFileSync(join(root, '.github/workflows/ci.yml'), body);
    }
    return runPin(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('Given no workflow file, when the pin step runs, then it passes', () => {
  const result = runPin(repo);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  const absent = withWorkflow(null);
  assert.equal(absent.status, 0, absent.stdout + absent.stderr);
});

test('Given an unpinned uses line, when the pin step runs, then it fails', () => {
  const result = withWorkflow('    uses: actions/checkout@v4\n');
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.equal(
    result.stderr.includes('gate: ERROR: workflow action must be pinned by full commit hash'),
    true,
    result.stderr,
  );
});

test('Given a pinned uses line, when the pin step runs, then it passes', () => {
  const result = withWorkflow(`    uses: actions/checkout@${hash40} # v4\n`);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('Given a pinned action subpath, when the pin step runs, then it passes', () => {
  const result = withWorkflow(`  - uses: owner/repo/path/action@${hash40} # v1\n`);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const [name, line] of [
  ['a short hash', `    uses: actions/checkout@${'a'.repeat(39)} # v4`],
  ['a missing tag comment', `    uses: actions/checkout@${hash40}`],
  ['a non-hex hash', `    uses: actions/checkout@${'g'.repeat(40)} # v4`],
]) {
  test(`Given ${name}, when the pin step runs, then it fails`, () => {
    const result = withWorkflow(`${line}\n`);
    assert.equal(result.status, 1, result.stdout + result.stderr);
  });
}

test('Given tools/gate.sh, when it is read, then only specified Excel and XLL skips remain', () => {
  const excelStart = gateText.indexOf('JS_TOOLS="${RICEMATH_JS_TOOLS:');
  const xllStart = gateText.indexOf('\nXLL_CC=');
  assert.notEqual(excelStart, -1, 'Excel steps follow the mandatory gate steps');
  assert.ok(xllStart > excelStart, 'XLL steps follow the Excel steps');
  const skips = gateText.slice(0, excelStart).split('\n').filter((line) => line.includes('SKIPPED'));
  assert.deepEqual(
    skips.map((line) => line.match(/SKIPPED: [^"]+/)[0]),
    ['SKIPPED: no C files', 'SKIPPED: no JavaScript files'],
  );
  const excelSkips = gateText.slice(excelStart, xllStart).split('\n').filter((line) => line.includes('SKIPPED'));
  assert.deepEqual(excelSkips.map((line) => line.match(/SKIPPED: [^"]+/)[0]), [
    'SKIPPED: node',
    'SKIPPED: excel/tools/addin.mjs',
    'SKIPPED: @types/node',
    'SKIPPED: tsc',
    'SKIPPED: eslint/typescript-eslint',
    'SKIPPED: prettier',
    'SKIPPED: node',
    'SKIPPED: excel/manifest.xml',
    'SKIPPED: node or wasm target',
    'SKIPPED: node or tsc',
    'SKIPPED: excel/tools/addin.mjs',
  ]);
  const xllSkips = gateText.slice(xllStart).split('\n').filter((line) => line.includes('SKIPPED'));
  assert.deepEqual(xllSkips.map((line) => line.match(/SKIPPED: [^"]+/)[0]), [
    'SKIPPED: $XLL_CC',
    'SKIPPED: Rust target $XLL_TARGET',
    'SKIPPED: clang-tidy',
    'SKIPPED: cppcheck',
    'SKIPPED: wine',
  ]);
  assert.equal(/\bhave_go\b|\bhave\(\)/.test(gateText), false);
  assert.equal(gateText.includes('CGO_ENABLED=0 go test'), false);
  assert.equal(gateText.includes('rustup target list | grep'), false);
  const listed = gateText.match(/for tool in ([^;]+);/)[1].trim().split(/\s+/);
  assert.deepEqual(listed, tools);
  assert.deepEqual([...gateText.matchAll(/^require_target (\S+)$/gm)].map((match) => match[1]), targets);
});

for (const missing of ['compiler', 'target', 'wine']) {
  test(`Given no XLL ${missing}, when the XLL steps run, then they skip and end green`, () => {
    const root = mkdtempSync(join(tmpdir(), 'gate-xll-'));
    try {
      const stub = (name, body) => writeFileSync(join(root, name), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
      if (missing !== 'compiler') stub('x86_64-w64-mingw32-gcc', 'exit 0');
      stub('rustup', missing === 'target' ? 'exit 0' : 'echo x86_64-pc-windows-gnu');
      stub('grep', 'exec /usr/bin/grep "$@"');
      const start = gateText.indexOf('\nXLL_CC=');
      let script = gateText.slice(start);
      if (missing === 'wine') {
        script = script.replace(/step "XLL: capi static library[\s\S]*?(?=step "XLL: UDF harness)/, '');
      }
      const result = spawnSync('/bin/bash', ['-s'], {
        env: { PATH: root },
        input: `set -euo pipefail\nstep() { printf '%s\\n' "$*"; }\n${script}`,
        encoding: 'utf8', timeout: 5000,
      });
      assert.equal(result.error, undefined);
      assert.equal(result.status, 0, result.stdout + result.stderr);
      const reason = { compiler: 'x86_64-w64-mingw32-gcc', target: 'Rust target x86_64-pc-windows-gnu', wine: 'wine' }[missing];
      assert.equal(result.stdout.split(`SKIPPED: ${reason}`).length - 1, missing === 'wine' ? 1 : 4);
      assert.match(result.stdout, /GATE GREEN\n$/);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
}

function runRelease(citation, zenodo) {
  const root = mkdtempSync(join(tmpdir(), 'gate-release-'));
  try {
    writeFileSync(join(root, 'CITATION.cff'), citation);
    writeFileSync(join(root, '.zenodo.json'), zenodo);
    const start = gateText.indexOf('step "release files: CITATION.cff and .zenodo.json"');
    const end = gateText.indexOf('\nstep ', start + 1);
    assert.equal(start >= 0 && end > start, true, 'release validation step exists');
    return spawnSync('/bin/bash', ['-s'], {
      cwd: root,
      input: ['set -euo pipefail', 'step() { :; }', gateText.slice(start, end)].join('\n'),
      encoding: 'utf8',
      timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

const citation = readFileSync(join(repo, 'CITATION.cff'), 'utf8');
const zenodoPath = join(repo, '.zenodo.json');

test('Given real release files, when the release step runs, then it passes with blank owner fields', () => {
  const result = runRelease(citation, readFileSync(zenodoPath, 'utf8'));
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('Given a filled CITATION.cff doi, when the release step runs, then it fails', () => {
  const result = runRelease(`${citation}\ndoi: "10.0000/example"\n`, readFileSync(zenodoPath, 'utf8'));
  assert.equal(result.status, 1, result.stdout + result.stderr);
});

test('Given a filled Zenodo doi, when the release step runs, then it fails', () => {
  const zenodo = JSON.parse(readFileSync(zenodoPath, 'utf8'));
  zenodo.doi = '10.0000/example';
  const result = runRelease(citation, JSON.stringify(zenodo));
  assert.equal(result.status, 1, result.stdout + result.stderr);
});

for (const [name, changeCitation, changeZenodo] of [
  ['a CITATION orcid', (text) => `${text}\n    orcid: "filled"\n`, () => {}],
  ['a CITATION release date', (text) => `${text}\ndate-released: "2026-12-04"\n`, () => {}],
  ['a wrong CFF version', (text) => text.replace('cff-version: 1.2.0', 'cff-version: 1.1.0'), () => {}],
  ['a missing CFF title', (text) => text.replace(/^title:.*\n/m, ''), () => {}],
  ['a wrong CFF license', (text) => text.replace('license: "MIT OR Apache-2.0"', 'license: "MIT"'), () => {}],
  ['a mismatched title', (text) => text, (data) => { data.title = 'other'; }],
  ['a wrong Zenodo license', (text) => text, (data) => { data.license = 'MIT'; }],
  ['a publication date', (text) => text, (data) => { data.publication_date = '2026-12-04'; }],
  ['a second creator with an orcid', (text) => text, (data) => { data.creators.push({ name: 'Example', orcid: 'filled' }); }],
]) {
  test(`Given ${name}, when the release step runs, then it fails`, () => {
    const zenodo = JSON.parse(readFileSync(zenodoPath, 'utf8'));
    changeZenodo(zenodo);
    const result = runRelease(changeCitation(citation), JSON.stringify(zenodo));
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: release files:/);
  });
}

test('Given explicit empty CFF owner fields, when the release step runs, then it passes', () => {
  const result = runRelease(`${citation}\norcid: ""\ndoi: ""\ndate-released: ""\n`, readFileSync(zenodoPath, 'utf8'));
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('Given invalid JSON, when the release step runs, then it fails', () => {
  const result = runRelease(citation, '{');
  assert.equal(result.status, 1, result.stdout + result.stderr);
});

test('Given the CI workflow, when read, then push and pull requests run setup, prerequisite tests and the gate', () => {
  const workflow = readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^jobs:\n  gate:\n    runs-on: ubuntu-24\.04$/m);
  assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/);
  assert.equal(workflow.includes('dtolnay/rust-toolchain'), false);
  assert.match(workflow, /node-version: 22\.22\.1/);
  assert.match(workflow, /go-version: '1\.26\.11'\n\s+cache: false/);
  assert.match(workflow, /- run: bash \.github\/workflows\/gate-setup\.sh\n\s+- run: node --test \.github\/workflows\/gate-prerequisites\.mjs\n\s+- run: nice -n 10 tools\/gate\.sh/);
  const pins = runPin(repo);
  assert.equal(pins.status, 0, pins.stdout + pins.stderr);
  const syntax = spawnSync('/bin/bash', ['-n', join(repo, '.github/workflows/gate-setup.sh')], { encoding: 'utf8' });
  assert.equal(syntax.status, 0, syntax.stdout + syntax.stderr);
});

function runPackage(list, exitCode = 0) {
  const root = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    mkdirSync(join(root, 'bin'));
    writeFileSync(join(root, 'list.txt'), list);
    writeFileSync(join(root, 'bin/cargo'), `#!/bin/sh\ncat "${join(root, 'list.txt')}"\nexit ${exitCode}\n`, { mode: 0o755 });
    const start = gateText.indexOf('step "crates.io package: file list and size"');
    const end = gateText.indexOf('\nstep ', start + 1);
    assert.equal(start >= 0 && end > start, true, 'crates.io package step exists');
    return spawnSync('/bin/bash', ['-s'], {
      cwd: root,
      input: ['set -euo pipefail', 'step() { :; }', gateText.slice(start, end)].join('\n'),
      encoding: 'utf8',
      env: { ...process.env, PATH: `${join(root, 'bin')}:${process.env.PATH}` },
      timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function repoPackageList() {
  const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], { cwd: repo, encoding: 'utf8', timeout: 30000 });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  return result.stdout;
}

test('Given the package list of this repository, when the crates.io step runs, then it passes and prints count and size', () => {
  const result = runPackage(repoPackageList());
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test('Given an extra path tools/gate.sh, when the crates.io step runs, then it fails and names the path', () => {
  const result = runPackage(`${repoPackageList()}tools/gate.sh\n`);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: path not allowed in the package: tools\/gate\.sh/);
});

test('Given a list without LICENSE-MIT, when the crates.io step runs, then it fails', () => {
  const list = repoPackageList().split('\n').filter((line) => line !== 'LICENSE-MIT').join('\n');
  const result = runPackage(list);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /required path missing from the package: LICENSE-MIT/);
});

test('Given a cargo that exits 1, when the crates.io step runs, then it fails', () => {
  const result = runPackage('Cargo.toml\nREADME.md\nLICENSE-MIT\nLICENSE-APACHE\nsrc/lib.rs\n', 1);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m);
  assert.match(workflow, /^permissions:\n  contents: read\n/m);
  assert.equal(workflow.includes('secrets.'), false);
  const publish = workflow.slice(workflow.indexOf('\n  publish-crate:'));
  const check = workflow.slice(workflow.indexOf('\n  check:'), workflow.indexOf('\n  publish-crate:'));
  assert.match(publish, /needs: check\n/);
  assert.match(publish, /if: startsWith\(github\.ref, 'refs\/tags\/v'\)\n/);
  assert.match(publish, /environment: crates-io\n/);
  assert.match(publish, /permissions:\n      contents: read\n      id-token: write\n/);
  assert.match(publish, /id: exists\n/);
  assert.match(publish, /run: cargo publish --locked\n\s+if: steps\.exists\.outputs\.found == 'false'\n\s+env:\n\s+CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/);
  assert.equal(check.includes('tools/gate.sh'), false);
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  for (const line of workflow.split('\n').filter((l) => /^\s*(-\s+)?uses:/.test(l))) {
    assert.match(line, /@[0-9a-f]{40} # \S+$/);
  }
}

const releaseText = () => readFileSync(join(repo, '.github/workflows/release.yml'), 'utf8');

test('Given the release workflow, when read, then it publishes only from a v tag through trusted publishing', () => {
  checkReleaseWorkflow(releaseText());
});

test('Given a release workflow with a secret reference, when checked, then the check fails', () => {
  const workflow = releaseText();
  const withSecret = workflow.replace('CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}',
    'CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}');
  assert.notEqual(withSecret, workflow);
  assert.throws(() => checkReleaseWorkflow(withSecret));
});

test('Given a check job that runs the gate script, when checked, then the check fails', () => {
  const workflow = releaseText();
  const withGate = workflow.replace('      - run: cargo fetch --locked\n',
    '      - run: nice -n 10 tools/gate.sh\n      - run: cargo fetch --locked\n');
  assert.notEqual(withGate, workflow);
  assert.throws(() => checkReleaseWorkflow(withGate));
});

test('Given id-token write moved to the check job, when checked, then the check fails', () => {
  const workflow = releaseText();
  const withToken = workflow.replace('      contents: read\n      id-token: write\n', '      contents: read\n')
    .replace('    runs-on: ubuntu-24.04\n    steps:\n', '    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:\n');
  assert.notEqual(withToken, workflow);
  assert.throws(() => checkReleaseWorkflow(withToken));
});

test('Given the crates-io environment removed, when checked, then the check fails', () => {
  const workflow = releaseText();
  const withoutEnv = workflow.replace('    environment: crates-io\n', '');
  assert.notEqual(withoutEnv, workflow);
  assert.throws(() => checkReleaseWorkflow(withoutEnv));
});

// Exercise setup without installing packages or using the network.
function setupCalls(text = readFileSync(join(repo, '.github/workflows/gate-setup.sh'), 'utf8')) {
  const root = mkdtempSync(join(tmpdir(), 'gate-setup-'));
  try {
    for (const name of ['sudo', 'npm', 'rustup', 'python3', 'go', 'cargo']) {
      writeFileSync(join(root, name), `#!/bin/bash\nprintf '%s\\n' '${name}'\nprintf ' <%s>' "$@"\nprintf '\\n'\n`, { mode: 0o755 });
    }
    const result = spawnSync('/bin/bash', ['-s'], {
      cwd: repo,
      input: text.replace(/^cd .*$/m, ':'),
      env: { ...process.env, PATH: `${root}:/usr/bin:/bin` },
      encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    return result.stdout;
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function assertSetupCoverage(calls) {
  const installs = calls.split('\n').filter((line) => line.includes(' <install>')).join('\n');
  const need = (pattern, name) => assert.match(installs, pattern, `setup must install ${name}`);
  for (const name of ['maturin', 'setuptools', 'wheel', 'pytest', 'ruff', 'miss_hit']) {
    need(new RegExp(`<${name}==[0-9]+\\.[0-9]+\\.[0-9]+>`), name);
  }
  for (const [name, version] of [
    ['typescript', '5.9.3'], ['eslint', '9.39.5'], ['typescript-eslint', '8.74.0'],
    ['prettier', '3.10.1'], ['@types/node', '22.20.7'],
  ]) need(new RegExp(`<${name}@${version.replaceAll('.', '\\.')}>`), name);
  for (const name of ['binutils', 'build-essential', 'clang-tidy', 'cppcheck',
    'libffi-platypus-perl', 'libperl-critic-perl', 'libtest2-suite-perl', 'perltidy',
    'python3-venv', 'octave', 'liboctave-dev', 'gcc-mingw-w64-x86-64', 'wine', 'wine64']) {
    need(new RegExp(`<${name}>`), name);
  }
  for (const target of [...targets, 'x86_64-pc-windows-gnu']) {
    assert.ok(calls.split('\n').some((line) => line.startsWith(' <target> <add>') && line.includes(` <${target}>`)), `setup must install ${target}`);
  }
  for (const tool of ['mvdan.cc/gofumpt', 'golang.org/x/tools/cmd/goimports',
    'honnef.co/go/tools/cmd/staticcheck', 'github.com/golangci/golangci-lint/v2/cmd/golangci-lint']) {
    assert.ok(calls.split('\n').some((line) => line.startsWith(` <install> <${tool}@v`) && /@v\d+\.\d+\.\d+>/.test(line)), `setup must install ${tool}`);
  }
  const locks = spawnSync('git', ['ls-files', '-z', '--', 'Cargo.lock', '**/Cargo.lock'], { cwd: repo, encoding: 'utf8' });
  assert.equal(locks.status, 0, locks.stderr);
  for (const lock of locks.stdout.split('\0').filter(Boolean)) {
    const manifest = lock.replace(/Cargo\.lock$/, 'Cargo.toml');
    assert.ok(calls.includes(` <fetch> <--locked> <--manifest-path> <${manifest}>`), `setup must fetch ${manifest}`);
  }
}

test('Given every gate prerequisite and Cargo.lock, when setup runs, then it installs tools with pins and fetches every manifest', () => {
  assertSetupCoverage(setupCalls());
});

const completeSetupCalls = setupCalls();
for (const name of new Set([...completeSetupCalls.matchAll(/ <([^>]+)>/g)].map((match) => match[1]))) {
  if (!/^(?:[a-z@].*==|.*@(?:v)?[0-9]|thumbv7|wasm32|x86_64-pc)|^(?:binutils|build-essential|clang-tidy|cppcheck|libffi-platypus-perl|libperl-critic-perl|libtest2-suite-perl|perltidy|python3-venv|octave|liboctave-dev|gcc-mingw-w64-x86-64|wine|wine64)$/.test(name)) continue;
  test(`Given ${name} removed from setup, when coverage is checked, then it fails and names the prerequisite`, () => {
    const prerequisite = name.replace(/==.*|@v?\d.*$/, '');
    assert.throws(() => assertSetupCoverage(completeSetupCalls.replaceAll(` <${name}>`, '')), (error) => error.message.includes(`setup must install ${prerequisite}`));
  });
}

for (const manifest of ['Cargo.toml', 'python/pyo3/Cargo.toml']) {
  test(`Given no fetch for ${manifest}, when coverage is checked, then it fails and names the manifest`, () => {
    assert.throws(() => assertSetupCoverage(completeSetupCalls.replaceAll(` <${manifest}>`, '')), new RegExp(`setup must fetch ${manifest.replaceAll('.', '\\.')}`));
  });
}
