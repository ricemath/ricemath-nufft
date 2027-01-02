# ricemath-nufft for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-nufft/blob/main/blood/README.md)

Fast Fourier transforms for points that are not evenly spaced. You choose the accuracy.
The library can also give the variance of each result when you give the uncertainty of the values or of the points.

This page is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## What it does

- Type 1: values at scattered points in, evenly spaced Fourier modes out (`nufft1`, `nufft12d`, `nufft13d`).
- Type 2: Fourier modes in, values at scattered points out (`nufft2`, `nufft22d`, `nufft23d`).
- Type 3: scattered points to scattered frequencies (`nufft31d`, `nufft32d`, `nufft33d`).
- Batches: many data vectors with the same points (`nufft1Batch`, `nufft2Batch`).
- Direct sums (`nudft1Direct`, `nudft2Direct`) to check a result.
- Uncertainty: each function has a form with `U` at the end that gives the variances too.
- `polar` turns a complex value and its variance into amplitude and phase.

Each function is in the enum `Nufft` of the module `RiceMathNufft`. Each function has a `Double` form and a `Float` form (single precision).
The package has no dependency. It calls the C library `ricemath_nufft_capi`.

## Install

You need Swift 6 on Linux, a copy of this repository and the Rust toolchain. The package is not on a Swift package index. Build it from the source.

1. Build the C library:

   ```
   cargo build --release -p ricemath-nufft-capi
   ```

2. Add the `swift/` folder of this repository to your `Package.swift` as a path dependency:

   ```swift
   dependencies: [
       .package(path: "../ricemath-nufft/swift"),
   ],
   targets: [
       .executableTarget(
           name: "YourProgram",
           dependencies: [.product(name: "RiceMathNufft", package: "swift")]
       ),
   ],
   ```

   The name of the package is the name of its folder, `swift`.

3. Build and run with the folder of the C library on the command line. Replace `/path/to/ricemath-nufft` with the folder of your copy:

   ```
   swift run -Xlinker -L/path/to/ricemath-nufft/target/release -Xlinker -rpath -Xlinker /path/to/ricemath-nufft/target/release YourProgram
   ```

To test the package, run this command in the repository:

```
swift test --package-path swift -Xlinker -Ltarget/release -Xlinker -rpath -Xlinker $PWD/target/release
```

## Example

```swift
import RiceMathNufft

// Writes a number with 6 digits after the point.
func show(_ x: Double) -> String {
    let scaled = Int(x * 1e6 + (x < 0 ? -0.5 : 0.5))
    let a = scaled < 0 ? -scaled : scaled
    let frac = String(a % 1_000_000)
    return (scaled < 0 ? "-" : "") + "\(a / 1_000_000)." + String(repeating: "0", count: 6 - frac.count) + frac
}

do {
    // Two points on the circle with the strengths 1 and i.
    let points = [0.0, Double.pi / 2]
    let strengths = [1.0, 0.0, 0.0, 1.0]
    let modes = try Nufft.nufft1(points: points, strengths: strengths, nModes: 3, sign: .plus, eps: 1e-9)
    for k in 0..<3 {
        print("mode \(k - 1): \(show(modes[2 * k])) \(show(modes[2 * k + 1]))")
    }
    // A bad tolerance throws an error.
    do {
        _ = try Nufft.nufft1(points: points, strengths: strengths, nModes: 3, sign: .plus, eps: 5.0)
    } catch let e as NufftError {
        print("\(e.kind) \(e.argument): \(e.reason)")
    }
} catch {
    print("failed: \(error)")
}
```

Output:

```
mode -1: 2.000000 0.000000
mode 0: 1.000000 1.000000
mode 1: 0.000000 0.000000
invalidInput eps: must be between the precision limit and 0.1
```

## Arrays and units

- Points are angles in radians. The period is 2 pi.
- A complex array holds pairs: `[re0, im0, re1, im1, ...]`.
- A variance array holds triples: `[var_re, var_im, covariance, ...]`.
- A point array for two or three dimensions holds rows: `[x0, y0, x1, y1, ...]`.
- `shape` is an `[Int]` with the number of modes on each axis. The last axis varies fastest.
- `eps` is the tolerance, with no unit. It is from `1e-12` to `0.1` for `Double` and from `1e-5` to `0.1` for `Float`.
- `sign` is `.minus` or `.plus`. `modeOrder` is `.rising` or `.fft`.
- The `Float` form takes `[Float]` and `Float`. It has the same name as the `Double` form.

