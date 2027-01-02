// Given grid declarations four to six, require Blood functions, table lines and replay names for each precision.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const rustGrid = readFileSync("src/grid.rs", "utf8");
const names = [...rustGrid.matchAll(/^pub fn (\w+)/gm)].map(match => match[1]);
const middle = names.slice(3, 6);
assert.deepEqual(middle, ["nufft2_2d", "nufft2_2d_u", "nufft1_3d"]);

const grid = readFileSync("blood/nufft/grid.blood", "utf8");
const checker = readFileSync("blood/check/main.blood", "utf8");
const example = readFileSync("examples/blood_table.rs", "utf8");
const tests = readFileSync("blood/nufft/grid_tests.blood", "utf8");
for (const name of middle) {
  for (const form of [name, `${name}_f32`]) {
    assert.ok(new RegExp(`^pub fn ${form}\\(`, "m").test(grid), form);
    assert.ok(checker.includes(`ricemath_nufft.${form}(`), form);
    assert.ok(tests.includes(`${form}(`), form);
  }
  assert.ok(example.includes(`"${name}{suffix}`) || example.includes(`"${name}"`), name);
}
for (const text of [grid, checker, tests]) {
  assert.ok(!/\bextern\b/.test(text));
}
console.log("Middle grid group source coverage: three functions in f64 and f32 verified");
