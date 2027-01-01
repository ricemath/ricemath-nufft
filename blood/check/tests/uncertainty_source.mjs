// Given the uncertainty port, require replay coverage and the recorded math omissions.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const source = readFileSync("blood/nufft/uncertainty.blood", "utf8");
const checker = readFileSync("blood/check/main.blood", "utf8");
const example = readFileSync("examples/blood_table.rs", "utf8");
const replay = readFileSync("blood/check/tests/replay.mjs", "utf8");
// Given the native zero methods, every ported function must have a Rust line and a Blood call.
const functions = [...source.matchAll(/^pub fn ([\w.]+)\(/gm)].map(match => match[1]);
assert.deepEqual(functions, ["ComplexVariance.zero", "ComplexVariance_f32.zero"]);
for (const name of functions) {
  assert.ok(example.includes(`${name}\\t`), name);
  assert.ok(checker.includes(`ricemath_nufft.${name}()`), name);
  assert.ok(replay.includes(`"${name}"`), name);
}
for (const [name, math] of [["polar", "atan2"], ["polar_f32", "atan2f"]]) {
  assert.match(source, new RegExp(`^// Not ported: ${name}: requires ${math},`, "m"));
  assert.ok(!source.includes(`fn ${name}(`));
  const dependency = readFileSync(`blood/nufft/math_${math}.blood`, "utf8");
  assert.ok(dependency.startsWith(`// Not ported: ${math}:`));
}
for (const name of ["ComplexVariance", "ComplexVariance_f32", "Polar", "Polar_f32"]) {
  assert.ok(source.includes(`pub struct ${name} {`), name);
}
assert.ok(!source.includes("std.math."));
console.log("Uncertainty source coverage: two native zero functions; polar precisions omitted for recorded atan2 limitations");
