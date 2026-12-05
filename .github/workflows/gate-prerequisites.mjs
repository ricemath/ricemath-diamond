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
const tools = 'c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint nm node perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc'.split(' ');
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

test('Given tools/gate.sh, when it is read, then tool skips are gone and file guards remain', () => {
  const skips = gateText.split('\n').filter((line) => line.includes('SKIPPED'));
  assert.deepEqual(
    skips.map((line) => line.match(/SKIPPED: [^"]+/)[0]),
    ['SKIPPED: no C files', 'SKIPPED: no JavaScript files'],
  );
  assert.equal(/\bhave_go\b|\bhave\(\)/.test(gateText), false);
  assert.equal(gateText.includes('CGO_ENABLED=0 go test'), false);
  assert.equal(gateText.includes('rustup target list | grep'), false);
  const listed = gateText.match(/for tool in ([^;]+);/)[1].trim().split(/\s+/);
  assert.deepEqual(listed, tools);
  for (const target of targets) assert.equal(gateText.includes(`require_target ${target}`), true);
});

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
