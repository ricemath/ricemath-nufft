// Given the nudft port, require a Blood function, a Rust table line and a replay name for each public function.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const source = readFileSync("blood/nufft/nudft.blood", "utf8");
const checker = readFileSync("blood/check/main.blood", "utf8");
const example = readFileSync("examples/blood_table.rs", "utf8");
const replay = readFileSync("blood/check/tests/replay.mjs", "utf8");
const functions = [...source.matchAll(/^pub fn (\w+)\(/gm)].map(match => match[1]);
assert.deepEqual(functions, ["nudft1_direct", "nudft1_direct_f32", "nudft1_direct_u", "nudft1_direct_u_f32"]);
for (const name of functions) {
  assert.ok(example.includes(`"${name}"`), name);
  assert.ok(checker.includes(`ricemath_nufft.${name}(`), name);
  assert.ok(replay.includes(`"${name}"`), name);
}
assert.match(source, /^\/\/ Not ported: nudft1_direct_ratio:/m);
assert.ok(!source.includes("std.math.") && !/\bextern\b/.test(source));
console.log("Nudft source coverage: four native functions with table lines and replay names");