## Results with a standard deviation

A function with `U` at the end also takes `stdStrengths` (the standard deviation of each value, as complex pairs) and `stdPoints` (the standard deviation of each point coordinate).
It returns `WithVariance<Double>` (or `WithVariance<Float>`). The field `values` holds the result.
The field `variances` holds the variance of each result, as triples: the variance of the real part, the variance of the imaginary part and the covariance.
The standard deviation of a real part is the square root of its variance.

For one complex value, `polar` gives `PolarValue` with the fields `amplitude`, `amplitudeStdDev`, `phase` (in radians) and `phaseStdDev`.
Read the note with the result: the standard deviation is a first-order estimate.
It is not exact when the standard deviation is large against the value.
For a batch with `U`, the variances are for one vector.

## Errors

A bad input throws `NufftError`. The process does not stop.
`NufftError` has `kind` (a `NufftErrorKind`: `invalidInput`, `length`, `overflow`, `nullPointer` or `internalError`),
`argument` (the name of the argument), `reason`, `expected` and `found` (sizes, when the error is about a length).
The example above shows the line that a bad `eps` prints. Catch the error with `catch let e as NufftError`.

## Threads

The functions can be called from many threads at the same time. Each call uses its own memory and frees it before it returns.
The result types are `Sendable`.

## Functions

Names are the names of the C library in lowerCamelCase, without the prefix. `nufft1_2d` is `nufft12d`, and `nufft3_1d_u` is `nufft31dU`.
Each function has a `Double` form and a `Float` form. A function that gives variances ends with `U`.
Every function throws `NufftError` for a bad input. All arguments have labels.

| Function | Inputs | Result |
| --- | --- | --- |
| `nudft1Direct(points:strengths:nModes:sign:)` | points in radians, complex strengths, number of modes | `[Double]`: the modes by direct sum (slow, exact; use it as a check) |
| `nudft1DirectU(points:strengths:stdStrengths:stdPoints:nModes:sign:)` | as above, with standard deviations | `WithVariance`: values and variances |
| `nudft2Direct(points:modes:sign:)` | points in radians, complex modes | `[Double]`: one complex value for each point, by direct sum |
| `scratchLen(n:eps:)` | number of modes, tolerance | `Int`: the size of the working memory in complex cells (the functions allocate it for you) |
| `nufft1(points:strengths:nModes:sign:eps:)` | points in radians, complex strengths, number of modes, tolerance | `[Double]`: the modes, from `-nModes/2` upward |
| `nufft2(points:modes:sign:eps:)` | points in radians, complex modes, tolerance | `[Double]`: one complex value for each point |
| `nufft1U(points:strengths:stdStrengths:stdPoints:nModes:sign:eps:)` | as `nufft1`, with standard deviations | `WithVariance` |
| `nufft2U(points:modes:stdStrengths:stdPoints:sign:eps:)` | as `nufft2`, with standard deviations | `WithVariance` |
| `polar(re:im:varRe:varIm:covariance:)` | a complex value and its variance | `PolarValue`: amplitude, amplitude standard deviation, phase in radians, phase standard deviation |
| `gridScratchLen2d(shape:eps:)`, `gridScratchLen3d(shape:eps:)` | shape, tolerance | `Int`: working memory in complex cells |
| `nufft12d`, `nufft13d` `(points:strengths:shape:sign:eps:)` | point rows in radians, complex strengths, shape | `[Double]`: `shape[0] * shape[1] (* shape[2])` complex modes |
| `nufft22d`, `nufft23d` `(points:modes:shape:sign:eps:)` | point rows in radians, complex modes, shape | `[Double]`: one complex value for each point |
| `nufft12dU`, `nufft13dU`, `nufft22dU`, `nufft23dU` | as the plain form, plus `stdStrengths`, `stdPoints` before `shape` | `WithVariance` |
| `nufft3ScratchLen1d`, `nufft3ScratchLen2d`, `nufft3ScratchLen3d` `(points:targets:eps:)` | point rows, target rows, tolerance | `Int`: working memory in complex cells |
| `nufft31d`, `nufft32d`, `nufft33d` `(points:strengths:targets:sign:eps:)` | point rows in radians, complex strengths, target frequency rows | `[Double]`: one complex value for each target |
| `nufft31dU`, `nufft32dU`, `nufft33dU` | as the plain form, plus `stdStrengths`, `stdPoints` before `targets` | `WithVariance` |
| `nufft1Batch(points:strengths:nModes:count:sign:eps:modeOrder:)` (batch) | `count` vectors of strengths, one after the other | `[Double]`: `count` vectors of `nModes` modes |
| `nufft2Batch(points:modes:count:sign:eps:modeOrder:)` (batch) | `count` vectors of modes | `[Double]`: `count` vectors with one value for each point |
| `nufft1BatchU`, `nufft2BatchU` (batch) | as the plain form, plus `stdStrengths`, `stdPoints` | `WithVariance` (the variances are for one vector) |

