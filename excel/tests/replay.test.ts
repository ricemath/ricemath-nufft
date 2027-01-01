import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { before, describe, it } from "node:test";
import { createNufft } from "../../wasm/js/index.js";
import type { Nufft, UncertaintyOptions, ValueOptions } from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";
import { bits, list, readRows } from "./lib/fixtures.ts";
import type { Row } from "./lib/fixtures.ts";

/** The tolerance factor of the Rust tests: 10 * eps * scale. */
const EPS = 1e-12;

/** Wrapper members and the custom function that holds each one. */
const BOUND: Record<string, readonly string[]> = {
  nudft1Direct: ["nudft1Direct"],
  nudft2Direct: ["nudft2Direct"],
  nufft1: ["nufft1", "nufft1U"],
  nufft2: ["nufft2", "nufft2U"],
  nufft12d: ["nufft12d", "nufft12dU"],
  nufft22d: ["nufft22d", "nufft22dU"],
  nufft13d: ["nufft13d", "nufft13dU"],
  nufft23d: ["nufft23d", "nufft23dU"],
  nufft3: ["nufft3", "nufft3U"],
  nufft1Batch: ["nufft1Batch", "nufft1BatchU"],
  nufft2Batch: ["nufft2Batch", "nufft2BatchU"],
  polar: ["polar"],
  nufftScratchLen: ["nufftScratchLen"],
  nufftGridScratchLen: ["nufftGridScratchLen"],
  nufft3ScratchLen: ["nufft3ScratchLen"],
};

/** Wrapper members with no custom function: a stateful plan object, not a function of cells. */
// Cells hold doubles, so explicit f32 rounding and bigint ratios have no cell binding.
const UNBOUND: readonly string[] = [
  "plan1",
  ...Object.keys(BOUND).map((name) => `${name}F32`),
  ...[
    "nudft1Direct",
    "nudft2Direct",
    "nufft1",
    "nufft2",
    "nufft12d",
    "nufft22d",
    "nufft13d",
    "nufft23d",
    "nufft1Batch",
    "nufft2Batch",
    "nufftScratchLen",
  ].map((name) => `${name}Ratio`),
];

const NOT_MEMBERS = new Set(["constructor", "call"]);

const functions: Record<string, unknown> = { ...fn };
let wrapper: Nufft;
let rows: Row[];

function column(values: readonly number[]): number[][] {
  return values.map((v) => [v]);
}

function row1(values: readonly number[]): number[][] {
  return [[...values]];
}

function pairRows(values: readonly number[]): number[][] {
  return row1(values);
}

/** Replay the dimension-based scratch and uncertain names on each type 3 fixture. */
function checkType3(
  points: number[],
  strengths: number[],
  targets: number[],
  dimension: number,
  sign: -1 | 1,
  values: number[],
): void {
  for (const stdDev of [[0, 0], strengths.map(Math.abs)]) {
    const options = { sign, eps: EPS, stdDev };
    const expected = wrapper.nufft3(points, strengths, targets, dimension, options);
    const actual = fn.nufft3U(
      row1(points),
      row1(strengths),
      row1(targets),
      row1(stdDev),
      dimension,
      sign,
      EPS,
    );
    assert.ok(actual.every((r) => r.length === 5));
    assert.deepEqual(bits(actual.flatMap((r) => r.slice(0, 2))), bits(values));
    assert.deepEqual(bits(actual.flatMap((r) => r.slice(2))), bits(expected.variance));
  }
  assert.equal(
    fn.nufft3ScratchLen(row1(points), row1(targets), dimension, EPS),
    Number(wrapper.nufft3ScratchLen(points, targets, dimension, { eps: EPS })),
  );
}

