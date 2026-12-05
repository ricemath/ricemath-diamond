import assert from "node:assert/strict";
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
      actual.map((row: number[]): number => {
        assert.equal(row.length, 1);
        return row[0] as number;
      }),
      Array.from(expected),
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
