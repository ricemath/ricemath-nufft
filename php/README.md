# ricemath-nufft for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-nufft/blob/main/blood/README.md)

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

All methods are static methods of the class `RiceMath\Nufft\Nufft`. Each method has a `double` form and a `float` form (single precision): give `true` as the last argument for the `float` form.

## Install

You need PHP 8.2 or later with the extension `ffi`. The package calls the C library `ricemath_nufft_capi` with FFI. It needs no other package.
The package is not on Packagist. Build it from the source:

1. Copy the `php/` folder of this repository to your project, for example to `vendor-local/ricemath-nufft/`.

2. Build the C library. You need the Rust toolchain:

   ```
   cargo build --release -p ricemath-nufft-capi
   ```

3. Tell Composer where the package is. In the `composer.json` of your project add a path repository, and then require the package:

   ```json
   {
       "repositories": [
           { "type": "path", "url": "vendor-local/ricemath-nufft" }
       ],
       "require": {
           "ricemath/nufft": "*"
       }
   }
   ```

   Then run `composer update ricemath/nufft`. Without Composer, use `require 'php/src/autoload.php';` instead of the autoload file of Composer.

4. Tell the package where the C library is. It looks, in this order, at: the environment variable `RICEMATH_NUFFT_LIB` (the full path of the file), the folder `php/lib/` of the package, then the system search of your operating system.
   The file name is `libricemath_nufft_capi.so` on Linux, `libricemath_nufft_capi.dylib` on macOS and `ricemath_nufft_capi.dll` on Windows.
   If no library loads, the exception names each place that it tried.

### ffi.enable and a web server

The setting `ffi.enable` of PHP has three values. The default is `preload`: FFI works in the command line, but in a web server it works only in a file that PHP preloads.
For a command line program the default is enough. To use the package in a web server (PHP-FPM or Apache), choose one of these:

- Set `ffi.enable=true` in `php.ini`. Then FFI works in all code. Do this only on a server where you trust all PHP code.
- Keep `ffi.enable=preload` and set `opcache.preload` to a file that loads the package, for example a file that calls `RiceMath\Nufft\Library::ffi()`. The package loads the C library in that file, and your requests then use the loaded library.

For a test on the command line, you can start PHP with `php -d ffi.enable=1`.

## Example

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\Nufft\Nufft;
use RiceMath\Nufft\Sign;

