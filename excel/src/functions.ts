import type { Options, UncertainResult, Values } from "../../wasm/js/index.js";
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
 * Direct non-uniform sum over complex strengths, one result per mode.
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

function opts(sign_: number, eps: number, stdDev?: Range, pointStdDev?: Range): Options {
  const base: Options = { sign: sign(sign_), eps };
  if (stdDev === undefined) {
    return base;
  }
  const sd = flat(stdDev);
  const std = sd.length === 1 ? (sd[0] ?? Number.NaN) : sd;
  return pointStdDev === undefined
    ? { ...base, stdDev: std }
    : { ...base, stdDev: std, pointStdDev: flat(pointStdDev) };
}

function table(result: Values | UncertainResult): number[][] {
  if (result instanceof Float64Array || result instanceof Float32Array) {
    return pairs(result, 2);
  }
  const values = pairs(result.values, 2);
  const variance = pairs(result.variance, 3);
  return values.map((row, i) => [...row, ...(variance[i] ?? [])]);
}

/**
 * Fast type 1 non-uniform transform: one result per mode.
 * @customfunction NUFFT1
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param strengths The strengths, one row per point: real part, imaginary part.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @param out The number of modes, a whole number from 0 through 4294967295.
 * @returns One row per result: real part, imaginary part.
 */
export function nufft1(
  points: Range,
  strengths: Range,
  sign_: number,
  eps: number,
  out: number,
): number[][] {
  return table(
    call(() =>
      engine().f64.nufft1(
        flat(points),
        flat(strengths),
        whole("out", out, 4294967295),
        opts(sign_, eps),
      ),
    ),
  );
}

/**
 * Fast type 2 non-uniform transform: one result per point.
 * @customfunction NUFFT2
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param modes The mode values, one row per mode: real part, imaginary part.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @returns One row per result: real part, imaginary part.
 */
export function nufft2(points: Range, modes: Range, sign_: number, eps: number): number[][] {
  return table(call(() => engine().f64.nufft2(flat(points), flat(modes), opts(sign_, eps))));
}

/**
 * Direct type 2 sum by its definition: one result per point.
 * @customfunction NUDFT2_DIRECT
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param modes The mode values, one row per mode: real part, imaginary part.
 * @param sign The sign of the exponent: -1 or 1.
 * @returns One row per result: real part, imaginary part.
 */
export function nudft2Direct(points: Range, modes: Range, sign_: number): number[][] {
  return table(
    call(() => engine().f64.nudft2Direct(flat(points), flat(modes), { sign: sign(sign_) })),
  );
}

/**
 * Fast type 1 non-uniform transform: one result per mode. Includes the propagated variance.
 * @customfunction NUFFT1_u
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param strengths The strengths, one row per point: real part, imaginary part.
 * @param std_dev The standard deviation of the strengths or modes: one cell, or real and imaginary parts.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @param out The number of modes, a whole number from 0 through 4294967295.
 * @param point_std_dev Optional. The standard deviation of the point positions, one value per coordinate of each point.
 * @returns One row per result: real, imaginary, variance of real, variance of imaginary, covariance.
 */
export function nufft1U(
  points: Range,
  strengths: Range,
  stdDev: Range,
  sign_: number,
  eps: number,
  out: number,
  pointStdDev?: Range,
): number[][] {
  return table(
    call(() =>
      engine().f64.nufft1(
        flat(points),
        flat(strengths),
        whole("out", out, 4294967295),
        opts(sign_, eps, stdDev, pointStdDev),
      ),
    ),
  );
}

/**
 * Fast type 2 non-uniform transform: one result per point. Includes the propagated variance.
 * @customfunction NUFFT2_u
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param modes The mode values, one row per mode: real part, imaginary part.
 * @param std_dev The standard deviation of the strengths or modes: one cell, or real and imaginary parts.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @param point_std_dev Optional. The standard deviation of the point positions, one value per coordinate of each point.
 * @returns One row per result: real, imaginary, variance of real, variance of imaginary, covariance.
 */
export function nufft2U(
  points: Range,
  modes: Range,
  stdDev: Range,
  sign_: number,
  eps: number,
  pointStdDev?: Range,
): number[][] {
  return table(
    call(() =>
      engine().f64.nufft2(flat(points), flat(modes), opts(sign_, eps, stdDev, pointStdDev)),
    ),
  );
}

