import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { before, describe, it } from "node:test";
import { createNufft } from "../../wasm/js/index.js";
import type { Nufft } from "../../wasm/js/index.js";
import { engine, setEngine } from "../src/engine.ts";
import { nudft1Direct, nudft1DirectU, nufftScratchLen, polar } from "../src/functions.ts";

/** Wrapper functions that the Rust names of this row need and the wrapper does not give. */
const MISSING_FROM_WRAPPER: readonly string[] = [];
const WRAPPER_MEMBERS = ["polar", "nudft1Direct", "nufftScratchLen"] as const;

/** Compare two number lists by bit pattern. */
function bits(values: ArrayLike<number>): string[] {
  const view = new DataView(new ArrayBuffer(8));
  return Array.from(values, (v) => {
    view.setFloat64(0, v);
    return view.getBigUint64(0).toString(16);
  });
}

function thrown(fn: () => unknown): Error {
  try {
    fn();
  } catch (error) {
    assert.ok(error instanceof Error);
    return error;
  }
  return assert.fail("the call did not throw");
}

let wrapper: Nufft;

await describe("setup over the wasm module", async (): Promise<void> => {
  before(async (): Promise<void> => {
    const path = process.env.RICEMATH_NUFFT_WASM;
    assert.ok(path !== undefined && path !== "", "RICEMATH_NUFFT_WASM is not set");
    wrapper = await createNufft(await readFile(path));
  });

  await it("engine() throws before setEngine", (): void => {
    assert.throws(() => engine(), /setEngine/);
  });

  await it("lists the names that the wrapper does not give", (): void => {
    assert.deepEqual(MISSING_FROM_WRAPPER, []);
    for (const member of WRAPPER_MEMBERS) {
      assert.equal(typeof wrapper[member], "function", member);
    }
  });
});

await describe("dispatch over the wasm module", async (): Promise<void> => {
  await it("POLAR equals the wrapper bit for bit", (): void => {
    setEngine({ f64: wrapper });
    const value = [[3, 4]];
    const variance = [[0.01, 0.01, 0]];
    const expected = wrapper.polar([3, 4], [0.01, 0.01, 0]);
    const actual = polar(value, variance);
    assert.equal(actual.length, 1);
    assert.deepEqual(bits(actual[0] ?? []), bits(expected));
  });

  await it("NUDFT1_DIRECT equals the wrapper bit for bit", (): void => {
    setEngine({ f64: wrapper });
    const expected = wrapper.nudft1Direct([0, 0.5], [1, 0, 1, 0], 3, { sign: 1 });
    const actual = nudft1Direct(
      [[0], [0.5]],
      [
        [1, 0],
        [1, 0],
      ],
      1,
      3,
    );
    assert.equal(actual.length, 3);
    assert.deepEqual(bits(actual.flat()), bits(expected));
  });

  await it("NUDFT1_DIRECT_U equals the wrapper bit for bit", (): void => {
    setEngine({ f64: wrapper });
    const expected = wrapper.nudft1Direct([0, 0.5], [1, 0, 1, 0], 3, { sign: 1, stdDev: 0.1 });
    const actual = nudft1DirectU(
      [[0], [0.5]],
      [
        [1, 0],
        [1, 0],
      ],
      [[0.1]],
      1,
      3,
    );
    const flatExpected: number[] = [];
    for (let i = 0; i < 3; i++) {
      flatExpected.push(
        ...Array.from(expected.values.slice(2 * i, 2 * i + 2)),
        ...Array.from(expected.variance.slice(3 * i, 3 * i + 3)),
      );
    }
    assert.deepEqual(bits(actual.flat()), bits(flatExpected));
  });

  await it("NUFFT_SCRATCH_LEN equals the wrapper", (): void => {
    setEngine({ f64: wrapper });
    const expected = wrapper.nufftScratchLen(16, { eps: 1e-9 });
    assert.equal(nufftScratchLen(16, 1e-9), Number(expected));
  });

  await it("an invalid input throws #NUM! naming the input", (): void => {
    setEngine({ f64: wrapper });
    const error = thrown(() => polar([[0.01, 0]], [[0.01, 0.01, 0]]));
    assert.match(error.message, /#NUM!/);
    const named = thrown(() => nufftScratchLen(16, -1));
    assert.match(named.message, /#NUM!/);
    assert.match(named.message, /eps/);
    const whole = thrown(() => nufftScratchLen(1.5, 1e-9));
    assert.match(whole.message, /#NUM! n:/);
  });
});
