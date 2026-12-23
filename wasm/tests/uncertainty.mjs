import assert from 'node:assert/strict';
import { api, rows, list, record, compareNative, close, bits, outputs } from './common.mjs';
for (const precision of [32, 64]) {
  const options = { precision, eps: precision === 32 ? 1e-5 : 1e-12 };
  const p = [0.1, -0.3], v = [1, 0.5, -0.25, 0.75], targets = [-1.5, 0, 2.5];
  const cases = [
    [0, 1, p, v, [], 3, o => api.nudft1Direct(p, v, 3, o)],
    [2, 1, p, v, [], 3, o => api.nufft1(p, v, 3, o)],
    [3, 1, p, v, [], 2, o => api.nufft2(p, v, o)],
    [7, 1, p, [...v, ...v], [], 3, o => api.nufft1Batch(p, [...v, ...v], 3, { ...o, count: 2 })],
    [8, 1, p, [...v, ...v], [], 2, o => api.nufft2Batch(p, [...v, ...v], { ...o, count: 2 })],
  ];
  for (const dim of [1, 2, 3]) {
    const points = Array.from({ length: 2 * dim }, (_, i) => (i + 1) * 0.1);
    const t = Array.from({ length: 3 * dim }, (_, i) => i * 0.2 - 0.3);
    cases.push([6, dim, points, v, t, 3, o => api.nufft3(points, v, t, dim, o)]);
    if (dim > 1) {
      const shape = Array(dim).fill(2);
      const modes = Array.from({ length: 2 ** (dim + 1) }, (_, i) => i * 0.125);
      cases.push([4, dim, points, v, shape, 2 ** dim, o => api[`nufft1${dim}d`](points, v, shape, o)]);
      cases.push([5, dim, points, modes, shape, 2, o => api[`nufft2${dim}d`](points, modes, shape, o)]);
    }
  }
  for (const [op, dim, points, values, extra, n, call] of cases) {
    const base = call(options);
    for (const stdDev of [0, 0.125, [0.125, 0.25]]) {
      const o = { ...options, stdDev, ...(op === 7 || op === 8 ? { count: 2 } : {}) };
      const result = call(o);
      assert.equal(bits(result.values), bits(base), `same value bits op ${op}`);
      if (stdDev === 0) assert.ok(result.variance.every(v => v === 0));
      record(op, dim, points, values, extra, n, o, result);
    }
    for (const stdDev of [-1, NaN, Infinity, [0, -1], [1, 2, 3]]) {
      const bad = { ...options, stdDev, ...(op === 7 || op === 8 ? { count: 2 } : {}) };
      let error;
      try { call(bad); } catch (e) { error = e; }
      assert.equal(error.argument, 'std_dev');
      assert.ok(error.reason.length > 0);
      record(op, dim, points, values, extra, n, bad, []);
      outputs[outputs.length - 1] = `${error.kind}\t${error.argument}\t${error.reason}`;
    }
  }
  const plan = api.plan1(3, options);
  plan.setPoints(p);
  assert.equal(bits(plan.execute1(v)), bits(api.nufft1Batch(p, v, 3, options)));
  assert.equal(bits(plan.execute1(v, { stdDev: 0.125 }).values), bits(plan.execute1(v)));
  const modes = [...v, 0.5, -0.5];
  assert.equal(bits(plan.execute2(modes)), bits(api.nufft2Batch(p, modes, options)));
  assert.throws(() => plan.execute2(v), e => e.argument === 'modes');
  assert.equal(bits(plan.execute2(modes, { stdDev: 0 }).values), bits(plan.execute2(modes)));
  assert.throws(() => plan.setPoints([NaN]));
  assert.equal(bits(plan.execute1(v)), bits(api.nufft1Batch(p, v, 3, options)));
  const fft = api.plan1(3, { ...options, modeOrder: 'fft' });
  fft.setPoints(p);
  assert.equal(bits(fft.execute1(v)), bits(api.nufft1Batch(p, v, 3, { ...options, modeOrder: 'fft' })));
  // Nonzero position deviations use the Rust first-derivative propagation.
  const o = { ...options, stdDev: [0.125, 0.25], pointStdDev: [0.01, 0.02] };
  record(0, 1, p, v, [], 3, o, api.nudft1Direct(p, v, 3, o));
  record(6, 1, p, v, targets, 3, o, api.nufft3(p, v, targets, 1, o));
  for (const [op, dim, points, extra, n, result] of [
    [10, 1, [], [], 3, api.nufftScratchLen(3, options)],
    [11, 2, [], [2, 3], 0, api.nufftGridScratchLen([2, 3], options)],
    [12, 1, p, targets, 0, api.nufft3ScratchLen(p, targets, 1, options)],
  ]) record(op, dim, points, [], extra, n, options, result);
}
for (const row of rows.filter(r => r.name === 'type1_1d_u')) {
  const [n, p, v, sd, psd] = row.args;
  const o = { sign: 1, stdDev: list(sd), pointStdDev: list(psd), eps: 1e-12 };
  const result = api.nudft1Direct(list(p), list(v), Number(n), o);
  close(result.variance, row.value, 1e-11 * row.scale, row.name);
  record(0, 1, list(p), list(v), [], Number(n), o, result);
}
compareNative('uncertainty and scratch');
