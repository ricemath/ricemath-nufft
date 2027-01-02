// Given the first grid group and unblocked targets uncertainty, require Blood functions, table lines and replay names.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const rustGrid = readFileSync("src/grid.rs", "utf8");
const firstThree = [...rustGrid.matchAll(/^pub fn (\w+)/gm)].slice(0, 3).map(match => match[1]);
assert.deepEqual(firstThree, ["nufft_grid_scratch_len", "nufft1_2d", "nufft1_2d_u"]);

const gridSource = readFileSync("blood/nufft/grid.blood", "utf8");
const targetsSource = readFileSync("blood/nufft/targets.blood", "utf8");
const checker = readFileSync("blood/check/main.blood", "utf8");
const example = readFileSync("examples/blood_table.rs", "utf8");
const replay = readFileSync("blood/check/tests/replay.mjs", "utf8");

for (const structName of ["GridStdDev", "GridStdDev_f32"]) {
  assert.ok(gridSource.includes(`pub struct ${structName}`), structName);
}

const gridFunctions = [...gridSource.matchAll(/^pub fn (\w+)\(/gm)].map(match => match[1]);
assert.deepEqual(gridFunctions.slice(0, 6), [
  "nufft_grid_scratch_len",
  "nufft_grid_scratch_len_f32",
  "nufft1_2d",
  "nufft1_2d_f32",
  "nufft1_2d_u",
  "nufft1_2d_u_f32",
]);
assert.deepEqual(gridFunctions.slice(6).sort(), ["nufft1_3d", "nufft1_3d_f32", "nufft1_3d_u", "nufft1_3d_u_f32", "nufft2_2d", "nufft2_2d_f32", "nufft2_2d_u", "nufft2_2d_u_f32", "nufft2_3d", "nufft2_3d_f32", "nufft2_3d_u", "nufft2_3d_u_f32"]);

for (const name of [...gridFunctions.slice(0, 6), "nufft3_u", "nufft3_u_f32"]) {
  assert.ok(checker.includes(`ricemath_nufft.${name}(`), name);
  assert.ok(replay.includes(`"${name}"`), name);
}
for (const base of ["nufft_grid_scratch_len", "nufft1_2d", "nufft1_2d_u", "nufft3_u"]) {
  assert.ok(example.includes(base), base);
}
assert.match(gridSource, /^\/\/ Not ported: nufft1_2d_ratio:/m);
assert.doesNotMatch(targetsSource, /Not ported: nufft3_u/);
for (const text of [gridSource, targetsSource]) {
  assert.ok(!text.includes("std.math.") && !/\bextern\b/.test(text));
}
console.log("First grid group source coverage: six grid functions and two targets uncertainty functions verified");
