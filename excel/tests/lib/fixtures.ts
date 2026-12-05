import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

export function numbers(text: string): number[] {
  if (text === "-") return [];
  return text.split(",").map((hex: string): number => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}

export function fixtures(): Record<string, string>[][] {
  return ["values", "copies", "fidelity", "pdiscrim", "ptm", "weyl"].flatMap(
    (name: string): Record<string, string>[][] =>
      [name, `${name}_f32`].map((file: string): Record<string, string>[] => {
        const folder = name === "values" ? "fixtures" : "data";
        const lines = readFileSync(
          new URL(`../../../tests/${folder}/${file}.tsv`, import.meta.url),
          "utf8",
        )
          .split(/\r?\n/)
          .filter((line: string): boolean => line !== "" && !line.startsWith("#"));
        const header = lines.shift()?.split("\t");
        assert.ok(header);
        return lines.map((line: string): Record<string, string> => {
          const fields = line.split("\t");
          assert.equal(fields.length, header.length);
          return Object.fromEntries(
            header.map((key: string, i: number): [string, string] => [key, fields[i] ?? ""]),
          );
        });
      }),
  );
}

export function results(): string[][] {
  const path = process.env.RICEMATH_DIAMOND_RESULTS;
  assert.ok(path, "RICEMATH_DIAMOND_RESULTS must name the native results file");
  const lines = readFileSync(path, "utf8").trimEnd().split(/\r?\n/);
  const rows = lines.filter((line: string): boolean => line.startsWith("R\t"));
  assert.equal(lines.at(-1), `END ${String(rows.length)}`);
  assert.ok(rows.length > 0);
  return rows
    .map((line: string): string[] => line.split("\t"))
    .filter((row: string[]): boolean => row[1] === "f64");
}
