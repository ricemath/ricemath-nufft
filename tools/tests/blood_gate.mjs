// Given isolated trees, prove the Blood gate's source and execution guards without a compiler.
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";

const started = performance.now();
const checker = resolve("tools/check_blood.py");
const temp = mkdtempSync(join(tmpdir(), "nufft-blood-guards-"));
const clean = {
  "Cargo.toml": '[package]\nversion = "0.1.0"\n',
  "blood/workspace.blood": 'Workspace { members: ["nufft", "check", "example", "bench"], toolchain: "0.0.25" }',
  "blood/nufft/package.blood": 'Package { name: "ricemath_nufft", version: "0.1.0", caps: [] }',
  "blood/check/package.blood": 'Package { name: "check", deps: [Dep { name: "ricemath_nufft" }] }',
  "blood/bench/package.blood": 'Package { name: "bench", deps: [Dep { name: "ricemath_nufft" }], caps: [] }',
  "blood/bench/main.blood": 'namespace bench\npub fn bench_x(mut b: std.perf.Bencher) -> u64 { 0u64 }',
  "blood/nufft/math.blood": 'namespace ricemath_nufft\n// extern fn sin( std.sys.Fs\n/* ffi /* extern */ cos( */\npub fn add() { "extern sin( std.sys.Fs" }',
  "blood/nufft/math_tests.blood": 'namespace ricemath_nufft\ntest "one" { assert(true) }',
};
function run(root, input) {
  const args = ["-I", checker, root];
  if (input !== undefined) args.push("--test-output");
  const result = spawnSync("python3", args, { input, encoding: "utf8", timeout: 10000 });
  assert.equal(result.error, undefined);
  return result;
}
function tree(changes = {}) {
  for (const [name, text] of Object.entries({ ...clean, ...changes })) {
    mkdirSync(join(temp, name, ".."), { recursive: true });
    writeFileSync(join(temp, name), text);
  }
}
try {
  tree();
  assert.equal(run(temp).status, 0);
  const bad = [
    ["blood/workspace.blood", 'Workspace { members: ["nufft", "check", "example", "bench"] }'],
    ["blood/workspace.blood", clean["blood/workspace.blood"].replace("0.0.25", "0.0.24")],
    ...["ffi: []", "deps: []", "test_deps: []", "caps: [.Fs]", 'version: "9.0.0"'].map(value => [
      "blood/nufft/package.blood", clean["blood/nufft/package.blood"].replace("caps: []", value),
    ]),
    ["blood/check/package.blood", 'Package { name: "check", ffi: [] }'],
    ["blood/bench/package.blood", 'Package { name: "bench", deps: [Dep { name: "ricemath_nufft" }], caps: [], ffi: [] }'],
    ["blood/bench/package.blood", 'Package { name: "bench", deps: [Dep { name: "ricemath_nufft" }, Dep { name: "other" }], caps: [] }'],
    ["blood/bench/package.blood", 'Package { name: "bench", deps: [Dep { name: "ricemath_nufft" }], caps: [.Fs] }'],
    ["blood/bench/main.blood", "namespace bench\nextern fn x()"],
    ["blood/bench/main.blood", "namespace bench\nextern service X {}"],
    ["blood/check/extra/package.blood", 'Package { name: "extra", ffi: [] }'],
    ["blood/nufft/math.blood", "namespace ricemath_nufft\nextern service X {}"],
    ["blood/nufft/math.blood", "namespace ricemath_nufft\nextern fn x()"],
    ["blood/check/bad.blood.in", "namespace check\nextern fn x()"],
    ...["std.sys.Fs.read_text()", "needs { std . sys . Fs }", "std.sys.Stdio"].map(value => ["blood/nufft/math.blood", value]),
    ..."exp exp2 expm1 ln log1p log2 log10 pow sin cos sin_cos tan asin acos atan atan2 sinh cosh tanh cbrt hypot erf erfc".split(" ").map(name => ["blood/nufft/math.blood", `std.math.${name} (1)`]),
    ["blood/nufft/math_tests.blood", "// test \"fake\" {}"],
  ];
  for (const [name, text] of bad) {
    tree({ [name]: text });
    const result = run(temp);
    assert.notEqual(result.status, 0, `${name}: ${text}`);
    assert.ok((result.stdout + result.stderr).includes(name.endsWith("math_tests.blood") ? "blood/nufft" : name), result.stdout + result.stderr);
    if (!(name in clean)) rmSync(join(temp, name));
  }
  tree();
  const summary = "picked=1 executed=1 passed=1 failed=0 skipped=0 refused=0\n";
  assert.equal(run(temp, summary).status, 0);
  for (const text of ["", summary.replace("executed=1", "executed=0"), summary + "cached=1", summary.replace("failed=0", "failed=1"), summary.replace("skipped=0", "skipped=1"), summary.replace("refused=0", "refused=1"), summary + summary]) {
    assert.notEqual(run(temp, text).status, 0, text);
  }
  // Given a PATH without blood, the real step must stop before any build or test.
  const missing = spawnSync("/bin/bash", ["-c", 'set -euo pipefail; . tools/require_tools.sh; have() { require_tools "$1"; }; step() { echo "$*"; }; PATH=/nonexistent; . tools/gate.d/49-blood.sh'], { encoding: "utf8" });
  assert.notEqual(missing.status, 0);
  assert.match(missing.stdout + missing.stderr, /MISSING TOOL: blood/);
  assert.doesNotMatch(missing.stdout + missing.stderr, /skip|pass/i);
  // The Blood step compiles blood/bench/ as a workspace member with `blood check`; it never runs a benchmark.
  const step = readFileSync("tools/gate.d/49-blood.sh", "utf8");
  assert.ok(step.includes("blood_run check") && !/\bbench\b/.test(step.replace(/^#.*$/gm, "")));
  const scope = spawnSync("python3", ["-I", "-c", 'import sys; sys.path.insert(0,"tools"); import gate_scope as g; assert g.owner("blood/nufft/a.blood") == "blood"; assert g.owner("docs/blood.md") == "blood"; assert g.language("Blood native checks") == "blood"'], { encoding: "utf8" });
  assert.equal(scope.status, 0, scope.stderr);
  const bugs = readFileSync("blood/COMPILER-BUGS.md", "utf8");
  assert.ok(bugs.startsWith("# Blood compiler faults"));
  assert.ok(bugs.includes("This file lists faults") && bugs.includes("A limitation that is not a fault"));
  for (const part of ["Minimized complete source", "package.blood", "exact commands", "blood --version", "OS version and architecture", "expected output", "actual full messages", "workaround", "sizes tried"]) assert.ok(bugs.includes(part), part);
  assert.ok(!bugs.includes("<!-- user-page -->"));
  const ignore = readFileSync(".gitignore", "utf8");
  assert.ok(ignore.includes("/blood/.blood/") && ignore.includes("/blood/*/.blood/"));
  const changelog = spawnSync("python3", ["-I", "tools/parts.py", "--show", "CHANGELOG.md"], { encoding: "utf8" });
  assert.equal(changelog.status, 0);
  const entry = readFileSync("CHANGELOG.d/blood-gate.md", "utf8").trim();
  assert.equal(changelog.stdout.split(entry).length - 1, 1);
  const parts = readdirSync("tools/gate.d").filter(name => /^\d\d-.*\.sh$/.test(name)).sort();
  const bloodParts = parts.filter(name => /^step "Blood /m.test(readFileSync(join("tools/gate.d", name), "utf8")));
  assert.deepEqual(bloodParts, ["49-blood.sh"]);
  const bloodIndex = parts.indexOf(bloodParts[0]);
  assert.ok(parts.indexOf("12-number-forms.sh") < bloodIndex);
  assert.ok(bloodIndex < parts.indexOf("50-basics.sh"));
  const gate = readFileSync("tools/gate.sh", "utf8");
  assert.ok(gate.indexOf('step "Visual Basic') < gate.indexOf("for part in tools/gate.d/"));
  assert.ok(gate.indexOf("for part in tools/gate.d/") < gate.indexOf('step "user pages'));
  assert.ok(performance.now() - started < 60000);
  console.log(`Blood gate guards: passed (${Math.round(performance.now() - started)} ms)`);
} finally {
  rmSync(temp, { recursive: true, force: true });
}
