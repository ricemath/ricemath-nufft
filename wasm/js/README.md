# @ricemath/nufft

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-nufft/blob/main/blood/README.md)

Non-uniform Fourier transforms for web pages and Node. The package uses the Rust
library through WebAssembly. It has no wasm-bindgen or runtime dependency.
It supports f64 and f32, types 1, 2 and 3, and one to three dimensions.

## Build and install

Install the package with `npm install @ricemath/nufft`. If the registry does not have this version, build it from the source. From the repository root, run:

```sh
cargo build --offline --release -p ricemath-nufft-wasm --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/ricemath_nufft_wasm.wasm wasm/js/nufft.wasm
npm install ./wasm/js
```

The Rust wasm target must be installed first. The package version matches Cargo.
The licences are MIT OR Apache-2.0. Both licence texts are in this package.

## Example

```js
import { readFile } from 'node:fs/promises';
import { createNufft } from '@ricemath/nufft';
const api = await createNufft(await readFile('node_modules/@ricemath/nufft/nufft.wasm'));
const values = api.nudft1Direct([0], [2, 1], 3, { sign: 1 });
console.log(Array.from(values).join(', '));
```

Output:

```text
2, 1, 2, 1, 2, 1
```

In a browser, pass `await (await fetch(wasmUrl)).arrayBuffer()` to `createNufft`.
You can also pass a compiled `WebAssembly.Module`. A transform call is synchronous.
Each instance has its own memory. Call buffers return to the wasm allocator after
every call, including a failed call. Wasm memory pages remain available for reuse.

## Values and options

Inputs are `number[]` or numeric typed arrays. Coordinates are flat, with one,
two or three numbers per point. Complex values are interleaved `[re, im, ...]`.
Results are new Float64Array objects. Set `precision: 32` for Float32Array results
and the Rust f32 functions. Coordinates are in radians. There is no normalization.
Modes rise from `-floor(n/2)`. In a grid the last axis varies fastest.

Options are `sign: -1 | 1` (default -1), `eps` (default 1e-6), `precision: 32 | 64`
(default 64), `count` (default 1) and `modeOrder: 'rising' | 'fft'` (default rising).
Only batches and plans use `modeOrder`. Counts and lengths must fit wasm32:
integers from 0 through 4294967295. Scratch lengths return `bigint`.

## Number types

The plain names take JavaScript numbers and keep their current results.
Names that end in `F32` round each real input with `Math.fround` and use the
Rust single precision path. Transform results hold single precision numbers in
`Float32Array`. Scratch counts from these forms are single precision numbers.
The default `eps` for these forms is 1e-5, the Rust single precision limit.
Inputs that become infinite after rounding cause an error.

Names that end in `Ratio` accept `bigint` integers and `{ num, den }` ratios.
Each part must be a signed 64-bit bigint. Mix both forms in the same input array.
A zero denominator causes an error. An integer that cannot convert to a number
without loss also causes an error. For example, `2n ** 53n + 1n` is rejected.
Real options (`eps`, `stdDev`, `pointStdDev`) use the same input types.
Counts, dimensions, shapes, signs and mode order keep their current types.

Transform ratio forms give rounded numbers in `Float64Array`, or the existing
uncertainty result object. `nufftScratchLenRatio` gives the exact integer result
as `{ num, den }`, with bigint parts and a denominator of `1n`.

```js
Array.from(api.nudft1Direct([0], [2, 1], 1)); // [2, 1]
Array.from(api.nudft1DirectF32([0], [2, 1], 1)); // [2, 1]
Array.from(api.nudft1DirectRatio([0n], [2n, 1n], 1)); // [2, 1]
Array.from(api.nudft1DirectRatio([0n], [{ num: 3n, den: 2n }, 0n], 1)); // [1.5, 0]
api.nufftScratchLenRatio(16, { eps: { num: 1n, den: 1000000000n } }); // { num: 32n, den: 1n }
```

The flat-array bridge carries these forms with the same library buffers as the
plain calls. It adds no allocation in the Rust library. The registry in
`docs/number-forms.tsv` sets which forms exist. A `-` means no such form.
`nufftGridScratchLen`, `nufft3ScratchLen` and `nufft3` have no ratio or integer
form: the Rust ratio generator cannot keep their dimension parameter.
`polar` has no ratio or integer form: its inputs are a complex value and a
covariance structure. Each of these functions has an `F32` form.
The stateful `plan1`, `setPoints`, `execute1` and `execute2` methods have no
separate number forms in the registry. Use the batch forms for those calls.
Uncertainty stays in the optional arguments of each supported form.

