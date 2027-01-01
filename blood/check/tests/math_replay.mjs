// Given a locked-source table, prove deterministic replay and reject damaged rows.
import assert from "node:assert/strict";
import { readFileSync, writeFileSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";

const started = performance.now();
const binary = resolve("target/blood/math-check");
const text = readFileSync("target/blood/math.tsv", "utf8");
assert.equal(text, readFileSync("target/blood/math-again.tsv", "utf8"));
const names = ["k_cos", "k_cosf", "k_sin", "k_sinf", "rem_pio2", "rem_pio2f", "rem_pio2_large", "atan", "atanf", "exp", "expf", "hypot", "hypotf", "log", "logf", "cos", "cosf", "sincos", "sincosf"];
const rows = text.trimEnd().split("\n");
const counts = new Map();
const keys = new Set();
for (const row of rows) {
  const [name, id, input, output, extra] = row.split("\t");
  assert.equal(extra, undefined);
  assert.ok(names.includes(name));
  assert.match(id, /^(0|[1-9][0-9]*)$/);
  assert.ok(input.length && output.length);
  const key = `${name}\t${id}`;
  assert.ok(!keys.has(key));
  keys.add(key);
  counts.set(name, (counts.get(name) ?? 0) + 1);
}
for (const name of names) assert.ok(counts.get(name) >= 2000, name);
const temp = mkdtempSync(join(tmpdir(), "blood-math-replay-"));
// Damage cases use a subset of 2100 rows of each function, so that each run is short.
const taken = new Map();
const subset = rows.filter(row => {
  const name = row.split("\t")[0];
  taken.set(name, (taken.get(name) ?? 0) + 1);
  return taken.get(name) <= 2100;
});
const inventoryPath = join(temp, "inventory.tsv");
writeFileSync(inventoryPath, subset.join("\n") + "\n");
function run(label, data, pass, full = false) {
  const path = join(temp, `${label}.tsv`);
  writeFileSync(path, data);
  const result = spawnSync(binary, [path, full ? resolve("target/blood/math-again.tsv") : inventoryPath], { encoding: "utf8", timeout: 10000 });
  assert.equal(result.error, undefined);
  assert.equal(result.status === 0, pass, `${label}: ${result.stdout}${result.stderr}`);
  if (pass) assert.match(result.stdout, /^Math replay: \d+ rows bit equal\n$/);
}
run("reference", text, true, true);
run("subset", subset.join("\n") + "\n", true);
const all = [...rows];
rows.length = 0;
rows.push(...subset);
for (const name of names) {
  const index = rows.findIndex(row => row.startsWith(`${name}\t`));
  const components = rows[index].split("\t")[3].split(",");
  for (let component = 0; component < components.length; component += 1) {
    const cells = rows[index].split("\t");
    const changed = [...components];
    const result = changed[component];
    changed[component] = name.startsWith("rem_") && component === 0 ? String(Number(result) + 1) : result.slice(0, -1) + (Number.parseInt(result.at(-1), 16) ^ 1).toString(16);
    cells[3] = changed.join(",");
    run(`changed-${name}-${component}`, rows.map((row, i) => i === index ? cells.join("\t") : row).join("\n") + "\n", false);
  }
  run(`single-removed-${name}`, rows.filter((_, i) => i !== index).join("\n") + "\n", false);
  const changed = rows[index].split("\t");
  changed[2] = (BigInt("0x" + changed[2].split(",")[0]) ^ 1n).toString(16).padStart(16, "0") + (changed[2].includes(",") ? "," + changed[2].split(",").slice(1).join(",") : "");
  run(`input-${name}`, rows.map((row, i) => i === index ? changed.join("\t") : row).join("\n") + "\n", false);
  run(`removed-${name}`, rows.filter(row => !row.startsWith(`${name}\t`)).join("\n") + "\n", false);
}
run("duplicate", rows.join("\n") + "\n" + rows[0] + "\n", false);
run("empty", "", false);
run("malformed", rows.join("\n") + "\n" + "bad\trow\n", false);
run("unknown", rows.join("\n").replace("k_cos\t", "unknown\t") + "\n", false);
assert.ok(performance.now() - started < 60000);
console.log(`Math replay tests: ${all.length} exact rows, deterministic, damage rejected (${Math.round(performance.now() - started)} ms)`);
