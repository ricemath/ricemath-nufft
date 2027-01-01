// Given the module-order rule, deferred modules must retain their dependency evidence.
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";

const started = performance.now();
const read = path => readFileSync(path, "utf8");
const line = read("src/line.rs");
const selected = [...line.matchAll(/^pub fn (\w+)/gm)].slice(0, 3).map(match => match[1]);
assert.deepEqual(selected, ["nufft_scratch_len", "nufft1", "nufft2"]);
const generated = read("src/generated/line.rs");
for (const name of selected) {
  if (name !== "nufft_scratch_len") assert.ok(generated.includes(`fn ${name}_f32(`), name);
}
// Given missing atan2, line cannot be ported as a module even though geometry needs no math.
assert.ok(line.includes("libm::atan2(sin, cos)"));
for (const name of ["atan2", "atan2f"]) {
  const source = read(`blood/nufft/math_${name}.blood`);
  assert.ok(source.startsWith(`// Not ported: ${name}:`));
  assert.ok(!source.includes(`fn libm_${name}(`));
}
// Given the cross-module cycle, no local copy of a later module may stand in for its types.
assert.match(line, /use crate::\{[^}]*InputStdDev, Sign, fft/);
assert.match(read("src/fft.rs"), /use crate::\{Complex, Float, Sign\}/);
const nudft = read("src/nudft.rs");
assert.ok(nudft.includes("pub enum Sign"));
assert.ok(nudft.includes("pub struct InputStdDev"));
for (const name of ["finite_out", "finite_variance"]) assert.ok(nudft.includes(`crate::line::${name}`));
for (const name of ["line", "fft", "nudft"]) assert.ok(!existsSync(`blood/nufft/${name}.blood`), name);
const native = read("blood/nufft/complex.blood") + read("blood/nufft/uncertainty.blood");
assert.doesNotMatch(native, /(?:enum Sign|struct InputStdDev)/);
const docs = read("blood/check/README.md");
assert.ok(docs.includes("## First line declarations"));
for (const name of selected) assert.ok(docs.includes(`\`${name}\``), name);
assert.ok(docs.includes("NUFFT-BLOOD-4-MODULES-FROM-NUDFT"));
assert.ok(docs.includes("line::finite_out"));
assert.ok(docs.includes("line::finite_variance"));
assert.ok(docs.includes("line_first_source.mjs"));
assert.ok(performance.now() - started < 1000, "Dependency checks must finish under one second");
console.log("First line dependency checks passed: three declarations deferred; no placeholder modules or copied types");
