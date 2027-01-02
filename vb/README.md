# ricemath-nufft for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-nufft/blob/main/blood/README.md)

Fast Fourier transforms for points that are not evenly spaced. You choose the accuracy.
The library can also give the variance of each result when you give the uncertainty of the values or of the points.

## What it does

Visual Basic calls the .NET assembly `RiceMath.Nufft` of this repository. There is no second wrapper: this page shows the Visual Basic form of the calls. For the C# form see the [C# and .NET page](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md).

- Type 1: values at scattered points in, evenly spaced Fourier modes out (`Nufft1`, `Nufft12D`, `Nufft13D`).
- Type 2: Fourier modes in, values at scattered points out (`Nufft2`, `Nufft22D`, `Nufft23D`).
- Type 3: scattered points to scattered frequencies (`Nufft31D`, `Nufft32D`, `Nufft33D`).
- Batches: many data vectors with the same points (`Nufft1Batch`, `Nufft2Batch`).
- Direct sums (`Nudft1Direct`, `Nudft2Direct`) to check a result.
- Uncertainty: each function has a form with `U` at the end that gives the variances too.
- `Polar` turns a complex value and its variance into amplitude and phase.

Each function is a shared method of the class `RiceMath.Nufft.Transform`. Each function has a `Double` form and a `Single` form (single precision).

## Install

This page is for VB.NET with .NET 10 or newer. VBA in Office is not covered: for Excel see the [Excel page](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md).

Install the assembly with `dotnet add package RiceMath.Nufft`. If the registry does not have this version, build it from the source folder. You need a copy of this repository, the Rust toolchain and the .NET SDK.

1. Build the C library:

   ```
   cargo build --release -p ricemath-nufft-capi
   ```

2. Add a project reference to the C# assembly in your `.vbproj` file:

   ```
   <ItemGroup>
     <ProjectReference Include="path/to/csharp/src/RiceMath.Nufft.csproj" />
   </ItemGroup>
   ```

3. Set the environment variable `RICEMATH_NUFFT_LIB` to the C library file that you built, for example `target/release/libricemath_nufft_capi.so` on Linux.

The file name of the C library is `libricemath_nufft_capi.so` on Linux, `libricemath_nufft_capi.dylib` on macOS and `ricemath_nufft_capi.dll` on Windows.
If no library loads, the exception names the variable `RICEMATH_NUFFT_LIB` and the file name that it expected.

## Example

```vb
Imports System.Globalization
Imports RiceMath.Nufft

Module Example
    ' Six decimals. The sum with 0.0 turns -0.0 into 0.0.
    Private Function Show(x As Double) As String
        Return (Math.Round(x, 6) + 0.0).ToString("F6", CultureInfo.InvariantCulture)
    End Function

    Sub Main()
        Dim points As Double() = {0.0, Math.PI / 2.0}
        Dim strengths As Double() = {1.0, 0.0, 0.0, 1.0} ' 1 and i
        Dim modes As Double() = Transform.Nufft1(points, strengths, 3L, Sign.Plus, 1.0E-9)
        For k As Integer = 0 To 2
            Console.WriteLine("mode {0}: {1} {2}", k - 1, Show(modes(2 * k)), Show(modes(2 * k + 1)))
        Next
        Try
            Transform.Nufft1(points, strengths, 3L, Sign.Plus, 5.0)
        Catch e As NufftException
            Console.WriteLine("{0} {1}: {2}", e.Kind, e.Argument, e.Reason)
        End Try
    End Sub
End Module
```

Output:

```
mode -1: 2.000000 0.000000
mode 0: 1.000000 1.000000
mode 1: 0.000000 0.000000
InvalidInput eps: must be between the precision limit and 0.1
```

## Arrays and units

- Points are angles in radians. The period is 2 pi.
- A complex array holds pairs: `{re0, im0, re1, im1, ...}`.
- A variance array holds triples: `{var_re, var_im, covariance, ...}`.
- A point array for two or three dimensions holds rows: `{x0, y0, x1, y1, ...}`.
- `shape` is a `Long()` array with the number of modes on each axis. The last axis varies fastest.
- `eps` is the tolerance, from `1.0E-12` to `0.1` for `Double` and from `1.0E-5` to `0.1` for `Single`.
- `Sign.Minus` and `Sign.Plus` give the sign of the exponent. `ModeOrder.Rising` and `ModeOrder.Fft` give the order of the modes of a batch.
- The methods use their own buffers and are safe to call from many threads.

## Results with a standard deviation

