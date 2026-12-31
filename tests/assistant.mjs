// Copyright (c) 2026 Kevin J. Rice
// Given the assistant catalogue, verify coverage, search, examples and the installed resource.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const root = new URL('../', import.meta.url);
function python(args, env = {}) {
  const result = spawnSync(process.env.ASSISTANT_PYTHON || 'python3', args, {
    cwd: root,
    env: { ...process.env, PYTHONPATH: process.env.ASSISTANT_INSTALLED ? '' : 'python', ...env },
    encoding: 'utf8',
    timeout: 30000,
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  return result.stdout;
}

test('missing function, wrong example and failed search are rejected', () => {
  assert.match(python(['tools/check_assistant.py', 'pyrmathdiamond', '--self-test']), /assistant: good/);
});

test('every question finds its function and every example matches', () => {
  assert.match(python(['tools/check_assistant.py', 'pyrmathdiamond']), /assistant: good/);
});

test('package resource equals the documented catalogue', () => {
  const output = python(['-c',
    'from importlib.resources import files; print(files("pyrmathdiamond").joinpath("assistant.json").read_text(encoding="utf-8"), end="")',
  ]);
  assert.equal(output, readFileSync(new URL('../docs/assistant/functions.json', import.meta.url), 'utf8'));
});
