import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { api, rows, list, record, compareNative, close } from './common.mjs';
let count = 0;
for (const row of rows) {
  const match = /^type([123])_([123])d$/.exec(row.name);
  if (!match) continue;
  const type = Number(match[1]), dim = Number(match[2]);
  const [sign, shapeOrTargets, p, v] = row.args;
  const points = list(p), values = list(v), extra = list(shapeOrTargets);
  const n = type === 1 ? extra.reduce((a, b) => a * b, 1) : (type === 2 ? points.length / dim : extra.length / dim);
  for (const precision of [32, 64]) {
    const options = { sign: Number(sign), precision, eps: precision === 32 ? 1e-5 : 1e-12 };
    let result, op;
    if (type === 3) { result = api.nufft3(points, values, extra, dim, options); op = 6; }
    else if (dim === 1) { result = type === 1 ? api.nufft1(points, values, n, options) : api.nufft2(points, values, options); op = type === 1 ? 2 : 3; }
    else { result = api[`nufft${type}${dim}d`](points, values, extra, options); op = type === 1 ? 4 : 5; }
    close(result, row.value, 12 * options.eps * row.scale, row.name);
    record(op, dim, points, values, dim === 1 && type !== 3 ? [] : extra, n, options, result);
    count++;
    if (dim === 1 && type !== 3) {
      const direct = type === 1 ? api.nudft1Direct(points, values, n, options) : api.nudft2Direct(points, values, options);
      close(direct, row.value, (precision === 32 ? 3e-5 : 1e-12) * row.scale, 'direct ' + row.name);
      record(type - 1, dim, points, values, [], n, options, direct);
      // Batches share the same points, with two copies of the input vector.
      const batchOptions = { ...options, count: 2 };
      const batch = type === 1 ? api.nufft1Batch(points, [...values, ...values], n, batchOptions) : api.nufft2Batch(points, [...values, ...values], batchOptions);
      close(batch, [...row.value, ...row.value], 12 * options.eps * row.scale, 'batch ' + row.name);
      record(type === 1 ? 7 : 8, 1, points, [...values, ...values], [], n, batchOptions, batch);
    }
  }
}
for (const row of rows.filter(row => row.name === 'polar')) {
  const [re, im, vr, vi, cov] = row.args.map(Number);
  if (row.error) { assert.throws(() => api.polar([re, im], [vr, vi, cov])); continue; }
  const result = api.polar([re, im], [vr, vi, cov]);
  close(result, row.value, 1e-14, 'polar');
  record(9, 1, [], [re, im], [vr, vi, cov], 0, {}, result);
}
// Fresh generated points: one-dimensional rows in both precisions, with native bit comparison.
const fresh = readFileSync(new URL('../../tests/sverif/generated/fresh_points.tsv', import.meta.url), 'utf8').trimEnd().split('\n').slice(2);
let freshCount = 0;
for (const line of fresh) {
  const [name, sign, shape, p, v, , value, scale] = line.split('\t');
  if (name !== 'type1_1d' && name !== 'type2_1d') continue;
  const points = list(p), values = list(v), n = name === 'type1_1d' ? Number(shape) : points.length;
  for (const precision of [32, 64]) {
    const options = { sign: Number(sign), precision, eps: precision === 32 ? 1e-5 : 1e-12 };
    const result = name === 'type1_1d' ? api.nufft1(points, values, n, options) : api.nufft2(points, values, options);
    close(result, list(value), 10 * options.eps * Number(scale || 1), 'fresh ' + name);
    record(name === 'type1_1d' ? 2 : 3, 1, points, values, [], n, options, result);
    freshCount++;
  }
}
assert.ok(freshCount > 0);
assert.ok(count > 0);
compareNative('fixtures');
console.log(`Node fixture replay: ${count} cases PASS`);