$points = [0.0, M_PI / 2];
$strengths = [1.0, 0.0, 0.0, 1.0]; // 1 and i
$modes = Nufft::nufft1($points, $strengths, 3, Sign::Plus, 1e-9);
for ($k = 0; $k < 3; $k++) {
    printf(
        "mode %d: %.6f %.6f\n",
        $k - 1,
        round($modes[2 * $k], 6) + 0.0,
        round($modes[2 * $k + 1], 6) + 0.0,
    );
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
- A complex array is a flat list of pairs: `[re0, im0, re1, im1, ...]`.
- A variance array is a flat list of triples: `[var_re, var_im, covariance, ...]`.
- A point array for two or three dimensions is a flat list of rows: `[x0, y0, x1, y1, ...]`.
- `$shape` is a list of integers with the number of modes on each axis. The last axis varies fastest.
- `$eps` is the tolerance, from `1e-12` to `0.1` for `double` and from `1e-5` to `0.1` for `float`.
- `Sign::Minus` and `Sign::Plus` give the sign of the exponent.
- `ModeOrder::Rising` lists modes from the most negative one. `ModeOrder::Fft` starts at mode 0 and puts the negative modes last.
- A PHP `float` is a double. The `float` form of a function reads your numbers as single precision and gives them back as PHP floats.

## Results with a standard deviation

A method with `U` at the end also takes `$stdStrengths` (the standard deviation of each value, as complex pairs) and `$stdPoints` (the standard deviation of each point coordinate).
It returns a `WithVariance` object. Its property `values` is the result, as a complex array. Its property `variances` holds one triple (variance of the real part, variance of the imaginary part, covariance) for each value.
A variance is the square of a standard deviation, in the unit of the result squared.

`Nufft::polar($re, $im, $varRe, $varIm, $covariance)` turns one value and its variance triple into a `PolarValue` object. It has `amplitude`, `amplitudeStdDev`, `phase` (radians) and `phaseStdDev` (radians).
The standard deviation of the amplitude and of the phase is the note on the quality of the result: a large value means that the amplitude or the phase is not well known.

## Errors

A bad input throws `RiceMath\Nufft\NufftException`. The process does not stop.
It has these read-only properties: `kind` (an `ErrorKind`: `InvalidInput`, `Length`, `Overflow`, `NullPointer`, `Internal`, or `Library` when the C library did not load), `argument` (the name of the argument), `reason`, `expected` and `found` (sizes, when the error is about a length).

```php
try {
    Nufft::nufft1($points, $strengths, 3, Sign::Plus, 5.0);
} catch (NufftException $e) {
    echo $e->kind->name, ' ', $e->argument, ': ', $e->reason, "\n";
}
```

Output:

```
InvalidInput eps: must be between the precision limit and 0.1
```

## Functions

Names are the names of the C library in lowerCamelCase, without the prefix. `nufft1_2d` is `nufft12d`, and `nufft3_1d_u` is `nufft31dU`.
Every method has a `double` form and a `float` form (last argument `true`). Every method throws `NufftException` for a bad input. The last argument `$single` is not in the table.

| Method | Inputs | Result |
| --- | --- | --- |
| `nudft1Direct($points, $strengths, $nModes, $sign)` | points in radians, complex strengths, number of modes | list: the modes by direct sum (slow, exact; use it as a check) |
| `nudft1DirectU($points, $strengths, $stdStrengths, $stdPoints, $nModes, $sign)` | as above, with standard deviations | `WithVariance` |
| `nudft2Direct($points, $modes, $sign)` | points in radians, complex modes | list: one complex value for each point, by direct sum |
| `scratchLen($n, $eps)` | number of modes, tolerance | int: the size of the working memory in complex cells (the methods allocate it for you) |
| `nufft1($points, $strengths, $nModes, $sign, $eps)` | points in radians, complex strengths, number of modes, tolerance | list: the modes, from `-nModes/2` upward |
| `nufft2($points, $modes, $sign, $eps)` | points in radians, complex modes, tolerance | list: one complex value for each point |
| `nufft1U($points, $strengths, $stdStrengths, $stdPoints, $nModes, $sign, $eps)` | as `nufft1`, with standard deviations | `WithVariance` |
| `nufft2U($points, $modes, $stdStrengths, $stdPoints, $sign, $eps)` | as `nufft2`, with standard deviations | `WithVariance` |
| `polar($re, $im, $varRe, $varIm, $covariance)` | a complex value and its variance | `PolarValue`: amplitude, amplitude standard deviation, phase in radians, phase standard deviation in radians |
| `gridScratchLen2d($shape, $eps)`, `gridScratchLen3d($shape, $eps)` | shape, tolerance | int: working memory in complex cells |
| `nufft12d`, `nufft13d` `($points, $strengths, $shape, $sign, $eps)` | point rows in radians, complex strengths, shape, tolerance | list: `shape[0] * shape[1] (* shape[2])` complex modes |
| `nufft22d`, `nufft23d` `($points, $modes, $shape, $sign, $eps)` | point rows in radians, complex modes, shape, tolerance | list: one complex value for each point |
| `nufft12dU`, `nufft13dU`, `nufft22dU`, `nufft23dU` | as the plain form, plus `$stdStrengths`, `$stdPoints` before `$shape` | `WithVariance` |
| `nufft3ScratchLen1d`, `nufft3ScratchLen2d`, `nufft3ScratchLen3d` `($points, $targets, $eps)` | point rows, target rows, tolerance | int: working memory in complex cells |
| `nufft31d`, `nufft32d`, `nufft33d` `($points, $strengths, $targets, $sign, $eps)` | point rows in radians, complex strengths, target frequency rows, tolerance | list: one complex value for each target |
| `nufft31dU`, `nufft32dU`, `nufft33dU` | as the plain form, plus `$stdStrengths`, `$stdPoints` before `$targets` | `WithVariance` |
| `nufft1Batch($points, $strengths, $nModes, $count, $sign, $eps, $modeOrder)` | `$count` vectors of strengths, one after the other | list: `$count` vectors of `$nModes` modes |
| `nufft2Batch($points, $modes, $count, $sign, $eps, $modeOrder)` | `$count` vectors of modes | list: `$count` vectors with one value for each point |
| `nufft1BatchU($points, $strengths, $stdStrengths, $stdPoints, $nModes, $count, $sign, $eps, $modeOrder)` | as `nufft1Batch`, plus standard deviations | `WithVariance` (the variances are for one vector) |
| `nufft2BatchU($points, $modes, $stdStrengths, $stdPoints, $count, $sign, $eps, $modeOrder)` | as `nufft2Batch`, plus standard deviations | `WithVariance` (the variances are for one vector) |

For the arguments of the C library that give sizes and memory (`n_out`, `scratch`, `order_buf` and the like) the PHP methods use the array lengths and allocate the memory themselves.

Every function of the C headers has a PHP method. The file `php/not-in-this-package.tsv` lists the functions that have none. It is empty.

## Function details

Each section gives the plain words of the function and its name in PHP.

Not in this language: `Plan1::new`, `Plan1::set_points`, `Plan1::execute1`, `Plan1::execute2`, `Plan1::execute1_u`, `Plan1::execute2_u`.

The PHP package has no plan object. Each call makes its own working memory.

### nudft1_direct

**In plain words:** Adds up the waves at your scattered points the slow, exact way. Use it to check a fast result, or when you have only a few points.

In PHP: `Nufft::nudft1Direct`.

### nudft1_direct_u

**In plain words:** The same slow, exact sum as [nudft1_direct](#nudft1_direct), plus the uncertainty of each output. Use it when you want to know how sure each mode is.

In PHP: `Nufft::nudft1DirectU`.

### nudft2_direct

**In plain words:** Finds the wave sum at your scattered points from evenly numbered modes, the slow and exact way. Use it to check [nufft2](#nufft2).

In PHP: `Nufft::nudft2Direct`.

### polar

**In plain words:** Turns a complex result and its variance into an amplitude and a phase, each with its uncertainty. Use it after a `_u` function.

In PHP: `Nufft::polar`.

### nufft_scratch_len

**In plain words:** Tells you how many working cells to give to the one-dimensional fast functions. Call it before [nufft1](#nufft1) or [nufft2](#nufft2).

In PHP: `Nufft::scratchLen`.

### nufft1

**In plain words:** Fast version of [nudft1_direct](#nudft1_direct). It turns values at scattered points into evenly numbered Fourier modes, to the accuracy `eps` that you choose.

In PHP: `Nufft::nufft1`.

### nufft2

**In plain words:** Fast version of [nudft2_direct](#nudft2_direct). It finds the wave sum at scattered points from evenly numbered modes, to the accuracy `eps`.

In PHP: `Nufft::nufft2`.

### nufft1_u

**In plain words:** [nufft1](#nufft1) plus the uncertainty of each mode. Use it when your strengths or your point positions are measured values with errors.

In PHP: `Nufft::nufft1U`.

### nufft2_u

**In plain words:** [nufft2](#nufft2) plus the uncertainty of each output value. Use it when the modes or the point positions are measured values with errors.

In PHP: `Nufft::nufft2U`.

### nufft_grid_scratch_len

**In plain words:** Tells you how many working cells to give to the two- and three-dimensional fast functions. Call it before any grid function.

In PHP: `Nufft::gridScratchLen2d`, `Nufft::gridScratchLen3d`.

### nufft1_2d

**In plain words:** The type 1 transform for points in a plane. It turns values at scattered points `(x, y)` into a two-dimensional block of Fourier modes.

In PHP: `Nufft::nufft12d`, `Nufft::nufft13d`.

### nufft1_2d_u

**In plain words:** [nufft1_2d](#nufft1_2d) plus the uncertainty of each mode. Use it when strengths or positions are measured values with errors.

In PHP: `Nufft::nufft12dU`, `Nufft::nufft13dU`.

### nufft2_2d

**In plain words:** The type 2 transform for points in a plane. It finds the wave sum at scattered points `(x, y)` from a two-dimensional block of modes.

In PHP: `Nufft::nufft22d`, `Nufft::nufft23d`.

### nufft2_2d_u

**In plain words:** [nufft2_2d](#nufft2_2d) plus the uncertainty of each output value.

In PHP: `Nufft::nufft22dU`, `Nufft::nufft23dU`.

### nufft1_3d

**In plain words:** The type 1 transform for points in space. It turns values at scattered points `(x, y, z)` into a three-dimensional block of Fourier modes.

In PHP: `Nufft::nufft13d`.

### nufft1_3d_u

**In plain words:** [nufft1_3d](#nufft1_3d) plus the uncertainty of each mode.

In PHP: `Nufft::nufft13dU`.

### nufft2_3d

**In plain words:** The type 2 transform for points in space. It finds the wave sum at scattered points `(x, y, z)` from a three-dimensional block of modes.

In PHP: `Nufft::nufft23d`.

### nufft2_3d_u

**In plain words:** [nufft2_3d](#nufft2_3d) plus the uncertainty of each output value.

In PHP: `Nufft::nufft23dU`.

### nufft3_scratch_len

**In plain words:** Tells you how many working cells to give to [nufft3](#nufft3) and [nufft3_u](#nufft3_u).

In PHP: `Nufft::nufft3ScratchLen1d`, `Nufft::nufft3ScratchLen2d`, `Nufft::nufft3ScratchLen3d`.

### nufft3

**In plain words:** Adds up waves at scattered points and gives the result at any frequencies you choose. Use it when neither the points nor the frequencies are on a grid.

In PHP: `Nufft::nufft31d`, `Nufft::nufft32d`, `Nufft::nufft33d`.

### nufft3_u

**In plain words:** [nufft3](#nufft3) plus the uncertainty of each output. Use it when the strengths or the source positions are measured values.

In PHP: `Nufft::nufft31dU`, `Nufft::nufft32dU`, `Nufft::nufft33dU`.

### nufft1_batch

**In plain words:** Runs the type 1 transform on many strength vectors that share the same points. Use it to save time when only the data changes.

In PHP: `Nufft::nufft1Batch`.

### nufft2_batch

**In plain words:** Runs the type 2 transform on many mode vectors that share the same points.

In PHP: `Nufft::nufft2Batch`.

### nufft1_batch_u

**In plain words:** [nufft1_batch](#nufft1_batch) with the uncertainty of each mode. One uncertainty list serves all vectors.

In PHP: `Nufft::nufft1BatchU`.

### nufft2_batch_u

**In plain words:** [nufft2_batch](#nufft2_batch) with the uncertainty of each output. One uncertainty list serves all vectors. It works only with `Rising` order.

In PHP: `Nufft::nufft2BatchU`.

## Release notes

- Unreleased: first version. All functions of the C library, `double` and `float` forms, replay tests of the repository fixtures.

## Source

https://github.com/ricemath/ricemath-nufft/tree/main/php

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