A function with `U` at the end also takes `stdStrengths` (the standard deviation of each value, as complex pairs) and `stdPoints` (the standard deviation of each point coordinate).
It returns `WithVariance` (or `WithVarianceF32` for `Single`). The field `Values` holds the result. The field `Variances` holds the variance of each result, as triples:
the variance of the real part, the variance of the imaginary part and the covariance.
The standard deviation of a real part is the square root of its variance.

```vb
Dim res As WithVariance = Transform.Nufft1U(points, strengths, stdStrengths, stdPoints, 3L, Sign.Plus, 1.0E-9)
Dim sdRe As Double = Math.Sqrt(res.Variances(0))
```

For one complex value, `Polar` gives a `PolarValue` with the fields `Amplitude`, `AmplitudeStdDev`, `Phase` (in radians) and `PhaseStdDev`.
The standard deviation is a first-order estimate. It is not exact when the standard deviation is large against the value.
For a batch with `U`, the variances are for one vector.

## Errors

A bad input throws `NufftException`. The process does not stop. Catch it with `Try` and `Catch`.
It has `Kind` (an `ErrorKind`: `InvalidInput`, `Length`, `Overflow`, `NullPointer` or `Internal`),
`Argument` (the name of the argument), `Reason`, `Expected` and `Found` (sizes, when the error is about a length).
The example above shows the line that a bad `eps` prints.

## Functions

