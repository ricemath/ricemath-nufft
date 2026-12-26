# Excel add-in

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#vb)

The Excel add-in gives the functions of the library as custom functions in the namespace `NUFFT`. It uses Office.js. The add-in runs the same wasm module as the JavaScript wrapper in `wasm/js/`. No Excel is necessary to test it.

## Status

Nothing is published. The add-in is not in AppSource and not in npm. The XLL chain (the native add-in for desktop Excel) follows in the next rows.

## Functions

All functions use double precision only. Angles and point positions are in radians. A range gives rows of cells. A function that returns more than one value fills a block of cells (a dynamic array). `eps` is the relative tolerance, a number above 0. `sign` is -1 or 1. `std_dev` is one cell, or two cells (real part and imaginary part). `out` and `count` are whole numbers from 0 through 4294967295.

| Excel name | Arguments | Rust function |
|---|---|---|
| `NUFFT.POLAR` | value, variance | `polar` |
| `NUFFT.NUDFT1_DIRECT` | points, strengths, sign, out | `nudft1_direct` |
| `NUFFT.NUDFT1_DIRECT_U` | points, strengths, std_dev, sign, out | `nudft1_direct_u` |
| `NUFFT.NUFFT_SCRATCH_LEN` | n, eps | `nufft_scratch_len` |
| `NUFFT.NUFFT1` | points, strengths, sign, eps, out | `nufft1` |
| `NUFFT.NUFFT2` | points, modes, sign, eps | `nufft2` |
| `NUFFT.NUDFT2_DIRECT` | points, modes, sign | `nudft2_direct` |
| `NUFFT.NUFFT1_u` | points, strengths, std_dev, sign, eps, out, point_std_dev | `nufft1_u` |
| `NUFFT.NUFFT2_u` | points, modes, std_dev, sign, eps, point_std_dev | `nufft2_u` |
| `NUFFT.NUFFT_GRID_SCRATCH_LEN` | shape, eps | `nufft_grid_scratch_len` |
| `NUFFT.NUFFT1_2D` | points, strengths, shape, sign, eps | `nufft1_2d` |
| `NUFFT.NUFFT1_2D_u` | points, strengths, shape, std_dev, sign, eps, point_std_dev | `nufft1_2d_u` |
| `NUFFT.NUFFT2_2D` | points, modes, shape, sign, eps | `nufft2_2d` |
| `NUFFT.NUFFT2_2D_u` | points, modes, shape, std_dev, sign, eps, point_std_dev | `nufft2_2d_u` |
| `NUFFT.NUFFT1_3D` | points, strengths, shape, sign, eps | `nufft1_3d` |
| `NUFFT.NUFFT1_3D_u` | points, strengths, shape, std_dev, sign, eps, point_std_dev | `nufft1_3d_u` |
| `NUFFT.NUFFT2_3D` | points, modes, shape, sign, eps | `nufft2_3d` |
| `NUFFT.NUFFT2_3D_u` | points, modes, shape, std_dev, sign, eps, point_std_dev | `nufft2_3d_u` |
| `NUFFT.NUFFT1_BATCH` | points, strengths, modes_n, count, sign, eps | `nufft1_batch` |
| `NUFFT.NUFFT1_BATCH_u` | points, strengths, std_dev, modes_n, count, sign, eps | `nufft1_batch_u` |
| `NUFFT.NUFFT2_BATCH` | points, modes, count, sign, eps | `nufft2_batch` |
| `NUFFT.NUFFT2_BATCH_u` | points, modes, std_dev, count, sign, eps | `nufft2_batch_u` |
| `NUFFT.NUFFT3_SCRATCH_LEN` | points, targets, dimension, eps | `nufft3_scratch_len` |
| `NUFFT.NUFFT3` | points, strengths, targets, dimension, sign, eps | `nufft3` |
| `NUFFT.NUFFT3_u` | points, strengths, targets, std_dev, dimension, sign, eps, point_std_dev | `nufft3_u` |

Argument units and ranges:

| Argument | Unit | Range |
|---|---|---|
| points, targets | radians | one column, or one row per point for 2 or 3 dimensions |
| strengths, modes, value | same unit as your data | one row per item: real part, imaginary part |
| variance | square of the unit of the value | one row: variance of the real part, variance of the imaginary part, covariance |
| std_dev, point_std_dev | unit of the data, radians for points | one cell, or one value per component |
| shape | number of modes | one row, one whole number for each axis |
| dimension | none | 1, 2 or 3 |

The result of a function with variance has five columns: real part, imaginary part, variance of the real part, variance of the imaginary part and covariance. A scratch length is digit text when it is above 2^53.

## Errors

A custom function raises an Excel error with a message. Excel shows the message when you hold the pointer over the cell.

| Excel error | Cause |
|---|---|
| `#NUM!` | The input is not valid, for example `sign` is not -1 or 1, or no value exists. |
| `#VALUE!` | Another error of the library, for example a length that does not match. |