/**
 * The scratch length of a 2 or 3 dimensional transform, in complex values.
 * @customfunction NUFFT_GRID_SCRATCH_LEN
 * @param shape The number of modes on each axis, as a row.
 * @param eps The relative tolerance, a number above 0.
 * @returns The length; digit text when it is above 2^53.
 */
export function nufftGridScratchLen(shape: Range, eps: number): number | string {
  const length = call(() => engine().f64.nufftGridScratchLen(flat(shape), { eps }));
  return length <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(length) : length.toString();
}

/**
 * Fast type 1 non-uniform transform on a 2 dimensional grid.
 * @customfunction NUFFT1_2D
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param strengths The strengths, one row per point: real part, imaginary part.
 * @param shape The number of modes on each axis, as a row.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @returns One row per grid value or point: real part, imaginary part.
 */
export function nufft12d(
  points: Range,
  strengths: Range,
  shape: Range,
  sign_: number,
  eps: number,
): number[][] {
  return table(
    call(() => engine().f64.nufft12d(flat(points), flat(strengths), flat(shape), opts(sign_, eps))),
  );
}

/**
 * Fast type 1 non-uniform transform on a 2 dimensional grid. Includes the propagated variance.
 * @customfunction NUFFT1_2D_u
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param strengths The strengths, one row per point: real part, imaginary part.
 * @param shape The number of modes on each axis, as a row.
 * @param std_dev The standard deviation of the strengths or modes: one cell, or real and imaginary parts.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @param point_std_dev Optional. The standard deviation of the point positions, one value per coordinate of each point.
 * @returns One row per result: real, imaginary, variance of real, variance of imaginary, covariance.
 */
export function nufft12dU(
  points: Range,
  strengths: Range,
  shape: Range,
  stdDev: Range,
  sign_: number,
  eps: number,
  pointStdDev?: Range,
): number[][] {
  return table(
    call(() =>
      engine().f64.nufft12d(
        flat(points),
        flat(strengths),
        flat(shape),
        opts(sign_, eps, stdDev, pointStdDev),
      ),
    ),
  );
}

/**
 * Fast type 2 non-uniform transform on a 2 dimensional grid.
 * @customfunction NUFFT2_2D
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param modes The mode values, one row per mode: real part, imaginary part.
 * @param shape The number of modes on each axis, as a row.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @returns One row per grid value or point: real part, imaginary part.
 */
export function nufft22d(
  points: Range,
  modes: Range,
  shape: Range,
  sign_: number,
  eps: number,
): number[][] {
  return table(
    call(() => engine().f64.nufft22d(flat(points), flat(modes), flat(shape), opts(sign_, eps))),
  );
}

/**
 * Fast type 2 non-uniform transform on a 2 dimensional grid. Includes the propagated variance.
 * @customfunction NUFFT2_2D_u
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param modes The mode values, one row per mode: real part, imaginary part.
 * @param shape The number of modes on each axis, as a row.
 * @param std_dev The standard deviation of the strengths or modes: one cell, or real and imaginary parts.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @param point_std_dev Optional. The standard deviation of the point positions, one value per coordinate of each point.
 * @returns One row per result: real, imaginary, variance of real, variance of imaginary, covariance.
 */
export function nufft22dU(
  points: Range,
  modes: Range,
  shape: Range,
  stdDev: Range,
  sign_: number,
  eps: number,
  pointStdDev?: Range,
): number[][] {
  return table(
    call(() =>
      engine().f64.nufft22d(
        flat(points),
        flat(modes),
        flat(shape),
        opts(sign_, eps, stdDev, pointStdDev),
      ),
    ),
  );
}

/**
 * Fast type 1 non-uniform transform on a 3 dimensional grid.
 * @customfunction NUFFT1_3D
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param strengths The strengths, one row per point: real part, imaginary part.
 * @param shape The number of modes on each axis, as a row.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @returns One row per grid value or point: real part, imaginary part.
 */
export function nufft13d(
  points: Range,
  strengths: Range,
  shape: Range,
  sign_: number,
  eps: number,
): number[][] {
  return table(
    call(() => engine().f64.nufft13d(flat(points), flat(strengths), flat(shape), opts(sign_, eps))),
  );
}

