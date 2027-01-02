# ricemath-nufft for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-nufft/blob/main/blood/README.md)

Fast Fourier transforms for points that are not evenly spaced. You choose the accuracy.
The library can also give the variance of each result when you give the uncertainty of the values or of the points.

## What it does

This package is a thin Kotlin layer over the [Java package](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md). It adds named arguments, default values and results with field names. It does no calculation and makes no native call of its own.

- Type 1: values at scattered points in, evenly spaced Fourier modes out (`nufft1`, `nufft12d`, `nufft13d`).
- Type 2: Fourier modes in, values at scattered points out (`nufft2`, `nufft22d`, `nufft23d`).
- Type 3: scattered points to scattered frequencies (`nufft31d`, `nufft32d`, `nufft33d`).
- Batches: many data vectors with the same points (`nufft1Batch`, `nufft2Batch`).
- Direct sums (`nudft1Direct`, `nudft2Direct`) to check a result.
- Uncertainty: each function has a form with `U` at the end that gives the variances too.
- `polar` turns a complex value and its variance into amplitude and phase.

The functions are in the object `com.ricemath.nufft.kotlin.Nufft`. Each function has a `Double` form and a `Float` form (single precision).

## Install

Use it on the desktop or on a server JVM with Java 22 or later. It does not run on Android.

Build from the source folder. You need a copy of this repository, the Rust toolchain, a JDK 22 or later and `kotlinc`.

1. Build the C library:

   ```
   cargo build --release -p ricemath-nufft-capi
   ```

2. Compile the Java classes:

   ```
   mkdir -p target/kotlin/java target/kotlin/classes
   javac --release 22 -d target/kotlin/java $(find java/src/main/java -name '*.java')
   ```

3. Compile the Kotlin layer:

   ```
   kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes $(find kotlin/src/main/kotlin -name '*.kt')
   ```

4. Compile your program with `kotlinc -cp target/kotlin/java:target/kotlin/classes`. Start it with `--enable-native-access=ALL-UNNAMED` and set the system property that names the C library. Put `kotlin-stdlib.jar` (in the `lib` folder of your Kotlin compiler) on the class path:

   ```
   java --enable-native-access=ALL-UNNAMED -Dricemath.nufft.lib=target/release/libricemath_nufft_capi.so -cp target/kotlin/java:target/kotlin/classes:kotlin-stdlib.jar:. YourMainKt
   ```

The file name of the C library is `libricemath_nufft_capi.so` on Linux, `libricemath_nufft_capi.dylib` on macOS and `ricemath_nufft_capi.dll` on Windows.

## Example

```kotlin
package com.ricemath.nufft.kotlin.example

import com.ricemath.nufft.kotlin.ErrorKind
import com.ricemath.nufft.kotlin.Nufft
import com.ricemath.nufft.kotlin.NufftException
import com.ricemath.nufft.kotlin.Sign
import kotlin.math.PI
import kotlin.math.round

/** Six decimals. The sum with 0.0 turns -0.0 into 0.0. */
fun show(x: Double): String = "%.6f".format(round(x * 1e6) / 1e6 + 0.0)

fun main() {
    val points = doubleArrayOf(0.0, PI / 2)
    val strengths = doubleArrayOf(1.0, 0.0, 0.0, 1.0) // 1 and i
    val modes = Nufft.nufft1(points = points, strengths = strengths, nModes = 3, sign = Sign.PLUS, eps = 1e-9)
    for (k in 0 until 3) {
        println("mode ${k - 1}: ${show(modes[2 * k])} ${show(modes[2 * k + 1])}")
    }
    try {
        Nufft.nufft1(points = points, strengths = strengths, nModes = 3, eps = 5.0)
    } catch (e: NufftException) {
        check(e.kind() == ErrorKind.INVALID_INPUT)
        println("${e.kind()} ${e.argument()}: ${e.reason()}")
    }
}
```

Output:

```
mode -1: 2.000000 0.000000
mode 0: 1.000000 1.000000
mode 1: 0.000000 0.000000
INVALID_INPUT eps: must be between the precision limit and 0.1
```

## Arrays and units

- Points are angles in radians. The period is 2 pi.
- A complex array holds pairs: `[re0, im0, re1, im1, ...]`.
- A variance array holds triples: `[var_re, var_im, covariance, ...]`.
- A point array for two or three dimensions holds rows: `[x0, y0, x1, y1, ...]`.
- `shape` is a `LongArray` with the number of modes on each axis. The last axis varies fastest.
- `eps` is the tolerance, from `1e-12` to `0.1` for `Double` and from `1e-5` to `0.1` for `Float`. The default is `1e-9` for `Double` and `1e-4f` for `Float`.
- `sign` is `Sign.MINUS` or `Sign.PLUS`. The default is `Sign.PLUS`. `modeOrder` is `ModeOrder.RISING` or `ModeOrder.FFT`. The default is `ModeOrder.RISING`.

## Results with a standard deviation

A function with `U` at the end also takes `stdStrengths` (the standard deviation of each value, as complex pairs) and `stdPoints` (the standard deviation of each point coordinate).
It returns `WithVariance` (or `WithVarianceF32` for `Float`). The field `values` holds the result. The field `variances` holds the variance of each result, as triples:
the variance of the real part, the variance of the imaginary part and the covariance.
The standard deviation of a real part is the square root of its variance.

