import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { readFile } from "node:fs/promises";
import { describe, it } from "node:test";
import { promisify } from "node:util";

const run = promisify(execFile);
const MARKER = "<!-- expected output of excel/examples/example.ts -->";

/** The first fenced block with this language after the start index. */
function block(text: string, language: string, from: number): string {
  const open = "```" + language + "\n";
  const start = text.indexOf(open, from);
  assert.ok(start >= 0, `no ${language} block after index ${String(from)}`);
  const end = text.indexOf("\n```", start + open.length);
  assert.ok(end >= 0, `the ${language} block is not closed`);
  return text.slice(start + open.length, end + 1);
}

async function example(): Promise<string> {
  const wasm = process.env.RICEMATH_NUFFT_WASM;
  assert.ok(wasm !== undefined && wasm !== "", "RICEMATH_NUFFT_WASM is not set");
  const { stdout } = await run(process.execPath, [
    "--experimental-strip-types",
    "excel/examples/example.ts",
    wasm,
  ]);
  return stdout;
}

await describe("docs/excel.md", async (): Promise<void> => {
  const doc = await readFile("docs/excel.md", "utf8");

  await it("the output block equals the example output", async (): Promise<void> => {
    const marker = doc.indexOf(MARKER);
    assert.ok(marker >= 0, "the marker line is missing");
    const expected = block(doc, "text", marker).split("\n");
    const actual = (await example()).split("\n");
    assert.ok(expected.length > 5, "the output block has too few lines");
    const count = Math.max(expected.length, actual.length);
    for (let i = 0; i < count; i += 1) {
      assert.equal(
        expected[i],
        actual[i],
        `docs/excel.md output line ${String(i + 1)} differs from the example`,
      );
    }
  });

  await it("the ts block equals the source of the example", async (): Promise<void> => {
    const source = await readFile("excel/examples/example.ts", "utf8");
    assert.equal(block(doc, "ts", 0), source);
  });

  await it("names every id of functions.json", async (): Promise<void> => {
    const json: unknown = JSON.parse(await readFile("excel/generated/functions.json", "utf8"));
    assert.ok(typeof json === "object" && json !== null && "functions" in json);
    assert.ok(Array.isArray(json.functions));
    assert.ok(json.functions.length > 0);
    for (const entry of json.functions as { id: string }[]) {
      assert.ok(doc.includes(`\`NUFFT.${entry.id}\``), `docs/excel.md does not name ${entry.id}`);
    }
  });

  await it("has the sections and no TODO", (): void => {
    for (const title of [
      "Status",
      "Functions",
      "Errors",
      "How it works",
      "Build and sideload",
      "Lint and tests",
      "Example",
    ]) {
      assert.ok(doc.includes(`\n## ${title}\n`), `section ${title} is missing`);
    }
    assert.ok(doc.includes("owner steps"));
    assert.ok(!doc.includes("TODO"));
  });
});