The message names the argument and the reason, for example `sign: must be -1 or 1`.

## How it works

- One shared runtime page (`functions.html`) loads the wasm module one time. It calls `setEngine` and associates every function with its name.
- The file `excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts`. The gate checks that it is up to date.
- The mathematics is in the Rust bits of the wasm module. The TypeScript code only changes the form of the arguments and the errors.

## Build and sideload

These steps are owner steps. The gate does not run them. The URLs in the manifest are placeholders.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, use Insert > Add-ins > Upload My Add-in and choose the manifest.
4. The online `office-addin-manifest validate` is an owner check. The gate does not run it.

## Lint and tests

The gate runs these Excel steps: the check of `functions.json`, `tsc --strict --noEmit`, eslint with typescript-eslint strict, `prettier --check`, the manifest check, the Node tests in `excel/tests/` and the add-in build.

Install the host tools one time:

```
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

A lint exception needs a rule and a reason on the same line:

```
// eslint-disable-next-line @typescript-eslint/no-explicit-any -- the reason
```

The Node tests need no Excel. Set `RICEMATH_NUFFT_WASM` to the wasm file and run `node --experimental-strip-types --test excel/tests/*.test.ts`.

## Example

The example loads the wasm module from its first argument and shows what a user sees in the cells. The output below is checked by `excel/tests/docs.test.ts`.

<!-- expected output of excel/examples/example.ts -->

```text
=NUFFT.POLAR({3,4},{0.01,0.01,0})        5.00000000000  0.100000000000  0.927295218002  0.0200000000000
=NUFFT.NUDFT1_DIRECT(A1:A2,B1:C2,1,3)    1.87758256189  -0.479425538604  2.00000000000  0.00000000000  1.87758256189  0.479425538604
=NUFFT.NUFFT1(A1:A2,B1:C2,1,1E-9,3)      1.87758256189  -0.479425538604  2.00000000000  0.00000000000  1.87758256189  0.479425538604
=NUFFT.NUFFT_SCRATCH_LEN(1000,1E-6)      2048.00000000
=NUFFT.NUFFT1(A1:A2,B1:C2,2,1E-9,3)      #NUM! sign: must be -1 or 1
=NUFFT.NUFFT1(A1:A2,B1:C1,1,1E-9,3)      #VALUE! strengths: length 1, expected 2
```

The source:

```ts
import { readFile } from "node:fs/promises";
import { createNufft } from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import type { Range } from "../src/functions.ts";
import { nudft1Direct, nufft1, nufftScratchLen, polar } from "../src/functions.ts";

type Cell = number | string;

/** Show a cell the way a sheet does: 12 significant digits, or the error and its message. */
function show(run: () => Range | Cell): string {
  try {
    const result = run();
    const cells = typeof result === "object" ? result.flat() : [result];
    const text = cells.map((cell) => (typeof cell === "number" ? cell.toPrecision(12) : cell));
    return text.join("  ");
  } catch (error) {
    return error instanceof Error ? error.message : String(error);
  }
}

const path = process.argv[2];
if (path === undefined) {
  throw new Error("usage: example.ts <path of the wasm file>");
}
setEngine({ f64: await createNufft(await readFile(path)) });

const points: Range = [[0], [0.5]];
const ones: Range = [
  [1, 0],
  [1, 0],
];

const rows: [string, () => Range | Cell][] = [
  ["=NUFFT.POLAR({3,4},{0.01,0.01,0})", () => polar([[3, 4]], [[0.01, 0.01, 0]])],
  ["=NUFFT.NUDFT1_DIRECT(A1:A2,B1:C2,1,3)", () => nudft1Direct(points, ones, 1, 3)],
  ["=NUFFT.NUFFT1(A1:A2,B1:C2,1,1E-9,3)", () => nufft1(points, ones, 1, 1e-9, 3)],
  ["=NUFFT.NUFFT_SCRATCH_LEN(1000,1E-6)", () => nufftScratchLen(1000, 1e-6)],
  ["=NUFFT.NUFFT1(A1:A2,B1:C2,2,1E-9,3)", () => nufft1(points, ones, 2, 1e-9, 3)],
  ["=NUFFT.NUFFT1(A1:A2,B1:C1,1,1E-9,3)", () => nufft1(points, [[1, 0]], 1, 1e-9, 3)],
];

for (const [formula, run] of rows) {
  console.log(`${formula.padEnd(40)} ${show(run)}`);
}
```

https://justanyone.com



## Coverage

The add-in has no `_f32` form: a cell number is a 64-bit double. See `docs/language-coverage.md`.

## Release notes

There is no release yet. See [CHANGELOG.md](https://github.com/ricemath/ricemath-nufft/blob/main/CHANGELOG.md) for the changes of the library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