Each function has a section below with its name in the C library. The Visual Basic names are the names of the C# class `Transform`.
The table of the [C# and .NET page](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md#functions) gives the inputs and the result of each one.

| Function | Visual Basic name |
| --- | --- |
| `nudft1_direct` | `Nudft1Direct` |
| `nudft1_direct_u` | `Nudft1DirectU` |
| `nudft2_direct` | `Nudft2Direct` |
| `polar` | `Polar` |
| `nufft_scratch_len` | `ScratchLen` |
| `nufft1` | `Nufft1` |
| `nufft2` | `Nufft2` |
| `nufft1_u` | `Nufft1U` |
| `nufft2_u` | `Nufft2U` |
| `nufft_grid_scratch_len` | `GridScratchLen2D`, `GridScratchLen3D` |
| `nufft1_2d` | `Nufft12D` |
| `nufft1_2d_u` | `Nufft12DU` |
| `nufft2_2d` | `Nufft22D` |
| `nufft2_2d_u` | `Nufft22DU` |
| `nufft1_3d` | `Nufft13D` |
| `nufft1_3d_u` | `Nufft13DU` |
| `nufft2_3d` | `Nufft23D` |
| `nufft2_3d_u` | `Nufft23DU` |
| `nufft3_scratch_len` | `Nufft3ScratchLen1D`, `Nufft3ScratchLen2D`, `Nufft3ScratchLen3D` |
| `nufft3` | `Nufft31D`, `Nufft32D`, `Nufft33D` |
| `nufft3_u` | `Nufft31DU`, `Nufft32DU`, `Nufft33DU` |
| `nufft1_batch` | `Nufft1Batch` |
| `nufft2_batch` | `Nufft2Batch` |
| `nufft1_batch_u` | `Nufft1BatchU` |
| `nufft2_batch_u` | `Nufft2BatchU` |

Not in this language: `Plan1::new`, `Plan1::set_points`, `Plan1::execute1`, `Plan1::execute2`, `Plan1::execute1_u`, `Plan1::execute2_u`.

The C# assembly has no plan object, so a plan call is not in Visual Basic. Use the plain functions or the batch functions.

### nudft1_direct

**In plain words:** Adds up the waves at your scattered points the slow, exact way. Use it to check a fast result, or when you have only a few points.

**In Visual Basic:** `Nudft1Direct`

### nudft1_direct_u

**In plain words:** The same slow, exact sum as [nudft1_direct](#nudft1_direct), plus the uncertainty of each output. Use it when you want to know how sure each mode is.

**In Visual Basic:** `Nudft1DirectU`

### nudft2_direct

**In plain words:** Finds the wave sum at your scattered points from evenly numbered modes, the slow and exact way. Use it to check [nufft2](#nufft2).

**In Visual Basic:** `Nudft2Direct`

### polar

**In plain words:** Turns a complex result and its variance into an amplitude and a phase, each with its uncertainty. Use it after a `_u` function.

**In Visual Basic:** `Polar`

### nufft_scratch_len

**In plain words:** Tells you how many working cells to give to the one-dimensional fast functions. Call it before [nufft1](#nufft1) or [nufft2](#nufft2).

**In Visual Basic:** `ScratchLen`

### nufft1

**In plain words:** Fast version of [nudft1_direct](#nudft1_direct). It turns values at scattered points into evenly numbered Fourier modes, to the accuracy `eps` that you choose.

**In Visual Basic:** `Nufft1`

### nufft2

**In plain words:** Fast version of [nudft2_direct](#nudft2_direct). It finds the wave sum at scattered points from evenly numbered modes, to the accuracy `eps`.

**In Visual Basic:** `Nufft2`

### nufft1_u

**In plain words:** [nufft1](#nufft1) plus the uncertainty of each mode. Use it when your strengths or your point positions are measured values with errors.

**In Visual Basic:** `Nufft1U`

### nufft2_u

**In plain words:** [nufft2](#nufft2) plus the uncertainty of each output value. Use it when the modes or the point positions are measured values with errors.

**In Visual Basic:** `Nufft2U`

### nufft_grid_scratch_len

**In plain words:** Tells you how many working cells to give to the two- and three-dimensional fast functions. Call it before any grid function.

**In Visual Basic:** `GridScratchLen2D`, `GridScratchLen3D`

### nufft1_2d

**In plain words:** The type 1 transform for points in a plane. It turns values at scattered points `(x, y)` into a two-dimensional block of Fourier modes.

**In Visual Basic:** `Nufft12D`

### nufft1_2d_u

**In plain words:** [nufft1_2d](#nufft1_2d) plus the uncertainty of each mode. Use it when strengths or positions are measured values with errors.

**In Visual Basic:** `Nufft12DU`

### nufft2_2d

**In plain words:** The type 2 transform for points in a plane. It finds the wave sum at scattered points `(x, y)` from a two-dimensional block of modes.

**In Visual Basic:** `Nufft22D`

### nufft2_2d_u

**In plain words:** [nufft2_2d](#nufft2_2d) plus the uncertainty of each output value.

**In Visual Basic:** `Nufft22DU`

### nufft1_3d

**In plain words:** The type 1 transform for points in space. It turns values at scattered points `(x, y, z)` into a three-dimensional block of Fourier modes.

**In Visual Basic:** `Nufft13D`

### nufft1_3d_u

**In plain words:** [nufft1_3d](#nufft1_3d) plus the uncertainty of each mode.

**In Visual Basic:** `Nufft13DU`

### nufft2_3d

**In plain words:** The type 2 transform for points in space. It finds the wave sum at scattered points `(x, y, z)` from a three-dimensional block of modes.

**In Visual Basic:** `Nufft23D`

### nufft2_3d_u

**In plain words:** [nufft2_3d](#nufft2_3d) plus the uncertainty of each output value.

**In Visual Basic:** `Nufft23DU`

### nufft3_scratch_len

**In plain words:** Tells you how many working cells to give to [nufft3](#nufft3) and [nufft3_u](#nufft3_u).

**In Visual Basic:** `Nufft3ScratchLen1D`, `Nufft3ScratchLen2D`, `Nufft3ScratchLen3D`

### nufft3

**In plain words:** Adds up waves at scattered points and gives the result at any frequencies you choose. Use it when neither the points nor the frequencies are on a grid.

**In Visual Basic:** `Nufft31D`, `Nufft32D`, `Nufft33D`

### nufft3_u

**In plain words:** [nufft3](#nufft3) plus the uncertainty of each output. Use it when the strengths or the source positions are measured values.

**In Visual Basic:** `Nufft31DU`, `Nufft32DU`, `Nufft33DU`

### nufft1_batch

**In plain words:** Runs the type 1 transform on many strength vectors that share the same points. Use it to save time when only the data changes.

**In Visual Basic:** `Nufft1Batch`

### nufft2_batch

**In plain words:** Runs the type 2 transform on many mode vectors that share the same points.

**In Visual Basic:** `Nufft2Batch`

### nufft1_batch_u

**In plain words:** [nufft1_batch](#nufft1_batch) with the uncertainty of each mode. One uncertainty list serves all vectors.

**In Visual Basic:** `Nufft1BatchU`

### nufft2_batch_u

**In plain words:** [nufft2_batch](#nufft2_batch) with the uncertainty of each output. One uncertainty list serves all vectors. It works only with `Rising` order.

**In Visual Basic:** `Nufft2BatchU`

## Release notes

- First version: The Visual Basic page, tests and example over the C# assembly.

## Source

https://github.com/ricemath/ricemath-nufft/tree/main/vb

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
