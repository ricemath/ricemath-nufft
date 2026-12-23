import { readFile } from "node:fs/promises";

/** One data row of `tests/fixtures/values.tsv`. */
export interface Row {
  readonly name: string;
  readonly line: number;
  readonly args: readonly string[];
  readonly error: string;
  readonly value: string;
  readonly scale: number;
}

/** Read the fixture rows: `#` lines and the header are skipped, fields are tab separated. */
export async function readRows(path: string): Promise<Row[]> {
  const text = await readFile(path, "utf8");
  const rows: Row[] = [];
  let line = 0;
  let header = true;
  for (const text_ of text.split("\n")) {
    line += 1;
    if (text_ === "" || text_.startsWith("#")) {
      continue;
    }
    if (header) {
      header = false;
      continue;
    }
    const f = text_.split("\t");
    rows.push({
      name: f[0] ?? "",
      line,
      args: (f[1] ?? "").split(";"),
      error: f[2] ?? "",
      value: f[3] ?? "",
      scale: f[4] === undefined || f[4] === "" ? 1 : Number(f[4]),
    });
  }
  return rows;
}

/** The numbers of a list with commas. */
export function list(text: string): number[] {
  return text === "" ? [] : text.split(",").map(Number);
}

/** The bit patterns of numbers, as hexadecimal text. */
export function bits(values: ArrayLike<number>): string[] {
  const view = new DataView(new ArrayBuffer(8));
  return Array.from(values, (v) => {
    view.setFloat64(0, v);
    return view.getBigUint64(0).toString(16);
  });
}
