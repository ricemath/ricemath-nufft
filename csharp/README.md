# ricemath-nufft for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#vb)

Fast Fourier transforms for points that are not evenly spaced. You choose the accuracy.
The library can also give the variance of each result when you give the uncertainty of the values or of the points.

## What it does

- Type 1: values at scattered points in, evenly spaced Fourier modes out (`Nufft1`, `Nufft12D`, `Nufft13D`).
- Type 2: Fourier modes in, values at scattered points out (`Nufft2`, `Nufft22D`, `Nufft23D`).
- Type 3: scattered points to scattered frequencies (`Nufft31D`, `Nufft32D`, `Nufft33D`).
- Batches: many data vectors with the same points (`Nufft1Batch`, `Nufft2Batch`).
- Direct sums (`Nudft1Direct`, `Nudft2Direct`) to check a result.
- Uncertainty: each function has a form with `U` at the end that gives the variances too.
- `Polar` turns a complex value and its variance into amplitude and phase.

Each method is a static method of the class `RiceMath.Nufft.Transform`.
Each method has a `double` form and a `float` form (single precision).

## Install

You need .NET 10 or later. The assembly `RiceMath.Nufft` calls the C library `ricemath_nufft_capi` with source-generated P/Invoke.
It uses no other package.

The package is not on NuGet yet. Until then, build it from the source. You need a copy of this repository, the Rust toolchain and the .NET SDK.

1. Build the C library:

   ```
   cargo build --release -p ricemath-nufft-capi
   ```

2. Build the assembly:

   ```
   dotnet build csharp/src/RiceMath.Nufft.csproj
   ```

3. Add it to your project:

   ```
   dotnet add reference path/to/csharp/src/RiceMath.Nufft.csproj
   ```

4. Set the environment variable `RICEMATH_NUFFT_LIB` to the C library file, for example `target/release/libricemath_nufft_capi.so` on Linux.

When the package is on NuGet, this command installs it:

```
dotnet add package RiceMath.Nufft
```

The package holds the C library for each platform, so you install nothing else.

The package has the C library in `runtimes/<rid>/native/` for these platforms: `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`.
The platform `win-arm64` is not built: the release workflows have no Windows Arm build.
On `win-arm64` build the C library yourself and set `RICEMATH_NUFFT_LIB`.

The loader tries, in this order: the file named by the environment variable `RICEMATH_NUFFT_LIB`,
the library of the package in `runtimes/<rid>/native/` next to your program (for example `runtimes/linux-x64/native/`),
then the system search path.
The file name is `libricemath_nufft_capi.so` on Linux, `libricemath_nufft_capi.dylib` on macOS and `ricemath_nufft_capi.dll` on Windows.
If no library loads, the exception names the variable `RICEMATH_NUFFT_LIB` and the file name that it expected.

## Example

```csharp
using RiceMath.Nufft;

double[] points = [0.0, Math.PI / 2];
double[] strengths = [1.0, 0.0, 0.0, 1.0]; // 1 and i
double[] modes = Transform.Nufft1(points, strengths, 3, Sign.Plus, 1e-9);
for (int k = 0; k < 3; k++)
{
    Console.WriteLine($"mode {k - 1}: {Math.Round(modes[2 * k], 6) + 0.0:F6} {Math.Round(modes[2 * k + 1], 6) + 0.0:F6}");
}
```

Output:

```
mode -1: 2.000000 0.000000
mode 0: 1.000000 1.000000
mode 1: 0.000000 0.000000
```

### F#

```fsharp
open RiceMath.Nufft

let modes = Transform.Nufft1([| 0.0; System.Math.PI / 2.0 |], [| 1.0; 0.0; 0.0; 1.0 |], 3L, Sign.Plus, 1e-9)
printfn "mode 0: %.6f %.6f" modes.[2] modes.[3]
```

### Visual Basic

```vb
Imports RiceMath.Nufft

Module Example
    Sub Main()
        Dim modes As Double() = Transform.Nufft1({0.0, Math.PI / 2.0}, {1.0, 0.0, 0.0, 1.0}, 3L, Sign.Plus, 1.0E-9)
        Console.WriteLine("mode 0: {0:F6} {1:F6}", modes(2), modes(3))
    End Sub
End Module
```

## Arrays and units

- Points are angles in radians. The period is 2 pi.
- A complex array holds pairs: `[re0, im0, re1, im1, ...]`.
- A variance array holds triples: `[var_re, var_im, covariance, ...]`.
- A point array for two or three dimensions holds rows: `[x0, y0, x1, y1, ...]`.
- `shape` is a `long` span with the number of modes on each axis. The last axis varies fastest.
- `eps` is the tolerance, from `1e-12` to `0.1` for `double` and from `1e-5` to `0.1` for `float`.
- `Sign.Minus` and `Sign.Plus` give the sign of the exponent.
- A method with `U` at the end also takes `stdStrengths` (the standard deviation of each value, as complex pairs)
  and `stdPoints` (the standard deviation of each point coordinate). It returns a `WithVariance` record with `Values` and `Variances`
  (`WithVarianceF32` for `float`). The plain method name does not take these arrays, because the result type is different.