/** The result of a row through the custom function and through the wrapper, as flat lists. */
function run(r: Row): { custom: number[]; direct: number[]; want: number[] } {
  const sign = r.args[0] === "1" ? 1 : -1;
  const o: ValueOptions = { sign, eps: EPS };
  const want = list(r.value);
  const m = /^type(\d)_(\d)d(_u)?$/.exec(r.name);
  if (r.name === "polar") {
    const v = list(r.args.slice(0, 2).join(","));
    const variance = list(r.args.slice(2).join(","));
    const direct = Array.from(wrapper.polar(v, variance));
    return { custom: fn.polar(row1(v), row1(variance)).flat(), direct, want };
  }
  assert.ok(m !== null, `no binding for ${r.name}`);
  const kind = Number(m[1]);
  const dim = Number(m[2]);
  const uncertain = m[3] !== undefined;
  if (uncertain) {
    const n = Number(r.args[0]);
    const points = list(r.args[1] ?? "");
    const strengths = list(r.args[2] ?? "");
    const sd = list(r.args[3] ?? "");
    const psd = list(r.args[4] ?? "");
    const opts: UncertaintyOptions = { sign: 1, eps: EPS, stdDev: sd, pointStdDev: psd };
    const direct = wrapper.nufft1(points, strengths, n, opts);
    const custom = fn.nufft1U(column(points), pairRows(strengths), row1(sd), 1, EPS, n, row1(psd));
    return {
      custom: custom.flatMap((x) => x.slice(2)),
      direct: Array.from(direct.variance),
      want,
    };
  }
  if (kind === 3) {
    const targets = list(r.args[1] ?? "");
    const points = list(r.args[2] ?? "");
    const strengths = list(r.args[3] ?? "");
    const direct = Array.from(wrapper.nufft3(points, strengths, targets, dim, o));
    const custom = fn.nufft3(row1(points), row1(strengths), row1(targets), dim, sign, EPS);
    checkType3(points, strengths, targets, dim, sign, direct);
    return { custom: custom.flat(), direct, want };
  }
  const shape = dim === 1 ? [Number(r.args[1])] : list(r.args[1] ?? "");
  const points = list(r.args[2] ?? "");
  const data = list(r.args[3] ?? "");
  const pts = row1(points);
  const dat = row1(data);
  const shp = row1(shape);
  if (dim > 1) {
    assert.equal(
      fn.nufftGridScratchLen(shp, EPS),
      Number(wrapper.nufftGridScratchLen(shape, { eps: EPS })),
    );
  }
  if (dim === 1) {
    const n = shape[0] ?? 0;
    if (kind === 1) {
      const direct = Array.from(wrapper.nufft1(points, data, n, o));
      return { custom: fn.nufft1(pts, dat, sign, EPS, n).flat(), direct, want };
    }
    const direct = Array.from(wrapper.nufft2(points, data, o));
    const custom = fn.nufft2(pts, dat, sign, EPS).flat();
    const dft = fn.nudft2Direct(pts, dat, sign).flat();
    assert.deepEqual(bits(dft), bits(Array.from(wrapper.nudft2Direct(points, data, { sign }))));
    return { custom, direct, want };
  }
  const name = `nufft${String(kind)}${String(dim)}d` as
    "nufft12d" | "nufft22d" | "nufft13d" | "nufft23d";
  const direct = Array.from(wrapper[name](points, data, shape, o));
  return { custom: fn[name](pts, dat, shp, sign, EPS).flat(), direct, want };
}

await describe("replay of tests/fixtures/values.tsv", async (): Promise<void> => {
  before(async (): Promise<void> => {
    const path = process.env.RICEMATH_NUFFT_WASM;
    assert.ok(path !== undefined && path !== "", "RICEMATH_NUFFT_WASM is not set");
    wrapper = await createNufft(await readFile(path));
    setEngine({ f64: wrapper });
    rows = await readRows(new URL("../../tests/fixtures/values.tsv", import.meta.url).pathname);
  });

  await it("every fixture row equals the wrapper bit for bit and the fixture value", (): void => {
    assert.equal(rows.length, 128);
    let replayed = 0;
    for (const r of rows) {
      const { custom, direct, want } = run(r);
      assert.deepEqual(bits(custom), bits(direct), `${r.name} line ${String(r.line)}`);
      assert.equal(custom.length, want.length, `${r.name} line ${String(r.line)}`);
      const limit = r.name === "polar" ? 1e-9 : 10 * EPS * r.scale;
      custom.forEach((a, i) => {
        const b = want[i] ?? Number.NaN;
        assert.ok(
          Math.abs(a - b) <= limit,
          `${r.name} line ${String(r.line)}: ${String(a)} ${String(b)}`,
        );
      });
      replayed += 1;
    }
    assert.equal(replayed, 128);
  });

  await it("every wrapper member has a custom function, or is in the exact unbound list", (): void => {
    const members = Object.getOwnPropertyNames(Object.getPrototypeOf(wrapper)).filter(
      (n) => !NOT_MEMBERS.has(n),
    );
    const missing = members.filter((m) => !(m in BOUND) && !UNBOUND.includes(m));
    assert.deepEqual(
      missing,
      [],
      `wrapper member without a custom function: ${missing.join(", ")}`,
    );
    assert.deepEqual(members.filter((m) => UNBOUND.includes(m)).sort(), [...UNBOUND].sort());
    for (const names of Object.values(BOUND)) {
      for (const name of names) {
        assert.equal(typeof functions[name], "function", name);
      }
    }
  });
});
