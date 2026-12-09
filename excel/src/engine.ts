import { DiamondError } from "../../wasm/js/diamond.js";
import type { Diamond } from "../../wasm/js/diamond.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Diamond | undefined;
let errorFactory: ErrorFactory = (code: ExcelErrorCode, message: string): Error =>
  new Error(`${code}: ${message}`);

export function setEngine(value: Diamond): void {
  current = value;
}

export function engine(): Diamond {
  if (!current) throw new Error("Excel engine has not been initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof DiamondError)) throw error;
    const code = error.code === "invalid_input" || error.code === "no_value" ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, `${error.input}: ${error.reason}`);
  }
}

/** Check a dimension before passing it to the wasm integer conversion. */
export function dimension(name: string, value: number): number {
  if (!Number.isInteger(value) || value < 1 || value > 16) {
    throw new DiamondError(1, name, "must be a finite integer in 1..16");
  }
  return value;
}

export function column(values: Float64Array): number[][] {
  return Array.from(values, (value: number): number[] => [value]);
}