/**
 * Fast type 1 non-uniform transform on a 3 dimensional grid. Includes the propagated variance.
 * @customfunction NUFFT1_3D_u
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param strengths The strengths, one row per point: real part, imaginary part.
 * @param shape The number of modes on each axis, as a row.
 * @param std_dev The standard deviation of the strengths or modes: one cell, or real and imaginary parts.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @param point_std_dev Optional. The standard deviation of the point positions, one value per coordinate of each point.
 * @returns One row per result: real, imaginary, variance of real, variance of imaginary, covariance.
 */
export function nufft13dU(
  points: Range,
  strengths: Range,
  shape: Range,
  stdDev: Range,
  sign_: number,
  eps: number,
  pointStdDev?: Range,
): number[][] {
  return table(
    call(() =>
      engine().f64.nufft13d(
        flat(points),
        flat(strengths),
        flat(shape),
        opts(sign_, eps, stdDev, pointStdDev),
      ),
    ),
  );
}

/**
 * Fast type 2 non-uniform transform on a 3 dimensional grid.
 * @customfunction NUFFT2_3D
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param modes The mode values, one row per mode: real part, imaginary part.
 * @param shape The number of modes on each axis, as a row.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @returns One row per grid value or point: real part, imaginary part.
 */
export function nufft23d(
  points: Range,
  modes: Range,
  shape: Range,
  sign_: number,
  eps: number,
): number[][] {
  return table(
    call(() => engine().f64.nufft23d(flat(points), flat(modes), flat(shape), opts(sign_, eps))),
  );
}

/**
 * Fast type 2 non-uniform transform on a 3 dimensional grid. Includes the propagated variance.
 * @customfunction NUFFT2_3D_u
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param modes The mode values, one row per mode: real part, imaginary part.
 * @param shape The number of modes on each axis, as a row.
 * @param std_dev The standard deviation of the strengths or modes: one cell, or real and imaginary parts.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @param point_std_dev Optional. The standard deviation of the point positions, one value per coordinate of each point.
 * @returns One row per result: real, imaginary, variance of real, variance of imaginary, covariance.
 */
export function nufft23dU(
  points: Range,
  modes: Range,
  shape: Range,
  stdDev: Range,
  sign_: number,
  eps: number,
  pointStdDev?: Range,
): number[][] {
  return table(
    call(() =>
      engine().f64.nufft23d(
        flat(points),
        flat(modes),
        flat(shape),
        opts(sign_, eps, stdDev, pointStdDev),
      ),
    ),
  );
}

/**
 * Batch of type 1 transforms with consecutive input vectors.
 * @customfunction NUFFT1_BATCH
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param strengths The strengths, one row per point: real part, imaginary part.
 * @param modes_n The number of modes of each vector, a whole number from 0 through 4294967295.
 * @param count The number of input vectors in the batch, a whole number from 1 through 4294967295.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @returns One row per result: real part, imaginary part.
 */
export function nufft1Batch(
  points: Range,
  strengths: Range,
  modesN: number,
  count: number,
  sign_: number,
  eps: number,
): number[][] {
  return table(
    call(() =>
      engine().f64.nufft1Batch(
        flat(points),
        flat(strengths),
        whole("modes_n", modesN, 4294967295),
        { ...opts(sign_, eps), count: whole("count", count, 4294967295) },
      ),
    ),
  );
}

/**
 * Batch of type 1 transforms with consecutive input vectors. Includes the propagated variance.
 * @customfunction NUFFT1_BATCH_u
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param strengths The strengths, one row per point: real part, imaginary part.
 * @param std_dev The standard deviation of the strengths or modes: one cell, or real and imaginary parts.
 * @param modes_n The number of modes of each vector, a whole number from 0 through 4294967295.
 * @param count The number of input vectors in the batch, a whole number from 1 through 4294967295.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @returns One row per result: real part, imaginary part, then three variance columns.
 */
export function nufft1BatchU(
  points: Range,
  strengths: Range,
  stdDev: Range,
  modesN: number,
  count: number,
  sign_: number,
  eps: number,
): number[][] {
  return table(
    call(() =>
      engine().f64.nufft1Batch(
        flat(points),
        flat(strengths),
        whole("modes_n", modesN, 4294967295),
        { ...opts(sign_, eps, stdDev), count: whole("count", count, 4294967295) },
      ),
    ),
  );
}

