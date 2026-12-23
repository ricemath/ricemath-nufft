import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, it } from "node:test";

const TOOL = "excel/tools/addin.mjs";
const MANIFEST = readFileSync("excel/manifest.xml", "utf8");
const SOURCE = readFileSync("excel/src/functions.ts", "utf8");

function tool(...args: string[]): { status: number | null; stderr: string } {
  const run = spawnSync("node", [TOOL, ...args], { encoding: "utf8" });
  return { status: run.status, stderr: run.stderr };
}

function scratch(name: string, text: string): string {
  const path = join(mkdtempSync(join(tmpdir(), "addin-")), name);
  writeFileSync(path, text);
  return path;
}

/** Run `functions-json --check` over a changed copy of `functions.ts`. */
function checkChanged(changed: string): { status: number | null; stderr: string } {
  assert.notEqual(changed, SOURCE);
  const file = scratch("functions.ts", changed);
  return tool("functions-json", "--check", "--src", join(file, ".."));
}

describe("functions.json", () => {
  it("is current and holds 25 functions", () => {
    assert.equal(tool("functions-json", "--check").status, 0);
    const parsed = JSON.parse(readFileSync("excel/generated/functions.json", "utf8")) as {
      functions: unknown[];
    };
    assert.equal(parsed.functions.length, 25);
  });

  it("fails and names the function when one @param text changes", () => {
    const run = checkChanged(
      SOURCE.replace("@param value The complex", "@param value A changed text, the complex"),
    );
    assert.notEqual(run.status, 0);
    assert.match(run.stderr, /POLAR/);
  });

  it("fails and names the function when a @param has no text", () => {
    const run = checkChanged(SOURCE.replace(/@param value .*\n/, "@param value\n"));
    assert.notEqual(run.status, 0);
    assert.match(run.stderr, /POLAR/);
  });
});

describe("manifest", () => {
  it("passes the check", () => {
    assert.equal(tool("check-manifest").status, 0);
  });

  it("fails with a wrong namespace", () => {
    const bad = MANIFEST.replace(
      'id="Functions.Namespace" DefaultValue="NUFFT"',
      'id="Functions.Namespace" DefaultValue="OTHER"',
    );
    const run = tool("check-manifest", "--manifest", scratch("m.xml", bad));
    assert.notEqual(run.status, 0);
    assert.match(run.stderr, /namespace/);
  });

  it("fails with a resource that the build does not write", () => {
    const bad = MANIFEST.replace("excel/src/register.js", "excel/src/missing.js");
    const run = tool("check-manifest", "--manifest", scratch("m.xml", bad));
    assert.notEqual(run.status, 0);
    assert.match(run.stderr, /missing\.js/);
  });
});

describe("register.ts", () => {
  it("maps every id of functions.json and no other", () => {
    const parsed = JSON.parse(readFileSync("excel/generated/functions.json", "utf8")) as {
      functions: { id: string }[];
    };
    const ids = parsed.functions.map((f) => f.id).sort();
    const text = readFileSync("excel/src/register.ts", "utf8");
    const block = /FUNCTION_MAP[^{]*\{([^}]*)\}/.exec(text)?.[1] ?? "";
    const mapped = [...block.matchAll(/^\s+"?(\w+)"?:/gm)].map((m) => m[1] ?? "").sort();
    assert.deepEqual(mapped, ids);
  });
});
