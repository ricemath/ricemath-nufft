// Given a fresh Rust table, exercise the native replay and each damaged-table class.
import assert from "node:assert/strict";
import { readFileSync, writeFileSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";

const binary = resolve(process.argv[2] ?? "target/blood/check");
const text = readFileSync(process.argv[3] ?? "target/blood/table.tsv", "utf8");
const rows = text.trimEnd().split("\n");
const dir = mkdtempSync(join(tmpdir(), "blood-replay-"));
function replay(name, data, valid = false) {
  const path = join(dir, `${name}.tsv`);
  writeFileSync(path, data);
  const result = spawnSync(binary, [path], { encoding: "utf8", timeout: 10000 });
  assert.equal(result.error, undefined);
  if (valid) {
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.equal(result.stdout.trim(), `Compared ${rows.length} lines`);
  } else {
    assert.notEqual(result.status, 0, name);
    assert.match((result.stdout + result.stderr).trim().split("\n").at(-1),
      /^ERROR: the Blood functions and the table/, name);
  }
}
replay("reference", text, true);
for (let i = 0; i < rows.length; i += 1) {
  replay(`removed-${i}`, rows.filter((_, n) => n !== i).join("\n") + "\n");
  replay(`duplicate-${i}`, text + rows[i] + "\n");
  const cells = rows[i].split("\t");
  const last = cells.at(-1);
  cells[cells.length - 1] = last.slice(0, -1) + (last.endsWith("0") ? "1" : "0");
  replay(`bit-${i}`, rows.map((row, n) => n === i ? cells.join("\t") : row).join("\n") + "\n");
}
replay("unknown", text.replace("Complex.zero", "Unknown.zero"));
replay("missing-function", rows.filter(row => !row.startsWith("Complex.add\t")).join("\n") + "\n");
replay("error-reason", text.replace("must be positive", "must be negative"));
replay("empty", "");
replay("bad-input", text.replace("3ff0000000000000", "3ff0000000000001"));
console.log(`Replay tests passed: ${rows.length} reference rows; every removed, duplicate and altered row rejected`);
