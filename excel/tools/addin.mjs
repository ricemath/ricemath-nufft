// Build tools of the Excel add-in. Standard library only.
// Commands: functions-json [--check], check-manifest, build <out>.
import { execFileSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const WASM_SOURCE = "wasm/js/nufft.wasm";
const URL_PREFIX = "https://localhost:3000/";
const NAMESPACE = "NUFFT";

/** The files that `build` always writes, relative to the output folder. */
const BUILD_FILES = [
  "excel/src/functions.html",
  "excel/src/register.js",
  "excel/generated/functions.json",
  "excel/manifest.xml",
];

function fail(message) {
  process.stderr.write("addin: " + message + "\n");
  process.exit(1);
}

function option(args, name, fallback) {
  const at = args.indexOf(name);
  if (at < 0) return fallback;
  const value = args[at + 1];
  if (value === undefined) fail(name + " needs a value");
  return resolve(value);
}

function paramType(tsType) {
  const type = tsType.trim();
  if (type === "Range") return { type: "number", dimensionality: "matrix" };
  if (type === "number") return { type: "number", dimensionality: "scalar" };
  if (type === "string") return { type: "string", dimensionality: "scalar" };
  if (type === "boolean") return { type: "boolean", dimensionality: "scalar" };
  return { type: "any", dimensionality: "scalar" };
}

function resultType(tsType) {
  const type = tsType.trim();
  if (type === "number[][]") return { type: "number", dimensionality: "matrix" };
  if (type === "number") return { type: "number", dimensionality: "scalar" };
  return { type: "any", dimensionality: "scalar" };
}

function splitParams(text) {
  const parts = [];
  let depth = 0;
  let current = "";
  for (const ch of text) {
    if ("<([{".includes(ch)) depth += 1;
    if (">)]}".includes(ch)) depth -= 1;
    if (ch === "," && depth === 0) {
      parts.push(current);
      current = "";
    } else {
      current += ch;
    }
  }
  if (current.trim() !== "") parts.push(current);
  return parts.map((p) => p.trim());
}

/** Parse the `@customfunction` blocks of one source text. */
function parseSource(text, label) {
  const found = [];
  const blocks =
    /\/\*\*((?:(?!\*\/)[\s\S])*)\*\/\s*export function (\w+)\(([\s\S]*?)\)\s*:\s*([^{]+?)\s*\{/g;
  for (const match of text.matchAll(blocks)) {
    const [, body, , signature, returns] = match;
    const lines = body.split("\n").map((l) => l.replace(/^\s*\*\s?/, "").trim());
    const tagged = lines.find((l) => l.startsWith("@customfunction"));
    if (tagged === undefined) continue;
    const id = tagged.slice("@customfunction".length).trim();
    if (id === "") fail(label + ": a @customfunction tag has no name");
    const description = [];
    const tags = [];
    for (const line of lines) {
      if (line.startsWith("@")) tags.push(line);
      else if (tags.length > 0 && line !== "") tags[tags.length - 1] += " " + line;
      else if (line !== "") description.push(line);
    }
    if (description.length === 0) fail("function " + id + ": the block has no description");
    const sig = splitParams(signature);
    const docs = tags.filter((t) => t.startsWith("@param"));
    if (docs.length !== sig.length) {
      fail(
        "function " + id + ": " + docs.length + " @param tags but " + sig.length + " arguments",
      );
    }
    const parameters = docs.map((doc, i) => {
      const parts = /^@param\s+(\w+)\s*(.*)$/.exec(doc);
      if (parts === null || parts[2] === "") {
        fail("function " + id + ": a @param tag has no text (" + doc + ")");
      }
      const [, name, paramText] = parts;
      const declared = /^\w+(\?)?\s*:\s*(.+)$/.exec(sig[i] ?? "");
      if (declared === null) fail("function " + id + ": cannot read argument " + (i + 1));
      const param = { name, description: paramText, ...paramType(declared[2]) };
      if (declared[1] === "?" || paramText.startsWith("Optional.")) param.optional = true;
      return param;
    });
    const returned = tags.find((t) => t.startsWith("@returns"));
    const result = resultType(returns);
    if (returned !== undefined) {
      result.description = returned.slice("@returns".length).trim();
    }
    found.push({ id, name: id, description: description.join(" "), parameters, result });
  }
  return found;
}

function collect(srcDir) {
  const files = readdirSync(srcDir)
    .filter((f) => f.endsWith(".ts"))
    .sort();
  const all = [];
  for (const file of files) {
    all.push(...parseSource(readFileSync(join(srcDir, file), "utf8"), file));
  }
  const seen = new Set();
  for (const entry of all) {
    if (seen.has(entry.id)) fail("function " + entry.id + " is declared twice");
    seen.add(entry.id);
  }
  return all;
}

function functionsJson(args) {
  const srcDir = option(args, "--src", join(ROOT, "excel/src"));
  const file = option(args, "--file", join(ROOT, "excel/generated/functions.json"));
  const functions = collect(srcDir);
  const text = JSON.stringify({ functions }, null, 2) + "\n";
  if (!args.includes("--check")) {
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, text);
    return;
  }
  if (!existsSync(file)) fail(file + " does not exist: run functions-json");
  const have = readFileSync(file, "utf8");
  if (have === text) return;
  let stored = [];
  try {
    stored = JSON.parse(have).functions ?? [];
  } catch {
    // The text differs below; the name stays unknown.
  }
  const name = functions.find(
    (f) => JSON.stringify(f) !== JSON.stringify(stored.find((s) => s.id === f.id)),
  );
  const want = text.split("\n");
  const got = have.split("\n");
  let line = 0;
  while (want[line] === got[line]) line += 1;
  fail(
    "functions.json is stale for function " +
      (name === undefined ? "(none)" : name.id) +
      "; line " +
      (line + 1) +
      ": expected " +
      JSON.stringify(want[line]) +
      ", found " +
      JSON.stringify(got[line]),
  );
}

function wellFormed(xml) {
  const stack = [];
  const body = xml.replace(/<\?[\s\S]*?\?>/g, "").replace(/<!--[\s\S]*?-->/g, "");
  for (const [, close, name, , self] of body.matchAll(/<(\/?)([\w:]+)([^<>]*?)(\/?)>/g)) {
    if (self === "/") continue;
    if (close === "") stack.push(name);
    else if (stack.pop() !== name) fail("manifest: unexpected closing tag </" + name + ">");
  }
  if (stack.length > 0) fail("manifest: tag <" + stack.at(-1) + "> is not closed");
}

function checkManifest(args) {
  const file = option(args, "--manifest", join(ROOT, "excel/manifest.xml"));
  const xml = readFileSync(file, "utf8");
  wellFormed(xml);
  const id = /<Id>([^<]*)<\/Id>/.exec(xml)?.[1] ?? "";
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id)) {
    fail('manifest: Id "' + id + '" is not a GUID');
  }
  const version = /<Version>([^<]*)<\/Version>/.exec(xml)?.[1];
  const pkg = JSON.parse(readFileSync(join(ROOT, "excel/package.json"), "utf8"));
  if (version !== pkg.version + ".0") {
    fail('manifest: Version "' + version + '" must be "' + pkg.version + '.0"');
  }
  const ns = /<Namespace resid="([^"]+)"/.exec(xml)?.[1];
  const nsValue =
    ns === undefined
      ? undefined
      : new RegExp('<bt:String id="' + ns + '" DefaultValue="([^"]*)"').exec(xml)?.[1];
  if (nsValue !== NAMESPACE) {
    fail('manifest: namespace is "' + nsValue + '", it must be "' + NAMESPACE + '"');
  }
  const known = new Set(BUILD_FILES);
  for (const [, url] of xml.matchAll(/<(?:bt:Url|SourceLocation)\b[^>]*DefaultValue="([^"]*)"/g)) {
    if (!url.startsWith(URL_PREFIX)) fail("manifest: URL " + url + " is not under " + URL_PREFIX);
    if (!known.has(url.slice(URL_PREFIX.length))) {
      fail("manifest: URL " + url + " is not a file that the build writes");
    }
  }
}

