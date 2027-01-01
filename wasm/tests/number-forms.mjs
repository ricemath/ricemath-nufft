import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { api } from './common.mjs';

// Registry coverage is independent of the generator and rejects added, unbound rows.
const rows = readFileSync(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8')
  .trimEnd().split('\n').slice(1).map(line => line.split('\t'));
const camel = name => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const examples = {
  nudft1Direct: [[0, 0.5], [1, 0, 1, 0], 1],
  nudft2Direct: [[0], [2, 0]],
  nufft1: [[0], [1, 0], 1],
  nufft2: [[0], [2, 0]],
  nufft12d: [[0, 0], [2, 0], [1, 1]],
  nufft22d: [[0, 0], [2, 0], [1, 1]],
  nufft13d: [[0, 0, 0], [2, 0], [1, 1, 1]],
  nufft23d: [[0, 0, 0], [2, 0], [1, 1, 1]],
  nufft1Batch: [[0, 0.5], [1, 0, 1, 0], 3],
  nufft2Batch: [[0, 0.5], [1, 0, 1, 0]],
  nufft3: [[0], [2, 0], [1]],
  nufftScratchLen: [16],
  nufftGridScratchLen: [[3, 4]],
  nufft3ScratchLen: [[0], [1]],
  polar: [[2, 0], [0, 0, 0]],
};
const rational = x => Number.isInteger(x) ? BigInt(x) : { num: BigInt(x * 2), den: 2n };
let calls = 0;
for (const row of rows) {
  const name = camel(row[1]);
  assert.ok(name in examples, `example required for ${name}`);
  for (const [column, suffix] of [[3, 'F32'], [5, 'Ratio']]) {
    const form = name + suffix;
    if (row[column] === '-') {
      assert.equal(api[form], undefined, form);
      continue;
    }
    assert.equal(typeof api[form], 'function', form);
    const args = structuredClone(examples[name]);
    if (suffix === 'Ratio') {
      // Shape is an integer geometry parameter, not a real input.
      args.forEach((arg, i) => {
        if (Array.isArray(arg) && !(i === 2 && /[23]d$/.test(name))) args[i] = arg.map(rational);
      });
    }
    // Keep the listed tolerance unless it is below the Rust f32 precision limit.
    const listed = Number(/\b(1e-\d+|0\.1)(?:_f64)?/.exec(row[8])?.[1] ?? 1e-6);
    const eps = suffix === 'F32' ? Math.max(listed, 1e-5) : listed;
    const option = suffix === 'Ratio' ? { eps: { num: 1n, den: BigInt(Math.round(1 / eps)) } } : { eps };
    const dimension = name.startsWith('nufft3') ? [1] : [];
    const actual = api[form](...args, ...dimension, option);
    const expected = api[name](...examples[name], ...dimension, { eps, precision: suffix === 'F32' ? 32 : 64 });
    if (typeof expected === 'bigint') {
      if (suffix === 'Ratio') assert.deepEqual(actual, { num: expected, den: 1n });
      else assert.equal(actual, Math.fround(Number(expected)));
    }
    else assert.deepEqual(actual, expected, form);
    calls++;
  }
}
assert.throws(() => api.nudft1DirectRatio([2n ** 53n + 1n], [1n, 0n], 1), /exact|represent/);
assert.throws(() => api.nudft1DirectRatio([{ num: 1n, den: 0n }], [1n, 0n], 1), /denominator/);
assert.throws(() => api.nudft1DirectRatio([2n ** 63n], [1n, 0n], 1), /64/);
assert.throws(() => api.nudft1DirectF32([Number.MAX_VALUE], [1, 0], 1), /finite/);
assert.deepEqual(api.nudft1DirectRatio([0n], [{ num: 3n, den: 2n }, 0n], 1), new Float64Array([1.5, 0]));
// Integer input and equivalent ratios must share exact conversion rules.
for (const value of [-(1n << 63n), (1n << 53n), -(1n << 53n)]) {
  assert.deepEqual(api.nudft1DirectRatio([0n], [value, 0n], 1),
    api.nudft1Direct([0], [Number(value), 0], 1));
}
for (const value of [(1n << 53n) + 1n, -((1n << 53n) + 1n), (1n << 63n) - 1n]) {
  assert.throws(() => api.nudft1DirectRatio([0n], [value, 0n], 1), /exact|represent/);
  assert.throws(() => api.nufftScratchLenRatio(16, { eps: value }), /exact|represent/);
}
assert.deepEqual(api.nudft1DirectRatio([0n], [{ num: 9007199254740993n, den: 3n }, 0n], 1),
  new Float64Array([3002399751580331, 0]));
assert.deepEqual(api.nudft1DirectRatio([0n], [{ num: 3n, den: -2n }, 0n], 1),
  new Float64Array([-1.5, 0]));
assert.throws(() => api.nufftScratchLenRatio(16, { eps: { num: 1n, den: 0n } }), /denominator/);
assert.throws(() => api.nudft1DirectRatio([0n], [{ num: 1n, den: 1n << 63n }, 0n], 1), /64/);
assert.throws(() => api.nudft1DirectRatio([0n], [1, 0n], 1), /64/);
assert.throws(() => api.nudft1DirectF32([0], [Number.MAX_VALUE, 0], 1), /finite/);
assert.throws(() => api.nufft1F32([0], [1, 0], 1, { eps: Number.MAX_VALUE }), /finite/);
const precise = 1 + 2 ** -25;
assert.deepEqual(api.nudft1DirectF32([precise], [precise, 0], 1),
  api.nudft1Direct([Math.fround(precise)], [Math.fround(precise), 0], 1, { precision: 32 }));
assert.deepEqual(api.nufftScratchLenRatio(16, { eps: { num: 1n, den: 1000000000n } }),
  { num: api.nufftScratchLen(16, { eps: 1e-9 }), den: 1n });
assert.deepEqual(api.nufft1F32([0], [1, 0], 1),
  api.nufft1([0], [1, 0], 1, { precision: 32, eps: Math.fround(1e-5) }));
assert.deepEqual(api.nufft1Ratio([0n], [1n, 0n], 1, {
  eps: { num: 1n, den: 100n }, stdDev: { num: 1n, den: 10n }, pointStdDev: [0n],
}), api.nufft1([0], [1, 0], 1, { eps: 0.01, stdDev: 0.1, pointStdDev: [0] }));
assert.deepEqual(api.nufft1F32([0], [1, 0], 1, {
  eps: 0.01, stdDev: [0.1, 0.2], pointStdDev: 0,
}), api.nufft1([0], [1, 0], 1, {
  precision: 32, eps: Math.fround(0.01), stdDev: [Math.fround(0.1), Math.fround(0.2)], pointStdDev: 0,
}));
console.log(`JavaScript number forms: ${calls} registry examples and precision boundaries PASS`);
