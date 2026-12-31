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

test('output buffers and native records retain their documented structure', () => {
  python(['-c', [
    'import copy, importlib.util, json',
    'from collections import namedtuple',
    'import pyrmathdiamond as package',
    'spec = importlib.util.spec_from_file_location("assistant_check", "tools/check_assistant.py")',
    'checker = importlib.util.module_from_spec(spec)',
    'spec.loader.exec_module(checker)',
    'data = json.loads(checker.ROOT.joinpath(checker.DATA).read_text())',
    'functions = checker.public(package)',
    'assert len(functions) == 38, sorted(functions)',
    'for entry in data["functions"]:',
    '    before = copy.deepcopy(entry)',
    '    checker.run(functions[entry["function"]], entry)',
    '    assert entry == before, entry["function"]',
    '    assert entry["forms"] == ([entry["function"] + "_f32"] if entry["function"] != "check" else [])',
    '    assert all(isinstance(alias, str) and alias for alias in entry["other_names"])',
    '    assert all(isinstance(part[key], str) and part[key] for part in entry["inputs"] + entry["outputs"] for key in ("name", "unit", "meaning"))',
    'assert checker.simple(package.DiamondBounds(0.0, 1.0)) == {"lower": 0.0, "upper": 1.0}',
    'assert checker.simple(1 + 2j) == {"re": 1.0, "im": 2.0}',
    'Record = namedtuple("Record", "bounds samples")',
    'record = Record(package.DiamondBounds(0.0, 1.0), [1 + 2j])',
    'assert checker.simple(record) == {"bounds": {"lower": 0.0, "upper": 1.0}, "samples": [{"re": 1.0, "im": 2.0}]}',
    'assert checker.same({"x": [1.0]}, {"x": [1.0 + 1e-14]})',
    'assert not checker.same({"x": [1.0]}, {"x": [1.1]})',
    'assert not checker.same({"x": [1.0]}, {"x": [1.0, 1.0]})',
    'assert not checker.same({"x": 1}, {"y": 1})',
  ].join('\n')]);
});

test('installed resource is loaded from the installed native package', { skip: !process.env.ASSISTANT_INSTALLED }, () => {
  python(['-c', [
    'import sys',
    'from pathlib import Path',
    'from importlib.resources import files',
    'import pyrmathdiamond as package',
    'assert package._impl.__name__ == "pyrmathdiamond._native_pyo3"',
    'resource = files("pyrmathdiamond").joinpath("assistant.json")',
    'assert Path(str(resource)).resolve().is_relative_to(Path(sys.prefix).resolve())',
  ].join('\n')]);
});
