# ricemath-nufft for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-nufft/blob/main/blood/README.md)

Fast Fourier transforms for points that are not evenly spaced. You choose the accuracy.
The library can also give the variance of each result when you give the uncertainty of the values or of the points.

## What it does

- Type 1: values at scattered points in, evenly spaced Fourier modes out (`nufft1`, `nufft1_2d`, `nufft1_3d`).
- Type 2: Fourier modes in, values at scattered points out (`nufft2`, `nufft2_2d`, `nufft2_3d`).
- Type 3: scattered points to scattered frequencies (`nufft3`, in 1, 2 or 3 dimensions).
- Batches: many data vectors with the same points (`nufft1_batch`, `nufft2_batch`).
- Direct sums (`nudft1_direct`, `nudft2_direct`) to check a result.
- Uncertainty: R has optional arguments, so there is no function with `_u` at the end.
  Give `std_dev` (the uncertainty of the values) or `point_std_dev` (the uncertainty of the points) to the plain function.
  The result is then a list with `values` and `variance`.
- `polar` turns a complex value and its variance into amplitude and phase.

## Install

You need R 4.0 or later, a C compiler and Rust (cargo). The package calls the C library `ricemath_nufft_capi`, which you build first.

Run these commands in a shell. They work in a fresh clone, from the first command to the last:

```bash
git clone https://github.com/ricemath/ricemath-nufft.git
cd ricemath-nufft
(cd capi && cargo build --release)
RM_NUFFT_LIBDIR="$PWD/target/release" RM_NUFFT_INCLUDE="$PWD/capi/include" R CMD INSTALL r
```

The first command downloads the source. The second builds the C library into `target/release`.
The third installs the R package. It tells the installer where the library and its header `ricemath_nufft.h` are.

Then load it with `library(ricemathnufft)`.
If the library is not in a system folder, set `LD_LIBRARY_PATH` (Linux), `DYLD_LIBRARY_PATH` (macOS) or `PATH` (Windows) to its folder when you start R.

## Example

```r
library(ricemathnufft)

points <- c(0, pi / 2)
strengths <- c(1, 1i)
modes <- nufft1(points, strengths, 3, sign = 1, eps = 1e-9)
print(round(modes, 6))
```

Output:

```
[1] 2+0i 1+1i 0+0i
```

The three values are the modes -1, 0 and 1.

## How to read an error

When the library rejects the input, the function stops with an R error. The R session goes on.
The error has the class `ricemath_nufft_error`. It has these fields: `kind` (`invalid_input`, `length`, `overflow`, `null_pointer` or `internal`),
`name` (the argument), `reason`, `expected` and `found`.

```r
e <- tryCatch(nufft1(c(0, 1), 1, 4), ricemath_nufft_error = function(e) e)
e$kind              # "length"
conditionMessage(e) # "strengths: wrong length"
```

## Functions

All points are angles in radians; they repeat every `2 pi`.
`sign` is -1 (the default) or 1, the sign of the exponent.
`eps` is the accuracy you ask for (default `1e-6`).
`precision` is 64 (the default) or 32 (single precision).
Complex values are R complex numbers; real numbers are accepted too.
Points of 2 and 3 dimensions are a matrix with one row for each point, or a vector with the last axis fastest.

- `nudft1_direct(points, strengths, modes, sign, std_dev, point_std_dev, precision)`:
  adds up the waves at your scattered points the slow, exact way. `modes` is the number of output modes. Mode `k` runs from `-modes %/% 2`. The result is a complex vector.
- `nudft2_direct(points, modes, sign, precision)`:
  finds the wave sum at your points from the modes, the slow and exact way. The result has one value for each point.
- `nufft1(points, strengths, modes, sign, eps, std_dev, point_std_dev, precision)`:
  the fast type 1 transform. The result has `modes` values.
- `nufft2(points, modes, sign, eps, std_dev, point_std_dev, precision)`:
  the fast type 2 transform. The result has one value for each point.
- `nufft1_2d`, `nufft1_3d` `(points, strengths, shape, sign, eps, std_dev, point_std_dev, precision)`:
  type 1 on a grid. `shape` is the number of modes of each axis, 2 or 3 numbers.
- `nufft2_2d`, `nufft2_3d` `(points, modes, shape, sign, eps, std_dev, point_std_dev, precision)`:
  type 2 from a grid of modes.
- `nufft3(points, strengths, targets, sign, eps, dimension, std_dev, point_std_dev, precision)`:
  type 3, from scattered points to scattered frequencies `targets`. `dimension` is 1, 2 or 3; it is found from `points` when you give a matrix.
- `nufft1_batch(points, strengths, modes, count, sign, eps, mode_order, std_dev, point_std_dev, precision)`
  and `nufft2_batch(points, modes, count, sign, eps, mode_order, std_dev, point_std_dev, precision)`:
  `count` data vectors with the same points. `mode_order` is `"rising"` (the default) or `"fft"`.
- `nufft_scratch_len(n, eps, precision)`, `nufft_grid_scratch_len(shape, eps, precision)`, `nufft3_scratch_len(points, targets, eps, dimension, precision)`:
  the size of the work memory that a transform needs. The package allocates it for you; use these functions only to see the size.
- `std_dev` and `point_std_dev`: not negative and finite. Give one value for all, or one for each point. With one of them, the result is `list(values, variance)`.
  `variance` is a matrix with the columns `re`, `im` and `covariance`.
- `polar(value, variance, precision)`: `value` is one complex number, `variance` is `c(var_re, var_im, covariance)`.
  The result has `amplitude`, `amplitude_std_dev`, `phase` (radians, -pi to pi) and `phase_std_dev`.
  It fails when the value is zero within its uncertainty.

## Functions without an R function

Every function of the C header has an R function. This list is empty.

## Release notes

- Unreleased: first version. All functions of the C library, `double` and `float` precision, tests that replay the fixtures of the repository.

## Source

https://github.com/ricemath/ricemath-nufft/tree/main/r



## Coverage

The dimension-specific C names use these R functions:

| C header function (without `rm_nufft_`) | R call |
|---|---|
| `grid_scratch_len_2d` | `nufft_grid_scratch_len(shape, eps, precision)` with `length(shape) = 2` |
| `grid_scratch_len_3d` | `nufft_grid_scratch_len(shape, eps, precision)` with `length(shape) = 3` |
| `nufft3_1d` | `nufft3(points, strengths, targets, dimension = 1)` |
| `nufft3_1d_u` | `nufft3(points, strengths, targets, dimension = 1, std_dev = sd, point_std_dev = psd)` |
| `nufft3_2d` | `nufft3(points, strengths, targets, dimension = 2)` |
| `nufft3_2d_u` | `nufft3(points, strengths, targets, dimension = 2, std_dev = sd, point_std_dev = psd)` |
| `nufft3_3d` | `nufft3(points, strengths, targets, dimension = 3)` |
| `nufft3_3d_u` | `nufft3(points, strengths, targets, dimension = 3, std_dev = sd, point_std_dev = psd)` |
| `nufft3_scratch_len_1d` | `nufft3_scratch_len(points, targets, dimension = 1)` |
| `nufft3_scratch_len_2d` | `nufft3_scratch_len(points, targets, dimension = 2)` |
| `nufft3_scratch_len_3d` | `nufft3_scratch_len(points, targets, dimension = 3)` |

The type 3 dimension is found from a matrix when `dimension` is absent.
Give `std_dev` or `point_std_dev` to select the uncertainty form.
R has no `_f32` form: a numeric vector holds 64-bit doubles.
Use `precision = 32L` to call the single precision C implementation.
See `docs/language-coverage.md`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