`.rising` lists modes from the most negative one. `.fft` starts at mode 0 and puts the negative modes last.
For the arguments in the C library that give sizes and memory (`n_out`, `scratch`, `order_buf` and the like) the functions use the array lengths and allocate the memory themselves.

## Function reference

Not in this language: `Plan1::new`, `Plan1::set_points`, `Plan1::execute1`, `Plan1::execute2`, `Plan1::execute1_u`, `Plan1::execute2_u`.
The C library has no plan object, so the package has no plan functions.

### nudft1_direct

**In plain words:** Adds up the waves at your scattered points the slow, exact way. Use it to check a fast result, or when you have only a few points.

**Swift:** `Nufft.nudft1Direct(points:strengths:nModes:sign:)`. Each function has a `Double` form and a `Float` form.

### nudft1_direct_u

**In plain words:** The same slow, exact sum as [nudft1_direct](#nudft1_direct), plus the uncertainty of each output. Use it when you want to know how sure each mode is.

**Swift:** `Nufft.nudft1DirectU(points:strengths:stdStrengths:stdPoints:nModes:sign:)`. Each function has a `Double` form and a `Float` form.

### nudft2_direct

**In plain words:** Finds the wave sum at your scattered points from evenly numbered modes, the slow and exact way. Use it to check [nufft2](#nufft2).

**Swift:** `Nufft.nudft2Direct(points:modes:sign:)`. Each function has a `Double` form and a `Float` form.

### polar

**In plain words:** Turns a complex result and its variance into an amplitude and a phase, each with its uncertainty. Use it after a `_u` function.

**Swift:** `Nufft.polar(re:im:varRe:varIm:covariance:)`. Each function has a `Double` form and a `Float` form.

### nufft_scratch_len

**In plain words:** Tells you how many working cells to give to the one-dimensional fast functions. Call it before [nufft1](#nufft1) or [nufft2](#nufft2).

**Swift:** `Nufft.scratchLen(n:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft1

**In plain words:** Fast version of [nudft1_direct](#nudft1_direct). It turns values at scattered points into evenly numbered Fourier modes, to the accuracy `eps` that you choose.

**Swift:** `Nufft.nufft1(points:strengths:nModes:sign:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft2

**In plain words:** Fast version of [nudft2_direct](#nudft2_direct). It finds the wave sum at scattered points from evenly numbered modes, to the accuracy `eps`.

**Swift:** `Nufft.nufft2(points:modes:sign:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft1_u

**In plain words:** [nufft1](#nufft1) plus the uncertainty of each mode. Use it when your strengths or your point positions are measured values with errors.

**Swift:** `Nufft.nufft1U(points:strengths:stdStrengths:stdPoints:nModes:sign:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft2_u

**In plain words:** [nufft2](#nufft2) plus the uncertainty of each output value. Use it when the modes or the point positions are measured values with errors.

**Swift:** `Nufft.nufft2U(points:modes:stdStrengths:stdPoints:sign:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft_grid_scratch_len

**In plain words:** Tells you how many working cells to give to the two- and three-dimensional fast functions. Call it before any grid function.

**Swift:** `Nufft.gridScratchLen2d(shape:eps:)`, `Nufft.gridScratchLen3d(shape:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft1_2d

**In plain words:** The type 1 transform for points in a plane. It turns values at scattered points `(x, y)` into a two-dimensional block of Fourier modes.

**Swift:** `Nufft.nufft12d(points:strengths:shape:sign:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft1_2d_u

**In plain words:** [nufft1_2d](#nufft1_2d) plus the uncertainty of each mode. Use it when strengths or positions are measured values with errors.

**Swift:** `Nufft.nufft12dU(points:strengths:stdStrengths:stdPoints:shape:sign:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft2_2d

**In plain words:** The type 2 transform for points in a plane. It finds the wave sum at scattered points `(x, y)` from a two-dimensional block of modes.

**Swift:** `Nufft.nufft22d(points:modes:shape:sign:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft2_2d_u

**In plain words:** [nufft2_2d](#nufft2_2d) plus the uncertainty of each output value.

**Swift:** `Nufft.nufft22dU(points:modes:stdStrengths:stdPoints:shape:sign:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft1_3d

**In plain words:** The type 1 transform for points in space. It turns values at scattered points `(x, y, z)` into a three-dimensional block of Fourier modes.

**Swift:** `Nufft.nufft13d(points:strengths:shape:sign:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft1_3d_u

**In plain words:** [nufft1_3d](#nufft1_3d) plus the uncertainty of each mode.

**Swift:** `Nufft.nufft13dU(points:strengths:stdStrengths:stdPoints:shape:sign:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft2_3d

**In plain words:** The type 2 transform for points in space. It finds the wave sum at scattered points `(x, y, z)` from a three-dimensional block of modes.

**Swift:** `Nufft.nufft23d(points:modes:shape:sign:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft2_3d_u

**In plain words:** [nufft2_3d](#nufft2_3d) plus the uncertainty of each output value.

**Swift:** `Nufft.nufft23dU(points:modes:stdStrengths:stdPoints:shape:sign:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft3_scratch_len

**In plain words:** Tells you how many working cells to give to [nufft3](#nufft3) and [nufft3_u](#nufft3_u).

**Swift:** `Nufft.nufft3ScratchLen1d(points:targets:eps:)`, `Nufft.nufft3ScratchLen2d(points:targets:eps:)`, `Nufft.nufft3ScratchLen3d(points:targets:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft3

**In plain words:** Adds up waves at scattered points and gives the result at any frequencies you choose. Use it when neither the points nor the frequencies are on a grid.

**Swift:** `Nufft.nufft31d(points:strengths:targets:sign:eps:)`, `Nufft.nufft32d(points:strengths:targets:sign:eps:)`, `Nufft.nufft33d(points:strengths:targets:sign:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft3_u

**In plain words:** [nufft3](#nufft3) plus the uncertainty of each output. Use it when the strengths or the source positions are measured values.

**Swift:** `Nufft.nufft31dU(points:strengths:stdStrengths:stdPoints:targets:sign:eps:)`, `Nufft.nufft32dU(points:strengths:stdStrengths:stdPoints:targets:sign:eps:)`, `Nufft.nufft33dU(points:strengths:stdStrengths:stdPoints:targets:sign:eps:)`. Each function has a `Double` form and a `Float` form.

### nufft1_batch

**In plain words:** Runs the type 1 transform on many strength vectors that share the same points. Use it to save time when only the data changes.

**Swift:** `Nufft.nufft1Batch(points:strengths:nModes:count:sign:eps:modeOrder:)`. Each function has a `Double` form and a `Float` form.

### nufft2_batch

**In plain words:** Runs the type 2 transform on many mode vectors that share the same points.

**Swift:** `Nufft.nufft2Batch(points:modes:count:sign:eps:modeOrder:)`. Each function has a `Double` form and a `Float` form.

### nufft1_batch_u

**In plain words:** [nufft1_batch](#nufft1_batch) with the uncertainty of each mode. One uncertainty list serves all vectors.

**Swift:** `Nufft.nufft1BatchU(points:strengths:stdStrengths:stdPoints:nModes:count:sign:eps:modeOrder:)`. Each function has a `Double` form and a `Float` form.

### nufft2_batch_u

**In plain words:** [nufft2_batch](#nufft2_batch) with the uncertainty of each output. One uncertainty list serves all vectors. It works only with `Rising` order.

**Swift:** `Nufft.nufft2BatchU(points:modes:stdStrengths:stdPoints:count:sign:eps:modeOrder:)`. Each function has a `Double` form and a `Float` form.

## Functions without a Swift function

Every function of the C header has a Swift function. This list is empty.
The file `swift/not-in-this-package.tsv` lists each C function that the package does not have, with the reason. It has no entry now.

## Release notes

- Unreleased: first version. All functions of the C library, `Double` and `Float` forms, replay tests of the repository fixtures. Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Source

https://github.com/ricemath/ricemath-nufft/tree/main/swift

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