/**
 * Batch of type 2 transforms with consecutive input vectors.
 * @customfunction NUFFT2_BATCH
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param modes The mode values, one row per mode: real part, imaginary part.
 * @param count The number of input vectors in the batch, a whole number from 1 through 4294967295.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @returns One row per result: real part, imaginary part.
 */
export function nufft2Batch(
  points: Range,
  modes: Range,
  count: number,
  sign_: number,
  eps: number,
): number[][] {
  return table(
    call(() =>
      engine().f64.nufft2Batch(flat(points), flat(modes), {
        ...opts(sign_, eps),
        count: whole("count", count, 4294967295),
      }),
    ),
  );
}

/**
 * Batch of type 2 transforms with consecutive input vectors. Includes the propagated variance.
 * @customfunction NUFFT2_BATCH_u
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param modes The mode values, one row per mode: real part, imaginary part.
 * @param std_dev The standard deviation of the strengths or modes: one cell, or real and imaginary parts.
 * @param count The number of input vectors in the batch, a whole number from 1 through 4294967295.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @returns One row per result: real part, imaginary part, then three variance columns.
 */
export function nufft2BatchU(
  points: Range,
  modes: Range,
  stdDev: Range,
  count: number,
  sign_: number,
  eps: number,
): number[][] {
  return table(
    call(() =>
      engine().f64.nufft2Batch(flat(points), flat(modes), {
        ...opts(sign_, eps, stdDev),
        count: whole("count", count, 4294967295),
      }),
    ),
  );
}

/**
 * The scratch length of a type 3 transform, in complex values.
 * @customfunction NUFFT3_SCRATCH_LEN
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param targets The target frequencies, as a column (one row per target for 2 or 3 dimensions).
 * @param dimension The number of dimensions: 1, 2 or 3.
 * @param eps The relative tolerance, a number above 0.
 * @returns The length; digit text when it is above 2^53.
 */
export function nufft3ScratchLen(
  points: Range,
  targets: Range,
  dimension: number,
  eps: number,
): number | string {
  const length = call(() =>
    engine().f64.nufft3ScratchLen(flat(points), flat(targets), whole("dimension", dimension, 3), {
      eps,
    }),
  );
  return length <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(length) : length.toString();
}

/**
 * Fast type 3 transform from points to targets.
 * @customfunction NUFFT3
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param strengths The strengths, one row per point: real part, imaginary part.
 * @param targets The target frequencies, as a column (one row per target for 2 or 3 dimensions).
 * @param dimension The number of dimensions: 1, 2 or 3.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @returns One row per target: real part, imaginary part.
 */
export function nufft3(
  points: Range,
  strengths: Range,
  targets: Range,
  dimension: number,
  sign_: number,
  eps: number,
): number[][] {
  return table(
    call(() =>
      engine().f64.nufft3(
        flat(points),
        flat(strengths),
        flat(targets),
        whole("dimension", dimension, 3),
        opts(sign_, eps),
      ),
    ),
  );
}

/**
 * Fast type 3 transform from points to targets. Includes the propagated variance.
 * @customfunction NUFFT3_u
 * @param points The point positions, in radians, as a column (one row per point for 2 or 3 dimensions).
 * @param strengths The strengths, one row per point: real part, imaginary part.
 * @param targets The target frequencies, as a column (one row per target for 2 or 3 dimensions).
 * @param std_dev The standard deviation of the strengths or modes: one cell, or real and imaginary parts.
 * @param dimension The number of dimensions: 1, 2 or 3.
 * @param sign The sign of the exponent: -1 or 1.
 * @param eps The relative tolerance, a number above 0.
 * @param point_std_dev Optional. The standard deviation of the point positions, one value per coordinate of each point.
 * @returns One row per target: real, imaginary, variance of real, variance of imaginary, covariance.
 */
export function nufft3U(
  points: Range,
  strengths: Range,
  targets: Range,
  stdDev: Range,
  dimension: number,
  sign_: number,
  eps: number,
  pointStdDev?: Range,
): number[][] {
  return table(
    call(() =>
      engine().f64.nufft3(
        flat(points),
        flat(strengths),
        flat(targets),
        whole("dimension", dimension, 3),
        opts(sign_, eps, stdDev, pointStdDev),
      ),
    ),
  );
}
