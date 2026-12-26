# ricemath-nufft for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#vb)

Fast Fourier transforms for points that are not evenly spaced. You choose the accuracy.
The library can also give the variance of each result when you give the uncertainty of the values or of the points.

## What it does

- Type 1: values at scattered points in, evenly spaced Fourier modes out (`nufft1`, `nufft12d`, `nufft13d`).
- Type 2: Fourier modes in, values at scattered points out (`nufft2`, `nufft22d`, `nufft23d`).
- Type 3: scattered points to scattered frequencies (`nufft31d`, `nufft32d`, `nufft33d`).
- Batches: many data vectors with the same points (`nufft1Batch`, `nufft2Batch`).
- Direct sums (`nudft1Direct`, `nudft2Direct`) to check a result.
- Uncertainty: each function has a form with `U` at the end that gives the variances too.
- `polar` turns a complex value and its variance into amplitude and phase.

Each method is in the class `com.ricemath.nufft.Nufft`. Each method has a `double` form and a `float` form (single precision).

## Install

You need Java 22 or later. The library calls the C library `ricemath_nufft_capi` with the Foreign Function and Memory API.
It uses no JNI and no other package.

The package is not on Maven Central yet. Until then, build it from the source. You need a copy of this repository, the Rust toolchain and a JDK 22 or later.

1. Build the C library:

   ```
   cargo build --release -p ricemath-nufft-capi
   ```

2. Compile the classes:

   ```
   mkdir -p target/java/classes
   javac --release 22 -d target/java/classes $(find java/src/main/java -name '*.java')
   ```

3. Make the jar:

   ```
   jar --create --file target/java/ricemath-nufft.jar -C target/java/classes .
   ```

4. Put the jar on your class path. Start Java with `--enable-native-access=ALL-UNNAMED` and set the system property that names the C library:

   ```
   java --enable-native-access=ALL-UNNAMED -Dricemath.nufft.lib=target/release/libricemath_nufft_capi.so -cp target/java/ricemath-nufft.jar:. YourMain
   ```

When the package is on Maven Central, this command installs it:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-nufft</artifactId>
  <version>VERSION</version>
</dependency>
```

Gradle (Groovy):

```groovy
implementation 'com.ricemath:ricemath-nufft:VERSION'
```

Gradle (Kotlin):

```kotlin
implementation("com.ricemath:ricemath-nufft:VERSION")
```

Use the version of `Cargo.toml` for `VERSION`. The jar then holds the C library, so you install no C library. Start Java with `--enable-native-access=ALL-UNNAMED`.

### Platforms

The jar holds the library for these platforms, in `native/<os>-<arch>/`:

- `linux-x86_64`
- `linux-aarch64`
- `macos-x86_64`
- `macos-aarch64`
- `windows-x86_64`

The loader copies the file for your platform to a private temporary folder, loads it and removes it when the process ends.
The loader tries, in this order: the system property `ricemath.nufft.lib`, the environment variable `RICEMATH_NUFFT_LIB`,
the copy in the jar, then the system library path.
The file name is `libricemath_nufft_capi.so` on Linux, `libricemath_nufft_capi.dylib` on macOS and `ricemath_nufft_capi.dll` on Windows.
For a platform that the jar does not hold, the error names the platform and the property `ricemath.nufft.lib`.

If no library loads, the exception names the property `ricemath.nufft.lib` and the file name that it expected.

## Example

```java
package com.ricemath.nufft;

