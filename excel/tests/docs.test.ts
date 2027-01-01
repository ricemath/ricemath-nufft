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
      "Functions",
      "Errors",
      "How it works",
      "Install",
      "Technical notes",
      "Example",
    ]) {
      assert.ok(doc.includes(`\n## ${title}\n`), `section ${title} is missing`);
    }
    assert.ok(doc.includes("by hand on your computer"));
    assert.ok(!doc.includes("TODO"));
  });
});

await describe("C header names in Excel", async (): Promise<void> => {
  await it("Given shared dimension functions, When coverage is read, Then all eleven names map to them", async (): Promise<void> => {
    const coverage = await readFile("docs/language-coverage.md", "utf8");
    const mappings: Record<string, string> = {
      grid_scratch_len_2d: "NUFFT.NUFFT_GRID_SCRATCH_LEN",
      grid_scratch_len_3d: "NUFFT.NUFFT_GRID_SCRATCH_LEN",
      nufft3_1d: "NUFFT.NUFFT3",
      nufft3_1d_u: "NUFFT.NUFFT3_u",
      nufft3_2d: "NUFFT.NUFFT3",
      nufft3_2d_u: "NUFFT.NUFFT3_u",
      nufft3_3d: "NUFFT.NUFFT3",
      nufft3_3d_u: "NUFFT.NUFFT3_u",
      nufft3_scratch_len_1d: "NUFFT.NUFFT3_SCRATCH_LEN",
      nufft3_scratch_len_2d: "NUFFT.NUFFT3_SCRATCH_LEN",
      nufft3_scratch_len_3d: "NUFFT.NUFFT3_SCRATCH_LEN",
    };
    for (const [name, excelName] of Object.entries(mappings)) {
      assert.ok(coverage.includes(`| excel | ${name} | the name is ${excelName} |`), name);
    }
  });
});

await describe("excel/README.md", async (): Promise<void> => {
  await it("Given the Excel page, When read, Then it keeps the user page metadata", async (): Promise<void> => {
    const doc = await readFile("excel/README.md", "utf8");
    for (const part of [
      "<!-- user-page -->",
      "**Languages:**",
      "justanyone.com",
      "LICENSE-MIT",
      "LICENSE-APACHE",
      "\n## Release notes\n",
    ]) {
      assert.ok(doc.includes(part), `excel/README.md is missing ${part}`);
    }
    assert.ok(doc.trimEnd().endsWith("<!-- user-page -->"));
  });
});
