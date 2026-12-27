import assert from 'node:assert/strict';
import { createNufft, NufftError } from '../js/index.js';
import { bytes } from './common.mjs';
const { instance } = await WebAssembly.instantiate(bytes);
const b = instance.exports;
// Inject this real instance so retained storage is observable after every call.
const { Nufft } = await import('../js/index.js');
const api = new Nufft(b);
const cases = [
  ['points', () => api.nufft1([NaN], [1, 0], 3)],
  ['strengths', () => api.nudft1Direct([0], [], 3)],
  ['strengths', () => api.nufft1([0], [NaN, 0], 3)],
  ['strengths', () => api.nudft1Direct([0], [1], 3)],
  ['points', () => api.nufft12d([0], [1, 0], [2, 2])],
  ['targets', () => api.nufft3([0, 0], [1, 0], [0], 2)],
  ['variance', () => api.polar([1, 0], [0, 0])],
  ['std_dev', () => api.nufft1([0], [1, 0], 3, { stdDev: [0, 0, 0, 0] })],
  ['eps', () => api.nufft1([0], [1, 0], 3, { eps: 0 })],
  ['std_dev', () => api.nufft1([0], [1, 0], 3, { stdDev: -1 })],
  ['std_dev', () => api.nufft1([0], [1, 0], 3, { stdDev: 0, pointStdDev: NaN })],
  ['sign', () => api.nudft1Direct([0], [1, 0], 3, { sign: 0 })],
  ['size', () => api.nufft1([0], [1, 0], 2 ** 53)],
  ['shape', () => api.nufft12d([0, 0], [1, 0], [2])],
  ['precision', () => api.nufft1([0], [1, 0], 3, { precision: 16 })],
  ['mode_order', () => api.nufft1([0], [1, 0], 3, { modeOrder: 'bad' })],
  ['count', () => api.nufft1Batch([0], [1, 0], 3, { count: 0 })],
];
for (let i = 0; i < 100; i++) {
  for (const [argument, call] of cases) {
    assert.throws(call, e => e instanceof NufftError && e.argument === argument && e.kind && e.reason.length > 0 && e.message.includes(argument));
    assert.equal(b.retained(), 0, 'storage released after an error');
  }
  assert.equal(api.nudft1Direct([0], [1, 0], 3).length, 6);
  assert.equal(b.retained(), 0, 'storage released after success');
}
// Retained table: kind, name and reason for the shared probes; the error bytes arrive as kind<TAB>name<TAB>reason.
const table = [
  ['NaN point', () => api.nufft1([NaN], [1, 0], 3), 'InvalidInput', 'points', 'must be finite'],
  ['bad eps', () => api.nufft1([0], [1, 0], 3, { eps: 0 }), 'InvalidInput', 'eps', 'must be between the precision limit and 0.1'],
  ['bad eps f32', () => api.nufft1([0], [1, 0], 3, { eps: 1e-12, precision: 32 }), 'InvalidInput', 'eps', 'must be between the precision limit and 0.1'],
  ['short strengths', () => api.nudft1Direct([0], [], 3), 'Length', 'strengths', 'length 0, expected 1'],
  ['native overflow', () => api.nudft1Direct([0, 0], [Number.MAX_VALUE, 0, Number.MAX_VALUE, 0], 3), 'Overflow', 'nudft1_direct', 'the value does not fit'],
  ['wrapper size rejection (not the native Overflow)', () => api.nufft1([0], [1, 0], 2 ** 53), 'InvalidInput', 'size', 'must be an integer from 0 through 4294967295'],
];
for (const [label, call, kind, name, reason] of table) {
  assert.throws(call, e => e instanceof NufftError && e.kind === kind && e.argument === name && e.reason === reason && e.message.includes(name), label);
  assert.equal(b.retained(), 0, label);
}
const other = await createNufft(bytes);
assert.deepEqual(other.nudft1Direct([0], [1, 0], 3), api.nudft1Direct([0], [1, 0], 3));
console.log('Argument errors and buffer release: PASS');