public final class Example {
    public static void main(String[] args) {
        double[] points = {0.0, Math.PI / 2};
        double[] strengths = {1.0, 0.0, 0.0, 1.0}; // 1 and i
        double[] modes = Nufft.nufft1(points, strengths, 3, Sign.PLUS, 1e-9);
        for (int k = 0; k < 3; k++) {
            System.out.printf("mode %d: %.6f %.6f%n", k - 1, Math.round(modes[2 * k] * 1e6) / 1e6,
                Math.round(modes[2 * k + 1] * 1e6) / 1e6);
        }
    }
}
```

Output:

```
mode -1: 2.000000 0.000000
mode 0: 1.000000 1.000000
mode 1: 0.000000 0.000000
```

## Arrays and units

- Points are angles in radians. The period is 2 pi.
- A complex array holds pairs: `{re0, im0, re1, im1, ...}`.
- A variance array holds triples: `{var_re, var_im, covariance, ...}`.
- A point array for two or three dimensions holds rows: `{x0, y0, x1, y1, ...}`.
- `shape` is a `long[]` with the number of modes on each axis. The last axis varies fastest.
- `eps` is the tolerance, from `1e-12` to `0.1` for `double` and from `1e-5` to `0.1` for `float`.
- `Sign.MINUS` and `Sign.PLUS` give the sign of the exponent.
- A method with `U` at the end also takes `stdStrengths` (the standard deviation of each value, as complex pairs)
  and `stdPoints` (the standard deviation of each point coordinate). It returns a `WithVariance` record with `values` and `variances`.

## Errors

A bad input throws `NufftException`. It is an unchecked exception. The process does not stop.
It has `kind()` (an `ErrorKind`: `INVALID_INPUT`, `LENGTH`, `OVERFLOW`, `NULL_POINTER` or `INTERNAL`),
`argument()` (the name of the argument), `reason()`, `expected()` and `found()` (sizes, when the error is about a length).

```java
Nufft.nufft1(points, strengths, 3, Sign.PLUS, 5.0);
```

Output of `e.kind() + " " + e.argument() + ": " + e.reason()` in the catch block:

```
INVALID_INPUT eps: must be between the precision limit and 0.1
```

## Threads

The methods can be called from many threads at the same time. Each call uses its own memory and frees it before it returns.

## Functions

Names are the names of the C library in lowerCamelCase, without the prefix. `nufft1_2d` is `nufft12d`, and `nufft3_1d_u` is `nufft31dU`.
Each function has a `double` form and a `float` form. A function that gives variances ends with `U`.
Every function throws `NufftException` for a bad input.

| Method | Inputs | Result |
| --- | --- | --- |
| `nudft1Direct(points, strengths, nModes, sign)` | points in radians, complex strengths, number of modes | `double[]`: the modes by direct sum (slow, exact; use it as a check) |
| `nudft1DirectU(points, strengths, stdStrengths, stdPoints, nModes, sign)` | as above, with standard deviations | `WithVariance` |
| `nudft2Direct(points, modes, sign)` | points in radians, complex modes | `double[]`: one complex value for each point, by direct sum |
| `scratchLen(n, eps)` | number of modes, tolerance | `long`: the size of the working memory in complex cells (the Java methods allocate it for you) |
| `nufft1(points, strengths, nModes, sign, eps)` | points in radians, complex strengths, number of modes, tolerance | `double[]`: the modes, from `-nModes/2` upward |
| `nufft2(points, modes, sign, eps)` | points in radians, complex modes | `double[]`: one complex value for each point |
| `nufft1U(points, strengths, stdStrengths, stdPoints, nModes, sign, eps)` | as `nufft1`, with standard deviations | `WithVariance` |
| `nufft2U(points, modes, stdStrengths, stdPoints, sign, eps)` | as `nufft2`, with standard deviations | `WithVariance` |
| `polar(re, im, varRe, varIm, covariance)` | a complex value and its variance | `PolarValue`: amplitude, amplitude standard deviation, phase in radians, phase standard deviation |
| `gridScratchLen2d(shape, eps)`, `gridScratchLen3d(shape, eps)` | shape, tolerance | `long`: working memory in complex cells |
| `nufft12d`, `nufft13d` `(points, strengths, shape, sign, eps)` | point rows in radians, complex strengths, shape | `double[]`: `shape[0] * shape[1] (* shape[2])` complex modes |
| `nufft22d`, `nufft23d` `(points, modes, shape, sign, eps)` | point rows, complex modes, shape | `double[]`: one complex value for each point |
| `nufft12dU`, `nufft13dU`, `nufft22dU`, `nufft23dU` | as the plain form, plus `stdStrengths`, `stdPoints` before `shape` | `WithVariance` |
| `nufft3ScratchLen1d`, `nufft3ScratchLen2d`, `nufft3ScratchLen3d` `(points, targets, eps)` | point rows, target rows, tolerance | `long`: working memory in complex cells |
| `nufft31d`, `nufft32d`, `nufft33d` `(points, strengths, targets, sign, eps)` | point rows, complex strengths, target frequency rows | `double[]`: one complex value for each target |
| `nufft31dU`, `nufft32dU`, `nufft33dU` | as the plain form, plus `stdStrengths`, `stdPoints` before `targets` | `WithVariance` |
| `nufft1Batch(points, strengths, nModes, count, sign, eps, modeOrder)` | `count` vectors of strengths, one after the other | `double[]`: `count` vectors of `nModes` modes |
| `nufft2Batch(points, modes, count, sign, eps, modeOrder)` | `count` vectors of modes | `double[]`: `count` vectors with one value for each point |
| `nufft1BatchU`, `nufft2BatchU` | as the plain form, plus `stdStrengths`, `stdPoints` | `WithVariance` (the variances are for one vector) |

`ModeOrder.RISING` lists modes from the most negative one. `ModeOrder.FFT` starts at mode 0 and puts the negative modes last.
For the arguments in the C library that give sizes and memory (`n_out`, `scratch`, `order_buf` and the like) the Java methods use the array lengths and allocate the memory themselves.

## Functions without a Java method

Every function of the C header has a Java method. This list is empty.
The C library has no callback, so no function needs a callback interface.

## Release notes

- Unreleased: first version. All functions of the C library, `double` and `float` forms, replay tests of the repository fixtures.

## Source

https://github.com/ricemath/ricemath-nufft/tree/main/java

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
