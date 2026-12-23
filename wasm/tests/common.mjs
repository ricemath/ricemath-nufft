import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
import { createNufft } from '../js/index.js';
export const bytes = readFileSync(new URL('../../target/wasm32-unknown-unknown/release/ricemath_nufft_wasm.wasm', import.meta.url));
export const api = await createNufft(bytes);
export const packets = [];
export const outputs = [];
export function bits(values) {
  const b = new DataView(new ArrayBuffer(8));
  return Array.from(values, x => { b.setFloat64(0, x); return b.getBigUint64(0).toString(16).padStart(16, '0'); }).join(',');
}
export function record(op, dim, points, values, extra, n, options, result) {
  const sd = typeof options.stdDev === 'number' ? [options.stdDev, options.stdDev] : (options.stdDev ?? [0, 0]);
  const psd = typeof options.pointStdDev === 'number' ? Array(dim).fill(options.pointStdDev) : (options.pointStdDev ?? Array(dim).fill(0));
  const u = options.stdDev !== undefined || options.pointStdDev !== undefined;
  packets.push([[op, dim, options.precision ?? 64, Number(u)], points, values, extra, sd, psd,
    [n, options.sign ?? -1, options.eps ?? 1e-6, options.count ?? 1, options.modeOrder === 'fft' ? 1 : 0]].map(v => Array.from(v).join(',')).join('|'));
  outputs.push(typeof result === 'bigint' ? bits([Number(result)]) : bits(!Array.isArray(result) && !ArrayBuffer.isView(result) ? [...result.values, ...result.variance] : result));
}
export function compareNative(label) {
  const result = spawnSync(fileURLToPath(new URL('../../target/debug/reference', import.meta.url)), [], { input: packets.join('\n') + '\n', encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  assert.equal(result.status, 0, result.stderr);
  const native = result.stdout.trimEnd().split('\n');
  assert.equal(native.length, outputs.length);
  for (let i = 0; i < native.length; i++) assert.equal(outputs[i], native[i], `${label} packet ${i}`);
  console.log(`${label}: ${outputs.length} native Rust bit comparisons PASS`);
}
export function close(actual, expected, limit, label) {
  assert.equal(actual.length, expected.length, label);
  actual.forEach((v, i) => assert.ok(Math.abs(v - expected[i]) <= limit, `${label}: ${i}: ${v} != ${expected[i]} (limit ${limit})`));
}
export function list(s) { return s === '' ? [] : s.split(',').map(Number); }
export const rows = readFileSync(new URL('../../tests/fixtures/values.tsv', import.meta.url), 'utf8').trimEnd().split('\n').slice(2).map(line => {
  const [name, args, error, value, scale] = line.split('\t');
  return { name, args: args.split(';'), error, value: list(value), scale: Number(scale) };
});
