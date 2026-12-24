import { createRequire } from "node:module";
import { homedir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const tools = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(join(tools, "package.json"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const here = fileURLToPath(new URL(".", import.meta.url));

/** One program over the sources and the tests, with the Node types from the tools prefix. */
const program = ts.createProgram({
  rootNames: [
    join(here, "src/engine.ts"),
    join(here, "src/functions.ts"),
    join(here, "src/register.ts"),
    join(here, "tests/addin.test.ts"),
    join(here, "tests/dispatch.test.ts"),
    join(here, "tests/docs.test.ts"),
    join(here, "tests/replay.test.ts"),
    join(here, "tests/lib/fixtures.ts"),
  ],
  options: {
    strict: true,
    noEmit: true,
    allowImportingTsExtensions: true,
    target: ts.ScriptTarget.ES2022,
    module: ts.ModuleKind.NodeNext,
    moduleResolution: ts.ModuleResolutionKind.NodeNext,
    allowJs: true,
    skipLibCheck: true,
    types: ["node"],
    typeRoots: [join(tools, "node_modules/@types")],
    noUncheckedIndexedAccess: true,
  },
});

export default tseslint.config(
  { files: ["src/**/*.ts", "tests/**/*.ts"] },
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    languageOptions: {
      parserOptions: {
        programs: [program],
        tsconfigRootDir: here,
      },
    },
    rules: {
      "no-warning-comments": "error",
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
