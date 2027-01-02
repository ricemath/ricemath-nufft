// Given a fresh Rust table, exercise the native replay and each damaged-table class.
import "./uncertainty_source.mjs";
import "./line_first_source.mjs";
import "./nudft_source.mjs";
import "./grid_first_source.mjs";
import "./grid_middle_source.mjs";
import "./grid_last_source.mjs";
import assert from "node:assert/strict";
import { readFileSync, writeFileSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawn } from "node:child_process";

const binary = resolve(process.argv[2] ?? "target/blood/check");
const text = readFileSync(process.argv[3] ?? "target/blood/table.tsv", "utf8");
const rows = text.trimEnd().split("\n");
// Given the two precisions and all error variants, the inventory has at least three cases per function.
const counts = new Map();
const keys = new Set();
for (const row of rows) {
  const cells = row.split("\t");
  assert.equal(cells.length, 4);
  const [name, id, input, output] = cells;
  assert.match(id, /^(0|[1-9][0-9]*)$/);
  const key = cells.slice(0, 3).join("\t");
  assert.ok(!keys.has(key), key);
  keys.add(key);
  counts.set(name, (counts.get(name) ?? 0) + 1);
  if (name.startsWith("Complex")) {
    const width = name.includes("_f32") ? 8 : 16;
    const pattern = new RegExp(`^[0-9a-f]{${width}}$`);
    for (const bits of output.split(",")) assert.match(bits, pattern);
    assert.equal(output.split(",").length, name.startsWith("ComplexVariance") ? 3 : 2);
    if (name.endsWith(".zero")) assert.equal(input, "-");
    else {
      for (const bits of input.split(",")) assert.match(bits, pattern);
      assert.equal(input.split(",").length, name.endsWith(".new") ? 2 : 4);
    }
  }
}
const expectedNames = ["nudft1_direct", "nudft1_direct_f32", "nudft1_direct_u", "nudft1_direct_u_f32", "nufft_scratch_len", "nufft_scratch_len_f32", "nufft_grid_scratch_len", "nufft_grid_scratch_len_f32", "nufft1_2d", "nufft1_2d_f32", "nufft1_2d_u", "nufft1_2d_u_f32", "nufft2_2d", "nufft2_2d_f32", "nufft2_2d_u", "nufft2_2d_u_f32", "nufft1_3d", "nufft1_3d_f32", "nufft1_3d_u", "nufft1_3d_u_f32", "nufft2_3d", "nufft2_3d_f32", "nufft2_3d_u", "nufft2_3d_u_f32", "Error.InvalidInput", "Error.Length", "Error.Overflow", "ComplexVariance.zero", "ComplexVariance_f32.zero", "nufft3", "nufft3_f32", "nufft3_scratch_len", "nufft3_scratch_len_f32", "nufft3_u", "nufft3_u_f32", "Plan1.new", "Plan1_f32.new"];
for (const type of ["Complex", "Complex_f32"]) {
  for (const op of ["zero", "new", "add", "sub", "mul"]) expectedNames.push(`${type}.${op}`);
}
assert.deepEqual([...counts.keys()].sort(), expectedNames.sort());
for (const [name, count] of counts) assert.ok(count >= 3, name);
const started = performance.now();
const dir = mkdtempSync(join(tmpdir(), "blood-replay-"));
const jobs = [];
// Each damaged-table replay is independent, so queue them and run a few at once.
function replay(name, data, valid = false) {
  const path = join(dir, `${name}.tsv`);
  writeFileSync(path, data);
  jobs.push(() => new Promise((done, fail) => {
    const child = spawn(binary, [path]);
    let output = "";
    child.stdout.on("data", chunk => { output += chunk; });
    child.stderr.on("data", chunk => { output += chunk; });
    const timer = setTimeout(() => child.kill(), 10000);
    child.on("error", fail);
    child.on("close", status => {
      clearTimeout(timer);
      try {
        if (valid) {
          assert.equal(status, 0, output);
          assert.equal(output.trim(), `Compared ${rows.length} lines`);
        } else {
          assert.notEqual(status, 0, name);
          assert.match(output.trim().split("\n").at(-1),
            /^ERROR: the Blood functions and the table/, name);
        }
        done();
      } catch (error) { fail(error); }
    });
  }));
}
replay("reference", text, true);
for (let i = 0; i < rows.length; i += 1) {
  replay(`removed-${i}`, rows.filter((_, n) => n !== i).join("\n") + "\n");
  replay(`duplicate-${i}`, text + rows[i] + "\n");
  const cells = rows[i].split("\t");
  const last = cells.at(-1);
  cells[cells.length - 1] = last.slice(0, -1) + (cells[0].startsWith("Complex") ? (Number.parseInt(last.at(-1), 16) ^ 1).toString(16) : (last.endsWith("0") ? "1" : "0"));
  replay(`bit-${i}`, rows.map((row, n) => n === i ? cells.join("\t") : row).join("\n") + "\n");
  if (cells[0].startsWith("Complex") && cells[2] !== "-") {
    const changed = rows[i].split("\t");
    const input = changed[2];
    changed[2] = input.slice(0, -1) + (Number.parseInt(input.at(-1), 16) ^ 1).toString(16);
    replay(`input-bit-${i}`, rows.map((row, n) => n === i ? changed.join("\t") : row).join("\n") + "\n");
  }
}
replay("reordered", [...rows].reverse().join("\n") + "\n", true);
for (const name of expectedNames) {
  replay(`missing-${name}`, rows.filter(row => !row.startsWith(`${name}\t`)).join("\n") + "\n");
}
replay("malformed", text + "bad\trow\n");
replay("unknown", text.replace("Complex.zero", "Unknown.zero"));
// Given deferred line functions, their names must fail replay rather than bypass coverage.
for (const name of ["nufft1", "nufft2", "nudft2_direct", "nufft1_u", "nufft2_u"]) {
  for (const suffix of ["", "_f32"]) {
    const cells = rows[0].split("\t");
    cells[0] = name + suffix;
    replay(`deferred-${name}${suffix}`, text + cells.join("\t") + "\n");
  }
}
replay("missing-function", rows.filter(row => !row.startsWith("Complex.add\t")).join("\n") + "\n");
replay("error-reason", text.replace("must be positive", "must be negative"));
replay("empty", "");
replay("bad-input", text.replace("3ff0000000000000", "3ff0000000000001"));
const queue = [...jobs];
await Promise.all(Array.from({ length: 16 }, async () => {
  for (let job = queue.shift(); job; job = queue.shift()) await job();
}));
assert.ok(performance.now() - started < 60000, "Replay tests must finish under one minute");
console.log(`Replay tests passed: ${rows.length} reference rows; every removed, duplicate and altered row rejected (${Math.round(performance.now() - started)} ms)`);
