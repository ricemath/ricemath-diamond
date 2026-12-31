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
const tools = 'bash sh python3 cargo rustup c++ cc clang-tidy cppcheck dotnet g++ gcc go gofmt gofumpt goimports golangci-lint java javac javadoc jar nm node perl perlcritic perltidy podchecker prove ruff staticcheck tsc aarch64-linux-gnu-gcc fpm gfortran cobc maturin R Rscript octave mkoctfile eslint prettier mh_style mh_lint mh_metric x86_64-w64-mingw32-gcc wine kotlinc php swift swiftc git find sort grep sed awk head tail cat cp rm mkdir mktemp tar gzip diff cmp wc uname make readlink tee cut touch env nice ln dirname basename'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'aarch64-unknown-linux-gnu', 'x86_64-pc-windows-gnu'];
const preflight = gateText.slice(0, gateText.indexOf('step "gate prerequisite regression tests"'))
  .replace(/here="[\s\S]*?cd "\$here\/\.\."\n/, '');
const hash40 = 'a'.repeat(40);

function runGate({ missingTool, missingTools = [], missingTarget, rustupFails = false, module, component, noTypescript = false, noQemu = false, fallbackQemu = false, success = false } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    if (!noTypescript) mkdirSync(join(root, '.local/share/ricemath-js-tools/node_modules/typescript-eslint'), { recursive: true });
    if (!noQemu) writeFileSync(join(bin, fallbackQemu ? 'qemu-aarch64-static' : 'qemu-aarch64'), '#!/bin/bash\nexit 0\n', { mode: 0o755 });
    for (const tool of tools) {
      if (tool === missingTool || missingTools.includes(tool)) continue;
      let body = 'exit 0';
      if (tool === 'cargo') body = `if [[ "$2" == --version ]]; then [[ "$1" != '${component}' ]]; else echo "unexpected cargo invocation" >&2; exit 73; fi`;
      if (tool === 'rustup') {
        body = rustupFails
          ? 'exit 9'
          : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`;
      }
      if (tool === 'perl' && module === 'FFI::Platypus') body = "[[ \"$1\" != '-MFFI::Platypus' ]]";
      if (tool === 'perl' && module === 'Test2::V0') body = "[[ \"$1\" != '-MTest2::V0' ]]";
      if (tool === 'python3' && module) body = `[[ "$2" != 'import ${module}' ]]`;
      if (tool === 'Rscript' && module) body = `[[ "$2" != *"'${module}'"* ]]`;
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    return spawnSync('/bin/bash', ['-c', preflight + (success ? `\nprintf 'emulator=%s\\n' "$QEMU"` : ''), gatePath], {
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
    assertClosed(runGate({ missingTool: tool }), `MISSING TOOL: ${tool}`);
  });
}

for (const target of targets) {
  test(`Given no ${target}, when tools/gate.sh runs, then it names that Rust target`, () => {
    assertClosed(
      runGate({ missingTarget: target }),
      `MISSING TOOL: Rust target ${target}`,
    );
  });
}

test('Given rustup cannot list targets, when tools/gate.sh runs, then it says so', () => {
  assertClosed(runGate({ rustupFails: true }), 'MISSING TOOL: Rust target list (rustup failed)');
});

for (const module of ['FFI::Platypus', 'Test2::V0']) {
  test(`Given Perl module ${module} is missing, when tools/gate.sh runs, then it says so`, () => {
    assertClosed(runGate({ module }), `MISSING TOOL: Perl module ${module}`);
  });
}

test('Given Python module pytest is missing, when tools/gate.sh runs, then it says so', () => {
  assertClosed(runGate({ module: 'pytest' }), 'MISSING TOOL: Python module pytest');
});

test('Given several missing tools, when preflight runs, then it names all of them', () => {
  const result = runGate({ missingTools: ['gcc', 'node', 'perl'] });
  assertClosed(result, 'MISSING TOOL: gcc');
  for (const tool of ['node', 'perl']) assert.match(result.stderr, new RegExp(`MISSING TOOL: ${tool}`));
});

for (const module of ['setuptools', 'wheel', 'pip', 'venv']) {
  test(`Given no Python ${module}, when preflight runs, then it fails`, () => {
    assertClosed(runGate({ module }), `MISSING TOOL: Python module ${module}`);
  });
}
for (const module of ['testthat', 'codetools']) {
  test(`Given no R ${module}, when preflight runs, then it fails`, () => {
    assertClosed(runGate({ module }), `MISSING TOOL: R module ${module}`);
  });
}
for (const component of ['fmt', 'clippy']) {
  test(`Given no Rust ${component}, when preflight runs, then it fails`, () => {
    assertClosed(runGate({ component }), `MISSING TOOL: Rust component ${component}`);
  });
}
test('Given no typescript-eslint, when preflight runs, then it fails', () => {
  assertClosed(runGate({ noTypescript: true }), 'MISSING TOOL: typescript-eslint');
});
test('Given no emulator, when preflight runs, then it fails', () => {
  assertClosed(runGate({ noQemu: true }), 'MISSING TOOL: qemu-aarch64 or qemu-aarch64-static');
});
for (const fallbackQemu of [false, true]) {
  test(`Given all prerequisites and fallback=${fallbackQemu}, when preflight runs, then it passes`, () => {
    const result = runGate({ success: true, fallbackQemu });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.equal(result.stdout, `emulator=${fallbackQemu ? 'qemu-aarch64-static' : 'qemu-aarch64'}\n`);
    assert.equal(result.stderr, '');
  });
}
test('Given gate scripts, when searched for SKIPPED, then no missing-tool check skips', () => {
  for (const path of ['tools/gate.sh', 'tools/lint.sh', 'tools/gate.d/40-language-lint.sh', 'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh', 'csharp/pack.sh', 'cobol/run_tests.sh']) {
    assert.doesNotMatch(readFileSync(join(repo, path), 'utf8'), /SKIPPED/);
  }
});

for (const [path, tool] of [['kotlin/gate.sh', 'kotlinc'], ['php/gate.sh', 'php'], ['swift/gate.sh', 'swift'], ['vb/gate.sh', 'dotnet'], ['csharp/pack.sh', 'dotnet'], ['cobol/run_tests.sh', 'cobc']]) {
  test(`Given no ${tool}, when ${path} runs, then it exits 1 and names the tool`, () => {
    const root = mkdtempSync(join(tmpdir(), 'language-missing-'));
    try {
      writeFileSync(join(root, 'dirname'), '#!/bin/bash\nexec /usr/bin/dirname "$@"\n', { mode: 0o755 });
      const result = spawnSync('/bin/bash', [join(repo, path)], {
        env: { HOME: root, PATH: root }, encoding: 'utf8', timeout: 5000,
      });
      assertClosed(result, `MISSING TOOL: ${tool}`);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
}

test('Given gate scripts, when checked by bash, then every changed script parses', () => {
  for (const path of ['tools/gate.sh', 'tools/lint.sh', 'tools/gate.d/40-language-lint.sh', 'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh', 'csharp/pack.sh', 'cobol/run_tests.sh']) {
    const result = spawnSync('/bin/bash', ['-n', join(repo, path)], { encoding: 'utf8', timeout: 5000 });
    assert.equal(result.status, 0, `${path}: ${result.stderr}`);
  }
});
test('Given the updated gate, when scoped step parsing is tested, then it passes', () => {
  const result = spawnSync('python3', ['-I', 'tools/gate_scope.py', '--self-test'], {
    cwd: repo, encoding: 'utf8', timeout: 30000,
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('Given no lint tool, when the lint helper runs, then it returns 1 and names the tool', () => {
  const lint = readFileSync(join(repo, 'tools/lint.sh'), 'utf8');
  const helper = lint.slice(lint.indexOf('require_tool()'), lint.indexOf('lint_capi()'));
  const result = spawnSync('/bin/sh', ['-c', `${helper}\nrequire_tool node`], {
    env: { PATH: '' }, encoding: 'utf8', timeout: 5000,
  });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stdout + result.stderr, /MISSING TOOL: node/);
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

test('Given the tool list, when preflight is inspected, then every command is tested', () => {
  const listed = gateText.match(/\nrequire_tools \\([\s\S]*?)\n\n/)[1]
    .replaceAll('\\', '').trim().split(/\s+/);
  assert.deepEqual(listed, tools);
  assert.doesNotMatch(gateText, /SKIPPED|\bhave_go\b|\bhave\(\)/);
  assert.ok(gateText.includes('eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests'));
});

for (const missing of ['compiler', 'target', 'wine']) {
  test(`Given no XLL ${missing}, when the XLL steps run, then they fail and name the tool`, () => {
    const root = mkdtempSync(join(tmpdir(), 'gate-xll-'));
    try {
      const stub = (name, body) => writeFileSync(join(root, name), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
      if (missing !== 'compiler') stub('x86_64-w64-mingw32-gcc', 'exit 0');
      stub('rustup', missing === 'target' ? 'exit 0' : 'echo x86_64-pc-windows-gnu');
      stub('grep', 'exec /usr/bin/grep "$@"');
      const start = gateText.indexOf('\nXLL_CC=');
      let script = gateText.slice(start);
      // Isolate the XLL steps; no build starts after a missing prerequisite.
      script = script.replace(/\nfor part in tools\/gate\.d[\s\S]*?\ndone\n/, '\n');
      if (missing === 'wine') {
        script = script.replace(/step "XLL: capi static library[\s\S]*?(?=step "XLL: UDF harness)/, '');
      }
      const result = spawnSync('/bin/bash', ['-s'], {
        env: { PATH: root },
        input: `set -euo pipefail\n${gateText.slice(gateText.indexOf('missing_tool()'), gateText.indexOf('# Report all unavailable'))}\nstep() { :; }\n${script}`,
        encoding: 'utf8', timeout: 5000,
      });
      assert.equal(result.error, undefined);
      assert.equal(result.status, 1, result.stdout + result.stderr);
      const reason = { compiler: 'x86_64-w64-mingw32-gcc', target: 'Rust target x86_64-pc-windows-gnu', wine: 'wine' }[missing];
      assert.match(result.stderr, new RegExp(`MISSING TOOL: ${reason}`));
      assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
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

test('Given the CI workflow, when read, then the gate job runs in the pinned shared image with setup, prerequisite tests and the gate', () => {
  const workflow = readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^jobs:\n  gate:\n    runs-on: ubuntu-24\.04\n/m);
  assert.match(workflow, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}\n/m);
  assert.match(workflow, /^      - uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0\n/m);
  assert.match(workflow, /^      - run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m);
  assert.match(workflow, /- run: bash \.github\/workflows\/gate-setup\.sh\n\s+- run: node --test \.github\/workflows\/gate-prerequisites\.mjs\n\s+- run: nice -n 10 tools\/gate\.sh\s*$/);
  for (const banned of ['rustup', 'setup-node', 'setup-go', 'dtolnay', 'apt-get']) {
    assert.equal(workflow.includes(banned), false, `gate job must not install tools: ${banned}`);
  }
  const pins = runPin(repo);
  assert.equal(pins.status, 0, pins.stdout + pins.stderr);
});

test('Given the CI image reference, when read, then it is pinned by digest and not by tag', () => {
  const workflow = readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8');
  assert.equal(/ricemath-gate:(?!@)/.test(workflow), false, 'image must not use a tag');
  assert.match(workflow, /ghcr\.io\/ricemath\/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9$/m);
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
function setupCalls() {
  const root = mkdtempSync(join(tmpdir(), 'gate-setup-'));
  try {
    const names = ['sudo', 'apt-get', 'npm', 'rustup', 'python3', 'pip', 'go', 'cargo'];
    for (const name of names) {
      writeFileSync(join(root, name), `#!/bin/bash\nprintf '%s' '${name}'\nprintf ' <%s>' "$@"\nprintf '\\n'\n`, { mode: 0o755 });
    }
    const result = spawnSync('/bin/bash', ['-s'], {
      cwd: repo,
      input: readFileSync(join(repo, '.github/workflows/gate-setup.sh'), 'utf8').replace(/^cd .*$/m, ':'),
      env: { ...process.env, PATH: `${root}:/usr/bin:/bin` },
      encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    return result.stdout;
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('Given gate-setup.sh, when it runs, then it installs no tool and runs no package manager', () => {
  const calls = setupCalls().split('\n').filter(Boolean);
  for (const line of calls) {
    assert.match(line, /^cargo /, `only cargo may run: ${line}`);
  }
  assert.equal(calls.some((line) => /<install>|<add>/.test(line)), false);
});

test('Given every tracked Cargo.lock, when setup runs, then it fetches each manifest locked', () => {
  const calls = setupCalls();
  const locks = spawnSync('git', ['ls-files', '--', '*Cargo.lock'], { cwd: repo, encoding: 'utf8' });
  assert.equal(locks.status, 0, locks.stderr);
  const files = locks.stdout.split('\n').filter(Boolean);
  assert.ok(files.length > 0, 'the repository has a tracked Cargo.lock');
  for (const lock of files) {
    const folder = dirname(lock);
    assert.ok(calls.includes(` <fetch> <--locked> <--manifest-path> <${folder}/Cargo.toml>`), `setup must fetch ${folder}/Cargo.toml`);
  }
});
