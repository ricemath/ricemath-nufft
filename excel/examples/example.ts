import { readFile } from "node:fs/promises";
import { createNufft } from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import type { Range } from "../src/functions.ts";
import { nudft1Direct, nufft1, nufftScratchLen, polar } from "../src/functions.ts";

type Cell = number | string;

/** Show a cell the way a sheet does: 12 significant digits, or the error and its message. */
function show(run: () => Range | Cell): string {
  try {
    const result = run();
    const cells = typeof result === "object" ? result.flat() : [result];
    const text = cells.map((cell) => (typeof cell === "number" ? cell.toPrecision(12) : cell));
    return text.join("  ");
  } catch (error) {
    return error instanceof Error ? error.message : String(error);
  }
}

const path = process.argv[2];
if (path === undefined) {
  throw new Error("usage: example.ts <path of the wasm file>");
}
setEngine({ f64: await createNufft(await readFile(path)) });

const points: Range = [[0], [0.5]];
const ones: Range = [
  [1, 0],
  [1, 0],
];

const rows: [string, () => Range | Cell][] = [
  ["=NUFFT.POLAR({3,4},{0.01,0.01,0})", () => polar([[3, 4]], [[0.01, 0.01, 0]])],
  ["=NUFFT.NUDFT1_DIRECT(A1:A2,B1:C2,1,3)", () => nudft1Direct(points, ones, 1, 3)],
  ["=NUFFT.NUFFT1(A1:A2,B1:C2,1,1E-9,3)", () => nufft1(points, ones, 1, 1e-9, 3)],
  ["=NUFFT.NUFFT_SCRATCH_LEN(1000,1E-6)", () => nufftScratchLen(1000, 1e-6)],
  ["=NUFFT.NUFFT1(A1:A2,B1:C2,2,1E-9,3)", () => nufft1(points, ones, 2, 1e-9, 3)],
  ["=NUFFT.NUFFT1(A1:A2,B1:C1,1,1E-9,3)", () => nufft1(points, [[1, 0]], 1, 1e-9, 3)],
];

for (const [formula, run] of rows) {
  console.log(`${formula.padEnd(40)} ${show(run)}`);
}
