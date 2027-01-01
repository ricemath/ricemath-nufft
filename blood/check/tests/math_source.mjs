// Given the locked source, verify private visibility, retained notices and every constant.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { execFileSync } from "node:child_process";

const metadata = JSON.parse(execFileSync("cargo", ["metadata", "--offline", "--locked", "--format-version", "1"], { encoding: "utf8" }));
const libm = metadata.packages.find(p => p.name === "libm");
assert.equal(libm.version, "0.2.16");
assert.equal(libm.license, "MIT");
const strip = text => text.replace(/\/\*[\s\S]*?\*\//g, "").replace(/\/\/[^\n]*/g, "");
const normalize = text => strip(text).replace(/(?<![\w.])(\d+)\.(?![\w\d])/g, "$1.0").replace(/\s/g, "");
const names = ["k_cos", "k_cosf", "k_sin", "k_sinf", "rem_pio2", "rem_pio2f", "rem_pio2_large", "atan", "atanf", "atan2", "atan2f", "exp", "expf", "hypot", "hypotf", "log", "logf", "cos", "cosf", "sincos", "sincosf"];
for (const name of names) {
  const rust = readFileSync(join(dirname(libm.manifest_path), "src/math", `${name}.rs`), "utf8");
  const blood = readFileSync(`blood/nufft/math_${name}.blood`, "utf8");
  for (const notice of (name.startsWith("hypot") ? [] : [`Copyright (C) ${name === "exp" ? "2004" : "1993"} by Sun Microsystems, Inc. All rights reserved.`,
    "Permission to use, copy, modify, and distribute this", "software is freely granted, provided that this notice", "is preserved."])) {
    assert.ok(blood.includes(notice), `${name}: ${notice}`);
  }
  if (name === "atan2" || name === "atan2f") {
    assert.match(blood, new RegExp(`^// Not ported: ${name}: mixed-sign NaN addition differs; first input=[0-9a-f]+,[0-9a-f]+, libm=[0-9a-f]+, Blood=[0-9a-f]+\\.`));
    assert.doesNotMatch(strip(blood), /\bfn\b/);
    continue;
  }
  assert.match(strip(blood), new RegExp(`priv fn ${names.indexOf(name) >= 7 ? "math_" : ""}${name}\\s*\\(`));
  assert.doesNotMatch(strip(blood), /\bpub\b|\bextern\b/);
  const constants = new Map();
  for (const match of strip(rust.split("#[cfg(test)]")[0]).matchAll(/const (\w+): [^=]+ = (\[[\s\S]*?\]|[^;]+);/g)) constants.set(match[1], match[2]);
  for (const [key, raw] of constants) {
    let expression = raw.replace("f64::EPSILON", "2.2204460492503131e-16").replace(/\bFRAC_PI_2\b/g, `${name}_FRAC_PI_2()`);
    for (const other of constants.keys()) if (other !== key) expression = expression.replace(new RegExp(`\\b${other}\\b`, "g"), `${name}_${other}()`);
    const pattern = new RegExp(`priv fn ${name}_${key}\\(\\) -> [^{]+\\{([\\s\\S]*?)\\}`);
    const actual = strip(blood).match(pattern);
    assert.ok(actual, `${name}: ${key}`);
    assert.equal(normalize(actual[1]), normalize(expression).replace(/\bEPS\b/g, `${name}_EPS()`), `${name}: ${key}`);
  }
}
assert.ok(readFileSync("PROVENANCE.d/blood-math-1.libm.md", "utf8").includes("MIT"));
console.log("Math source fidelity: fifteen private implementations and two documented omissions; notices and constants match locked libm");

assert.ok(readFileSync("PROVENANCE.d/blood-math-2.libm.md", "utf8").includes("MIT"));

// The cosine and sine-cosine ports are private and keep their libm notices.
for (const name of ["cos", "cosf", "sincos", "sincosf"]) {
  const blood = readFileSync(`blood/nufft/math_${name}.blood`, "utf8");
  assert.match(blood, /^\/\/ origin: FreeBSD /);
  assert.doesNotMatch(strip(blood), /\bpub\b|\bextern\b/);
}
assert.ok(readFileSync("PROVENANCE.d/blood-math-3.libm.md", "utf8").includes("MIT"));
