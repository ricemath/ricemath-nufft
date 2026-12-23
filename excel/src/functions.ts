import { call, engine, excelError } from "./engine.ts";

/** A range as Excel gives it: rows of cells. */
export type Range = number[][];

function flat(range: Range): number[] {
  return range.flat();
}

function whole(name: string, value: number, max: number): number {
  if (!Number.isInteger(value) || value < 0 || value > max) {
    throw excelError("#NUM!", `${name}: must be a whole number from 0 through ${String(max)}`);
  }
  return value;
}

function sign(value: number): -1 | 1 {
  if (value !== 1 && value !== -1) {
    throw excelError("#NUM!", "sign: must be -1 or 1");
  }
  return value;
}

function pairs(values: ArrayLike<number>, columns: number): number[][] {
  const rows: number[][] = [];
  for (let i = 0; i < values.length; i += columns) {
    rows.push(Array.from({ length: columns }, (_, j) => values[i + j] ?? Number.NaN));
  }
  return rows;
}

/**
 * Amplitude and phase of a complex value, with their standard uncertainties.
 * @customfunction POLAR
 * @param value The complex value as one row: real part, imaginary part.
 * @param variance One row: variance of the real part, variance of the imaginary part, covariance.
 * @returns One row: amplitude, amplitude std dev, phase in radians, phase std dev in radians.
 */
export function polar(value: Range, variance: Range): number[][] {
  return [Array.from(call(() => engine().f64.polar(flat(value), flat(variance))))];
}

/**
 * Direct non-uniform sum for modes -out/2 upward, over complex strengths.
 * @customfunction NUDFT1_DIRECT
 * @param points The point positions, in radians, as a column.
 * @param strengths The strengths, one row per point: real part, imaginary part.
 * @param sign The sign of the exponent: -1 or 1.
 * @param out The number of modes, a whole number from 0 through 4294967295.
 * @returns One row per mode: real part, imaginary part.
 */
export function nudft1Direct(
  points: Range,
  strengths: Range,
  sign_: number,
  out: number,
): number[][] {
  const n = whole("out", out, 4294967295);
  const s = sign(sign_);
  return pairs(
    call(() => engine().f64.nudft1Direct(flat(points), flat(strengths), n, { sign: s })),
    2,
  );
}

/**
 * Direct non-uniform sum with the propagated variance of each mode.
 * @customfunction NUDFT1_DIRECT_U
 * @param points The point positions, in radians, as a column.
 * @param strengths The strengths, one row per point: real part, imaginary part.
 * @param std_dev The standard deviation of the strengths: one cell, or real and imaginary parts.
 * @param sign The sign of the exponent: -1 or 1.
 * @param out The number of modes, a whole number from 0 through 4294967295.
 * @returns One row per mode: real, imaginary, variance of real, variance of imaginary, covariance.
 */
export function nudft1DirectU(
  points: Range,
  strengths: Range,
  stdDev: Range,
  sign_: number,
  out: number,
): number[][] {
  const n = whole("out", out, 4294967295);
  const s = sign(sign_);
  const sd = flat(stdDev);
  const result = call(() =>
    engine().f64.nudft1Direct(flat(points), flat(strengths), n, {
      sign: s,
      stdDev: sd.length === 1 ? (sd[0] ?? Number.NaN) : sd,
    }),
  );
  const values = pairs(result.values, 2);
  const variance = pairs(result.variance, 3);
  return values.map((row, i) => [...row, ...(variance[i] ?? [])]);
}

/**
 * The scratch length of a transform of n modes, in complex values.
 * @customfunction NUFFT_SCRATCH_LEN
 * @param n The number of modes, a whole number from 0 through 4294967295.
 * @param eps The relative tolerance, a number above 0.
 * @returns The length; digit text when it is above 2^53.
 */
export function nufftScratchLen(n: number, eps: number): number | string {
  const modes = whole("n", n, 4294967295);
  const length = call(() => engine().f64.nufftScratchLen(modes, { eps }));
  return length <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(length) : length.toString();
}
