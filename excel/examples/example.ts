/** Formula results from the same functions registered in Excel. */
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/diamond.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("usage: example.ts <ricemath_diamond_wasm.wasm>");
setEngine(await load(readFileSync(path)));

function cell(formula: string, evaluate: () => number | number[][]): void {
  try {
    const value = evaluate();
    const text =
      typeof value === "number"
        ? value.toPrecision(12)
        : value
            .map((row: number[]): string =>
              row.map((x: number): string => x.toPrecision(12)).join(", "),
            )
            .join("; ");
    console.log(`${formula} | ${text}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

console.log("Formula | Cell value (12 significant digits) or error: hover message");
cell("=DIAMOND.DEPOLARIZING_DIAMOND(2,0.1,0.2)", (): number =>
  functions.depolarizing_diamond(2, 0.1, 0.2),
);
cell("=DIAMOND.UNITARY_DIAMOND_FROM_PHASES({0;1})", (): number =>
  functions.unitary_diamond_from_phases([[0], [1]]),
);
cell("=DIAMOND.TRACE_NORM(2,{1,0,0,0;0,0,-2,0})", (): number =>
  functions.trace_norm(2, [
    [1, 0, 0, 0],
    [0, 0, -2, 0],
  ]),
);
cell("=DIAMOND.CHOI_OF_UNITARY(1,{1,0})", (): number[][] => functions.choi_of_unitary(1, [[1, 0]]));
cell("=DIAMOND.UNITARY_DISCRIMINATION_FROM_PHASES(0.5,{0;1})", (): number =>
  functions.unitary_discrimination_from_phases(0.5, [[0], [1]]),
);
cell("=DIAMOND.TRACE_NORM(0,{1,0})", (): number => functions.trace_norm(0, [[1, 0]]));
cell("=DIAMOND.DIAMOND_DISTANCE_BOUNDS(1,1,{1},{0,0})", (): number[][] =>
  functions.diamond_distance_bounds(1, 1, [[1]], [[0, 0]]),
);