For one complex value, `polar` gives `PolarValue` with the fields `amplitude`, `amplitudeStdDev`, `phase` (in radians) and `phaseStdDev`.
The standard deviation is a first-order estimate. It is not exact when the standard deviation is large against the value.
For a batch with `U`, the variances are for one vector.

## Errors

A bad input throws `NufftException`. It is the Java exception, and it is unchecked. The process does not stop.
It has `kind()` (an `ErrorKind`: `INVALID_INPUT`, `LENGTH`, `OVERFLOW`, `NULL_POINTER` or `INTERNAL`),
`argument()` (the name of the argument), `reason()`, `expected()` and `found()` (sizes, when the error is about a length).
The example above shows the line that a bad `eps` prints.

## Threads

The functions can be called from many threads at the same time. Each call uses its own memory and frees it before it returns.

## Functions

Names are the names of the C library in lowerCamelCase, without the prefix. `nufft1_2d` is `nufft12d`, and `nufft3_1d_u` is `nufft31dU`.
Each function has a `Double` form and a `Float` form (the `Float` form has the same name, with `FloatArray` and `Float` for the inputs). A function that gives variances ends with `U`.
Every function throws `NufftException` for a bad input. All arguments can be named.

| Function | Inputs | Result |
| --- | --- | --- |
| `nudft1Direct(points, strengths, nModes, sign)` | points in radians, complex strengths, number of modes | `DoubleArray`: the modes by direct sum (slow, exact; use it as a check) |
| `nudft1DirectU(points, strengths, stdStrengths, stdPoints, nModes, sign)` | as above, with standard deviations | `WithVariance` |
| `nudft2Direct(points, modes, sign)` | points in radians, complex modes | `DoubleArray`: one complex value for each point, by direct sum |
| `scratchLen(n, eps)` | number of modes, tolerance | `Long`: the size of the working memory in complex cells (the functions allocate it for you) |
| `nufft1(points, strengths, nModes, sign, eps)` | points in radians, complex strengths, number of modes, tolerance | `DoubleArray`: the modes, from `-nModes/2` upward |
| `nufft2(points, modes, sign, eps)` | points in radians, complex modes | `DoubleArray`: one complex value for each point |
| `nufft1U(points, strengths, stdStrengths, stdPoints, nModes, sign, eps)` | as `nufft1`, with standard deviations | `WithVariance` |
| `nufft2U(points, modes, stdStrengths, stdPoints, sign, eps)` | as `nufft2`, with standard deviations | `WithVariance` |
| `polar(re, im, varRe, varIm, covariance)` | a complex value and its variance | `PolarValue`: amplitude, amplitude standard deviation, phase in radians, phase standard deviation |
| `gridScratchLen2d(shape, eps)`, `gridScratchLen3d(shape, eps)` | shape, tolerance | `Long`: working memory in complex cells |
| `nufft12d`, `nufft13d` `(points, strengths, shape, sign, eps)` | point rows in radians, complex strengths, shape | `DoubleArray`: `shape[0] * shape[1] (* shape[2])` complex modes |
| `nufft22d`, `nufft23d` `(points, modes, shape, sign, eps)` | point rows, complex modes, shape | `DoubleArray`: one complex value for each point |
| `nufft12dU`, `nufft13dU`, `nufft22dU`, `nufft23dU` | as the plain form, plus `stdStrengths`, `stdPoints` before `shape` | `WithVariance` |
| `nufft3ScratchLen1d`, `nufft3ScratchLen2d`, `nufft3ScratchLen3d` `(points, targets, eps)` | point rows, target rows, tolerance | `Long`: working memory in complex cells |
| `nufft31d`, `nufft32d`, `nufft33d` `(points, strengths, targets, sign, eps)` | point rows, complex strengths, target frequency rows | `DoubleArray`: one complex value for each target |
| `nufft31dU`, `nufft32dU`, `nufft33dU` | as the plain form, plus `stdStrengths`, `stdPoints` before `targets` | `WithVariance` |
| `nufft1Batch(points, strengths, nModes, count, sign, eps, modeOrder)` | `count` vectors of strengths, one after the other | `DoubleArray`: `count` vectors of `nModes` modes |
| `nufft2Batch(points, modes, count, sign, eps, modeOrder)` | `count` vectors of modes | `DoubleArray`: `count` vectors with one value for each point |
| `nufft1BatchU`, `nufft2BatchU` | as the plain form, plus `stdStrengths`, `stdPoints` | `WithVariance` (the variances are for one vector) |

`ModeOrder.RISING` lists modes from the most negative one. `ModeOrder.FFT` starts at mode 0 and puts the negative modes last.
For the arguments in the C library that give sizes and memory (`n_out`, `scratch`, `order_buf` and the like) the functions use the array lengths and allocate the memory themselves.

## Functions without a Kotlin function

Every function of the C header has a Kotlin function. This list is empty.
The file `kotlin/not-in-this-package.tsv` lists each C function that the Java package does not have, with the reason. It has no entry now.

## Release notes

- First version: All functions of the C library, `Double` and `Float` forms, replay tests of the repository fixtures.

## Source

https://github.com/ricemath/ricemath-nufft/tree/main/kotlin

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