Conversion errors in the new forms are `RangeError` or `TypeError`.

## Functions

Each name below is a method of the object from `createNufft(bytes)`.
All transforms take an optional last `options` argument.

| Function | Inputs before options | Result |
|---|---|---|
| `nudft1Direct` | points, strengths, mode count | type 1 sum by its definition |
| `nudft2Direct` | points, modes | type 2 sum by its definition |
| `nufft1` | points, strengths, mode count | fast type 1 sum |
| `nufft2` | points, modes | fast type 2 sum |
| `nufft12d`, `nufft13d` | points, strengths, shape | type 1 grid sum |
| `nufft22d`, `nufft23d` | points, modes, shape | type 2 grid sum |
| `nufft3` | points, strengths, targets, dimension (default 1) | sum at arbitrary frequencies |
| `nufft1Batch` | points, strengths, mode count | `count` vectors of type 1 results |
| `nufft2Batch` | points, modes | `count` vectors of type 2 results |
| `nufftScratchLen` | mode count | complex work length as bigint |
| `nufftGridScratchLen` | shape | grid work length as bigint |
| `nufft3ScratchLen` | points, targets, dimension (default 1) | type 3 work length as bigint |
| `polar` | complex pair, variance triple | amplitude, amplitude standard uncertainty, phase, phase standard uncertainty |
| `plan1` | mode count | a plan with `setPoints`, `execute1`, `execute2` |

`plan1(modes, options)` validates the plan geometry. `setPoints(points)` copies and
validates the points. On error the old points stay. `execute1(strengths, options)`
and `execute2(modes, options)` use those points. A plan uses the Rust batch path
with one vector. It rebuilds the wasm work buffers each call. It does not cache
the Rust sort or grid across calls. Its value bits match the Rust plan path.

Batches have consecutive input vectors. `count` gives the number of vectors.
Each batch result has consecutive output vectors. A type 1 vector has `modes`
complex outputs. A type 2 vector has one output per point.

## Uncertainty

Set `stdDev` in options to get `{ values, variance }`. A scalar applies to all
real and imaginary components. An array holds one `[re, im]` pair for all samples,
or one pair per sample. Values are one standard uncertainty, in the sample unit.
`pointStdDev` is a scalar, one row of coordinates, or one row per point, in radians.
Its default is zero. Set it alone to use zero sample uncertainties.
All deviations must be finite and not negative. Errors of distinct samples and
components are independent. The value bits match the function without deviations.
Zero deviations give zero variance. The JavaScript optional arguments replace
the Rust `_u` functions. `nudft2Direct` has no Rust uncertainty form; use `nufft2`
for uncertainty propagation.

Each variance triple is `[var(Re), var(Im), covariance]`. The linear propagation
of sample uncertainty uses squared Fourier kernels. Position uncertainty uses
the first derivative. Batch position deviations must be zero. A batch returns
one variance vector, shared by all input vectors. Type 2 plans with uncertainty
require rising mode order, as in Rust.

`polar` uses first derivatives to propagate the triple to amplitude and phase.
It throws when the value is zero within its uncertainty. It never returns a phase
uncertainty for that case.

## Errors

Catch `NufftError`. It has `kind`, `argument` and `reason` strings.
`kind` is `InvalidInput`, `Length`, `Overflow`, or `Internal`.
For example, `api.nufft1([0], [1, 0], 3, { stdDev: -1 })` throws with
`argument === 'std_dev'` and a reason that says the value must be finite and
not negative. Rust argument names stay in snake_case in errors.
Rust `InvalidInput`, `Length` and `Overflow` keep those names in `kind`.
`argument` names the invalid input, wrong-length buffer or overflowing function.
`reason` gives the rule; length errors also describe expected and found sizes.
Wrapper failures use `Internal`.
Errors throw before a result is returned; call buffers are released.

## Release notes

There is no release yet. See [CHANGELOG.md](https://github.com/ricemath/ricemath-nufft/blob/main/CHANGELOG.md) for the changes of the library.

## Technical notes

Generate the wrapper and declarations with
`python3 -I tools/gen_wasm_number_forms.py`. The generator reads the registry and
`wasm/templates/`. Its `--check` mode rejects stale output in the gate.

The gate builds the same file and
runs the examples, types and fixture checks.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