- Inputs are `ReadOnlySpan<double>` or `ReadOnlySpan<float>`. Results are `double[]` or `float[]`.
- The methods use their own buffers and are safe to call from many threads.

## Errors

A bad input throws `NufftException`. The process does not stop.
It has `Kind` (an `ErrorKind`: `InvalidInput`, `Length`, `Overflow`, `NullPointer` or `Internal`),
`Argument` (the name of the argument), `Reason`, `Expected` and `Found` (sizes, when the error is about a length).
A status code of the C library is never given to you as a number.

```csharp
try
{
    Transform.Nufft1([0.5], [1.0, 0.0], 4, Sign.Minus, 1e-30);
}
catch (NufftException e)
{
    Console.WriteLine($"{e.Kind} {e.Argument}");
}
```

Output:

```
InvalidInput eps
```

## Functions

Replace `Nufft1` with the name in the table. Each row has a `double` form and a `float` form.

| Method and inputs | Inputs and units | Result |
| --- | --- | --- |
| `ScratchLen(n, eps)` | number of modes, tolerance | `long`: working memory in complex cells |
| `Nufft1(points, strengths, nModes, sign, eps)` | point angles in radians, complex strengths, number of modes | `double[]`: `nModes` complex modes |
| `Nufft2(points, modes, sign, eps)` | point angles, complex modes | `double[]`: one complex value for each point |
| `Nufft1U`, `Nufft2U` | as the plain form, plus `stdStrengths`, `stdPoints` before `nModes` or `sign` | `WithVariance` |
| `Nudft1Direct(points, strengths, nModes, sign)`, `Nudft2Direct(points, modes, sign)` | as above | `double[]`: the exact sum, slow |
| `Nudft1DirectU`, `Nudft2DirectU` | as the plain form, plus `stdStrengths`, `stdPoints` | `WithVariance` |
| `Polar(re, im, varRe, varIm, covariance)` | complex value and its variances | `PolarValue`: `Amplitude`, `AmplitudeStdDev`, `Phase`, `PhaseStdDev` |
| `GridScratchLen2D`, `GridScratchLen3D` `(shape, eps)` | number of modes on each axis | `long`: working memory in complex cells |
| `Nufft12D`, `Nufft13D` `(points, strengths, shape, sign, eps)` | point rows in radians, complex strengths, shape | `double[]`: `shape[0] * shape[1] (* shape[2])` complex modes |
| `Nufft22D`, `Nufft23D` `(points, modes, shape, sign, eps)` | point rows, complex modes, shape | `double[]`: one complex value for each point |
| `Nufft12DU`, `Nufft13DU`, `Nufft22DU`, `Nufft23DU` | as the plain form, plus `stdStrengths`, `stdPoints` before `shape` | `WithVariance` |
| `Nufft3ScratchLen1D`, `Nufft3ScratchLen2D`, `Nufft3ScratchLen3D` `(points, targets, eps)` | point rows, target rows, tolerance | `long`: working memory in complex cells |
| `Nufft31D`, `Nufft32D`, `Nufft33D` `(points, strengths, targets, sign, eps)` | point rows, complex strengths, target frequency rows | `double[]`: one complex value for each target |
| `Nufft31DU`, `Nufft32DU`, `Nufft33DU` | as the plain form, plus `stdStrengths`, `stdPoints` before `targets` | `WithVariance` |
| `Nufft1Batch(points, strengths, nModes, count, sign, eps, modeOrder)` | `count` vectors of strengths, one after the other | `double[]`: `count` vectors of `nModes` modes |
| `Nufft2Batch(points, modes, count, sign, eps, modeOrder)` | `count` vectors of modes | `double[]`: `count` vectors with one value for each point |
| `Nufft1BatchU`, `Nufft2BatchU` | as the plain form, plus `stdStrengths`, `stdPoints` | `WithVariance` (the variances are for one vector) |

`ModeOrder.Rising` lists modes from the most negative one. `ModeOrder.Fft` starts at mode 0 and puts the negative modes last.
For the arguments in the C library that give sizes and memory (`n_out`, `scratch`, `order_buf` and the like) the C# methods use the array lengths and allocate the memory themselves.

## Functions without a C# method

Every function of the C header has a C# method. This list is empty.
The C library has no callback, so no function needs a delegate.

## Release notes

- Unreleased: first version. All functions of the C library, `double` and `float` forms, replay tests of the repository fixtures.

## Source

https://github.com/ricemath/ricemath-nufft/tree/main/csharp

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
