/** @typedef {import('./index.d.ts').RatioInput} RatioInput */
/** @typedef {import('./index.d.ts').RatioOptions} RatioOptions */
/** @typedef {import('./index.d.ts').Options} Options */

/** Require signed 64-bit integer components. @param {bigint} value */
function int64(value) {
  if (typeof value !== 'bigint' || value < -(1n << 63n) || value >= (1n << 63n)) {
    throw new RangeError('ratio components must be signed 64-bit bigints');
  }
  return value;
}

/** Convert a ratio; reject integer precision loss. @param {RatioInput} value */
export function ratioNumber(value) {
  const num = int64(typeof value === 'bigint' ? value : value.num);
  const den = typeof value === 'bigint' ? 1n : int64(value.den);
  if (den === 0n) throw new RangeError('ratio denominator must not be zero');
  if (num % den === 0n) {
    const integer = num / den;
    const result = Number(integer);
    if (BigInt(result) !== integer) throw new RangeError('integer is not exactly representable as a number');
    return result;
  }
  return Number(num) / Number(den);
}

/** Convert real array entries. @param {readonly RatioInput[]} values */
export function ratioArray(values) { return Array.from(values, ratioNumber); }

/** Convert single precision inputs and reject overflow. @param {number} value */
export function singleNumber(value) {
  if (typeof value !== 'number' || !Number.isFinite(Math.fround(value))) {
    throw new RangeError('f32 input must be finite after rounding');
  }
  return Math.fround(value);
}

/** Round every real array entry. @param {import('./index.d.ts').Numeric} values */
export function singleArray(values) { return Array.from(values, singleNumber); }

/** Convert only real options. Integer geometry keeps its current rules.
 * @param {Options | RatioOptions} options @param {boolean} single @returns {Options}
 */
export function numberOptions(options, single) {
  const { eps, stdDev, pointStdDev, ...rest } = options;
  /** @param {number | RatioInput} x */
  const scalar = x => single ? singleNumber(/** @type {number} */ (x)) : ratioNumber(/** @type {RatioInput} */ (x));
  /** @param {number | RatioInput | import('./index.d.ts').Numeric | readonly RatioInput[]} x */
  const deviation = x => typeof x === 'number' || typeof x === 'bigint' || 'num' in x
    ? scalar(x) : Array.from(x, scalar);
  return { ...rest, precision: single ? 32 : 64,
    ...(eps === undefined ? (single ? { eps: Math.fround(1e-5) } : {}) : { eps: scalar(eps) }),
    ...(stdDev === undefined ? {} : { stdDev: deviation(stdDev) }),
    ...(pointStdDev === undefined ? {} : { pointStdDev: deviation(pointStdDev) }) };
}
