/** @typedef {import('./index.d.ts').Numeric} Numeric */
/** @typedef {import('./index.d.ts').Options} Options */
/** @typedef {import('./index.d.ts').Result} Result */
/** @typedef {{release:()=>void,push:(slot:number,value:number)=>void,run:(op:number,dim:number,precision:number,u:number)=>number,value:(i:number)=>number,error_byte:(i:number)=>number,retained:()=>number}} Bridge */

/** A Rust input error, with the argument and its rule. */
export class NufftError extends Error {
  /** @param {string} kind @param {string} argument @param {string} reason */
  constructor(kind, argument, reason) {
    super(`${argument}: ${reason}`);
    this.name = 'NufftError';
    this.kind = kind;
    this.argument = argument;
    this.reason = reason;
  }
}

/** @param {unknown} data @param {string} name @returns {number[]} */
function array(data, name) {
  if ((!Array.isArray(data) && !ArrayBuffer.isView(data)) || data instanceof DataView) {
    throw new NufftError('InvalidInput', name, 'must be a numeric array');
  }
  const result = Array.from(/** @type {Numeric} */ (data));
  if (result.some(x => typeof x !== 'number')) {
    throw new NufftError('InvalidInput', name, 'must contain numbers');
  }
  return result;
}

/** @param {number} n @param {string} name @returns {number} */
function size(n, name) {
  if (!Number.isInteger(n) || n < 0 || n > 4294967295) {
    throw new NufftError('InvalidInput', name, 'must be an integer from 0 through 4294967295');
  }
  return n;
}

/** @param {Numeric} points @param {number} dim @param {string} name */
function coordinateCount(points, dim, name) {
  if (!Number.isInteger(dim) || dim < 1 || dim > 3) {
    throw new NufftError('InvalidInput', 'dimension', 'must be 1, 2 or 3');
  }
  const count = array(points, name).length / dim;
  if (!Number.isInteger(count)) {
    throw new NufftError('InvalidInput', name, 'coordinate count must fit the dimension');
  }
  return count;
}

/** @param {Numeric} shape */
function shapeCount(shape) {
  return array(shape, 'shape').reduce((a, b) => size(a * size(b, 'shape'), 'shape'), 1);
}

/** A synchronous transform interface. Construct it with createNufft. */
export class Nufft {
  /** @param {Bridge} bridge */
  constructor(bridge) { this.bridge = bridge; }

  /** @param {number} op @param {number} dim @param {Numeric} points @param {Numeric} values @param {Numeric} extra @param {number} n @param {Options} o @returns {Result} */
  call(op, dim, points, values, extra, n, o) {
    const b = this.bridge;
    b.release();
    try {
      if (o.precision !== undefined && o.precision !== 32 && o.precision !== 64) {
        throw new NufftError('InvalidInput', 'precision', 'must be 32 or 64');
      }
      if (o.modeOrder !== undefined && o.modeOrder !== 'rising' && o.modeOrder !== 'fft') {
        throw new NufftError('InvalidInput', 'mode_order', 'must be rising or fft');
      }
      const uncertainty = o.stdDev !== undefined || o.pointStdDev !== undefined;
      const sd = typeof o.stdDev === 'number' ? [o.stdDev, o.stdDev] : (o.stdDev ?? [0, 0]);
      const psd = typeof o.pointStdDev === 'number' ? Array(dim).fill(o.pointStdDev) : (o.pointStdDev ?? Array(dim).fill(0));
      const slots = [array(points, 'points'), array(values, 'strengths'), array(extra, 'shape'), array(sd, 'std_dev'), array(psd, 'point_std_dev'),
        [size(n, 'size'), o.sign ?? -1, o.eps ?? 1e-6, size(o.count ?? 1, 'count'), o.modeOrder === 'fft' ? 1 : 0]];
      slots.forEach((slot, i) => { for (const x of slot) b.push(i, x); });
      const len = b.run(op, dim, o.precision ?? 64, Number(uncertainty));
      if (len < 0) {
        let message = '';
        for (let i = 0; ; i++) {
          const c = b.error_byte(i);
          if (c === 0) break;
          message += String.fromCharCode(c);
        }
        const [kind = 'Internal', name = 'operation', reason = 'operation failed'] = message.split('\t');
        throw new NufftError(kind, name, reason);
      }
      const data = Array.from({ length: len }, (_, i) => b.value(i));
      const ctor = o.precision === 32 ? Float32Array : Float64Array;
      if (op >= 10) return new Float64Array(data);
      if (!uncertainty || op === 9) return new ctor(data);
      const outputLength = op === 7 || op === 8 ? n * (o.count ?? 1) : n;
      return { values: new ctor(data.slice(0, 2 * outputLength)), variance: new ctor(data.slice(2 * outputLength)) };
    } finally { b.release(); }
  }