function run(command, args) {
  try {
    execFileSync(command, args, { stdio: "inherit", cwd: ROOT });
  } catch {
    fail(command + " failed");
  }
}

function build(args) {
  const outArg = args.find((a) => !a.startsWith("--"));
  if (outArg === undefined) fail("build needs an output folder");
  const out = resolve(outArg);
  run("tsc", [
    "-p",
    "excel/tsconfig.json",
    "--noEmit",
    "false",
    "--outDir",
    out,
    "--rootDir",
    ROOT,
  ]);
  const put = (from, to) => {
    mkdirSync(dirname(join(out, to)), { recursive: true });
    copyFileSync(join(ROOT, from), join(out, to));
  };
  put("wasm/js/index.js", "wasm/js/index.js");
  put("wasm/js/package.json", "wasm/js/package.json");
  put("excel/package.json", "excel/package.json");
  if (existsSync(join(ROOT, WASM_SOURCE))) {
    put(WASM_SOURCE, "excel/src/nufft.wasm");
  } else {
    process.stdout.write("addin: " + WASM_SOURCE + " is not built; the module is not copied\n");
  }
  put("excel/src/functions.html", "excel/src/functions.html");
  functionsJson(["--file", join(out, "excel/generated/functions.json")]);
  put("excel/manifest.xml", "excel/manifest.xml");
  for (const file of BUILD_FILES) {
    if (!existsSync(join(out, file))) fail("the build did not write " + file);
  }
}

const [command, ...rest] = process.argv.slice(2);
if (command === "functions-json") functionsJson(rest);
else if (command === "check-manifest") checkManifest(rest);
else if (command === "build") build(rest);
else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
