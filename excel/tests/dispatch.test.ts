import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { DiamondError, load, STATUS } from "../../wasm/js/diamond.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  choi_from_kraus,
  choi_of_unitary,
  choi_output_trace,
  hermitian_eigenvalues,
} from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): void => {
    engine();
  }, /engine/i);
});

const path = process.env.RICEMATH_DIAMOND_WASM;
assert.ok(path, "RICEMATH_DIAMOND_WASM must name the wasm module");
const diamond = await load(await readFile(path));
setEngine(diamond);

await test("four functions return wrapper bits as columns", (): void => {
  const u = [
    [1, 0, 0, 0],
    [0, 0, 1, 0],
  ];
  const j = diamond.f64.choiOfUnitary(2, u);
  const cases: [number[][], Float64Array][] = [
    [choi_from_kraus(2, 2, u), diamond.f64.choiFromKraus(2, 2, u)],
    [choi_of_unitary(2, u), j],
    [choi_output_trace(2, 2, [Array.from(j)]), diamond.f64.choiOutputTrace(2, 2, Array.from(j))],
    [hermitian_eigenvalues(2, u), diamond.f64.hermitianEigenvalues(2, u)],
  ];
  for (const [actual, expected] of cases) {
    assert.deepEqual(
      actual,
      Array.from(expected, (value: number): number[] => [value]),
    );
    assert.deepEqual(
      Buffer.from(new Float64Array(actual.flat()).buffer),
      Buffer.from(expected.buffer),
    );
  }
});

await test("invalid dimensions map to NUM and name the input", (): void => {
  for (const d of [0, 17, 1.5, NaN, Infinity]) {
    assert.throws((): void => {
      choi_of_unitary(d, [[1, 0]]);
    }, /#NUM!.*d/);
  }
  assert.throws((): void => {
    choi_of_unitary(2, [[NaN, 0]]);
  }, /#NUM!.*u/);
});

await test("error mapping supports Office factory and preserves other exceptions", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  assert.throws((): void => {
    call((): never => {
      throw new DiamondError(STATUS.NO_VALUE, "", "iteration");
    });
  }, /#NUM!.*iteration/);
  assert.throws((): void => {
    call((): never => {
      throw new DiamondError(STATUS.PANIC, "", "panic");
    });
  }, /#VALUE!.*panic/);
  const original = new Error("original");
  assert.throws(
    (): void => {
      call((): never => {
        throw original;
      });
    },
    (error: unknown): boolean => error === original,
  );
});

const lint = await readFile(new URL("../../tools/lint.sh", import.meta.url), "utf8");
const excelLint = lint.slice(lint.indexOf("lint_excel() {"), lint.indexOf("\nlint_xll() {"));
const requireTool = lint.slice(lint.indexOf("require_tool() {"), lint.indexOf("\nlint_capi() {"));
assert.ok(excelLint.startsWith("lint_excel() {"));
assert.ok(requireTool.startsWith("require_tool() {"));

function gateProbe(comment: string, missingTool = ""): ReturnType<typeof spawnSync> {
  // Exercise the shared Excel lint function without compiling or running other languages.
  return spawnSync("/bin/bash", ["-euo", "pipefail"], {
    encoding: "utf8",
    timeout: 5000,
    env: { ...process.env, EXCEL_LINT_LINE: comment, EXCEL_MISSING_TOOL: missingTool },
    input: `
JS=unused
command() {
  if [ "\${1:-}" = -v ]; then [ "$2" != "$EXCEL_MISSING_TOOL" ]; return; fi
  builtin command "$@"
}
tsc() { :; }
eslint() { :; }
prettier() { :; }
grep() {
  if [ "\${1:-}" = -rnE ]; then
    if [ -n "$EXCEL_LINT_LINE" ]; then printf '%s\\n' "$EXCEL_LINT_LINE"; fi
  else builtin command grep "$@"; fi
}
${requireTool}
${excelLint}
lint_excel`,
  });
}

await test("Excel lint fails when a required tool is missing", (): void => {
  for (const tool of ["tsc", "eslint", "prettier"]) {
    const result = gateProbe("", tool);
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, String(result.stderr));
    assert.ok((String(result.stdout) + String(result.stderr)).includes(`MISSING TOOL: ${tool}`));
  }
});

await test("Excel lint rejects lint exceptions without a rule and reason", (): void => {
  for (const comment of [
    "// eslint-disable",
    "// eslint-disable-next-line -- reason",
    "// eslint-disable-next-line no-console",
  ]) {
    const line = `excel/src/functions.ts:1:${comment}`;
    const result = gateProbe(line);
    assert.equal(result.status, 1);
    assert.ok(String(result.stdout).includes(line));
  }
  const valid = gateProbe(
    "excel/src/functions.ts:1:// eslint-disable-next-line no-console -- explanation",
  );
  assert.equal(valid.status, 0, String(valid.stderr));
});