  /** @param {Numeric} points @param {Numeric} strengths @param {number} modes @param {Options} [options] */
  nudft1Direct(points, strengths, modes, options = {}) { return this.call(0, 1, points, strengths, [], modes, options); }
  /** @param {Numeric} points @param {Numeric} modes @param {Options} [options] */
  nudft2Direct(points, modes, options = {}) { return this.call(1, 1, points, modes, [], points.length, options); }
  /** @param {Numeric} points @param {Numeric} strengths @param {number} modes @param {Options} [options] */
  nufft1(points, strengths, modes, options = {}) { return this.call(2, 1, points, strengths, [], modes, options); }
  /** @param {Numeric} points @param {Numeric} modes @param {Options} [options] */
  nufft2(points, modes, options = {}) { return this.call(3, 1, points, modes, [], points.length, options); }
  /** @param {Numeric} points @param {Numeric} strengths @param {Numeric} shape @param {Options} [options] */
  nufft12d(points, strengths, shape, options = {}) { return this.call(4, 2, points, strengths, shape, shapeCount(shape), options); }
  /** @param {Numeric} points @param {Numeric} modes @param {Numeric} shape @param {Options} [options] */
  nufft22d(points, modes, shape, options = {}) { return this.call(5, 2, points, modes, shape, coordinateCount(points, 2, 'points'), options); }
  /** @param {Numeric} points @param {Numeric} strengths @param {Numeric} shape @param {Options} [options] */
  nufft13d(points, strengths, shape, options = {}) { return this.call(4, 3, points, strengths, shape, shapeCount(shape), options); }
  /** @param {Numeric} points @param {Numeric} modes @param {Numeric} shape @param {Options} [options] */
  nufft23d(points, modes, shape, options = {}) { return this.call(5, 3, points, modes, shape, coordinateCount(points, 3, 'points'), options); }
  /** @param {Numeric} points @param {Numeric} strengths @param {Numeric} targets @param {number} [dimension] @param {Options} [options] */
  nufft3(points, strengths, targets, dimension = 1, options = {}) { return this.call(6, dimension, points, strengths, targets, coordinateCount(targets, dimension, 'targets'), options); }
  /** @param {Numeric} points @param {Numeric} strengths @param {number} modes @param {Options} [options] */
  nufft1Batch(points, strengths, modes, options = {}) { return this.call(7, 1, points, strengths, [], modes, options); }
  /** @param {Numeric} points @param {Numeric} modes @param {Options} [options] */
  nufft2Batch(points, modes, options = {}) { return this.call(8, 1, points, modes, [], points.length, options); }
  /** @param {Numeric} value @param {Numeric} variance @param {Options} [options] */
  polar(value, variance, options = {}) { return this.call(9, 1, [], value, variance, 0, options); }
  /** @param {number} modes @param {Options} [options] @returns {bigint} */
  nufftScratchLen(modes, options = {}) { return BigInt(/** @type {Float64Array} */ (this.call(10, 1, [], [], [], modes, options))[0] ?? 0); }
  /** @param {Numeric} shape @param {Options} [options] @returns {bigint} */
  nufftGridScratchLen(shape, options = {}) { return BigInt(/** @type {Float64Array} */ (this.call(11, shape.length, [], [], shape, 0, options))[0] ?? 0); }
  /** @param {Numeric} points @param {Numeric} targets @param {number} [dimension] @param {Options} [options] @returns {bigint} */
  nufft3ScratchLen(points, targets, dimension = 1, options = {}) { return BigInt(/** @type {Float64Array} */ (this.call(12, dimension, points, [], targets, 0, options))[0] ?? 0); }
  /** @param {number} modes @param {Options} [options] */
  plan1(modes, options = {}) { return new Plan1(this, modes, options); }
}

/** A plan owns JavaScript points. Calls release all wasm buffers. */
export class Plan1 {
  /** @param {Nufft} api @param {number} modes @param {Options} options */
  constructor(api, modes, options) {
    api.nufftScratchLen(modes, options);
    this.api = api;
    this.modes = modes;
    this.options = { ...options, count: 1 };
    /** @type {number[]} */
    this.points = [];
  }
  /** @param {Numeric} points */
  setPoints(points) {
    const copy = array(points, 'points');
    this.api.nufft1Batch(copy, new Float64Array(copy.length * 2), this.modes, this.options);
    this.points = copy;
  }
  /** @param {Numeric} strengths @param {Options} [options] */
  execute1(strengths, options = {}) { return this.api.nufft1Batch(this.points, strengths, this.modes, { ...this.options, ...options, count: 1 }); }
  /** @param {Numeric} modes @param {Options} [options] */
  execute2(modes, options = {}) {
    if (modes.length !== this.modes * 2) {
      throw new NufftError('Length', 'modes', `length ${modes.length / 2}, expected ${this.modes}`);
    }
    return this.api.nufft2Batch(this.points, modes, { ...this.options, ...options, count: 1 });
  }
}

/** Load wasm bytes or a compiled module. Use fetch in a browser, or readFile in Node.
 * @param {BufferSource | WebAssembly.Module} source @returns {Promise<Nufft>}
 */
export async function createNufft(source) {
  const result = await WebAssembly.instantiate(source, {});
  const instance = result instanceof WebAssembly.Instance ? result : result.instance;
  return new Nufft(/** @type {Bridge} */ (/** @type {unknown} */ (instance.exports)));
}
