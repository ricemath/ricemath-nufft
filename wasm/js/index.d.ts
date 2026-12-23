/** Flat coordinates, or interleaved real and imaginary components. */
export type Numeric = number[] | Float32Array | Float64Array | Int8Array | Uint8Array | Uint8ClampedArray | Int16Array | Uint16Array | Int32Array | Uint32Array;
export interface Options {
  sign?: -1 | 1;
  eps?: number;
  precision?: 32 | 64;
  count?: number;
  modeOrder?: 'rising' | 'fft';
  stdDev?: number | Numeric;
  pointStdDev?: number | Numeric;
}
export interface UncertainResult {
  values: Float32Array | Float64Array;
  variance: Float32Array | Float64Array;
}
export type Result = Float32Array | Float64Array | UncertainResult;
export class NufftError extends Error {
  constructor(kind: string, argument: string, reason: string);
  kind: string;
  argument: string;
  reason: string;
}
export class Nufft {
  private constructor();
  nudft1Direct(points: Numeric, strengths: Numeric, modes: number, options?: Options): Result;
  nudft2Direct(points: Numeric, modes: Numeric, options?: Options): Result;
  nufft1(points: Numeric, strengths: Numeric, modes: number, options?: Options): Result;
  nufft2(points: Numeric, modes: Numeric, options?: Options): Result;
  nufft12d(points: Numeric, strengths: Numeric, shape: Numeric, options?: Options): Result;
  nufft22d(points: Numeric, modes: Numeric, shape: Numeric, options?: Options): Result;
  nufft13d(points: Numeric, strengths: Numeric, shape: Numeric, options?: Options): Result;
  nufft23d(points: Numeric, modes: Numeric, shape: Numeric, options?: Options): Result;
  nufft3(points: Numeric, strengths: Numeric, targets: Numeric, dimension?: number, options?: Options): Result;
  nufft1Batch(points: Numeric, strengths: Numeric, modes: number, options?: Options): Result;
  nufft2Batch(points: Numeric, modes: Numeric, options?: Options): Result;
  polar(value: Numeric, variance: Numeric, options?: Options): Result;
  nufftScratchLen(modes: number, options?: Options): bigint;
  nufftGridScratchLen(shape: Numeric, options?: Options): bigint;
  nufft3ScratchLen(points: Numeric, targets: Numeric, dimension?: number, options?: Options): bigint;
  plan1(modes: number, options?: Options): Plan1;
}
export class Plan1 {
  private constructor();
  setPoints(points: Numeric): void;
  execute1(strengths: Numeric, options?: Options): Result;
  execute2(modes: Numeric, options?: Options): Result;
}
export function createNufft(source: BufferSource | WebAssembly.Module): Promise<Nufft>;
