# Perl NUFFT bindings

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md)

`Math::RiceMath::Nufft` binds the C library with FFI::Platypus.
The full reference and example are in [docs/perl.md](../docs/perl.md).

| Function | Rule |
|---|---|
| `nufft_grid_scratch_len($shape, $eps)` | Returns the scratch length for a shape with two or three axes. This binds `grid_scratch_len_2d` and `grid_scratch_len_3d`. |
| `nufft3_scratch_len($points, $targets, $eps)` | Returns the type 3 scratch length in one, two or three dimensions. |
| `nufft3($points, $strengths, $targets, $sign, $eps, $out, $scratch)` | Transforms sources to arbitrary target frequencies. |
| `nufft3_u($points, $strengths, $targets, $std_dev, $sign, $eps, $buffers, $scratch)` | Returns the same values and their variance. |

For two or three dimensions, give one coordinate row per source and per target.
Each row must have the same width, from one to three.
For one dimension, flat lists also work.
An empty set takes its dimension from the other set. Two empty sets use one dimension.
The `_f32` twins use C `float` values.

`$strengths` holds `[re, im]` pairs. `$std_dev` has `strengths` and `points` keys.
Position deviations have one row per source, or one row for all sources.
`$buffers` has `out` and `variance` keys. Each variance is `[re, im, covariance]`.
The caller supplies each output and scratch list at its required length. A scratch argument can also be a plain count: the function then makes the packed buffer itself and copies nothing back, which keeps large scratch small.
Errors throw a `Math::RiceMath::Nufft::Error` object. Invalid row widths throw a Perl error.

The replay tests run with `prove -I perl/lib -r perl/t`.
Set `RICEMATH_NUFFT_LIB` to the built C library and `RICEMATH_NUFFT_RESULTS` to the
output of the fixture-results example. `t/04-targets.t` reads the saved API rows
from `tests/data/plain_api.tsv` and their inputs from `tests/plain_api.rs`.

## Release notes

There is no release yet. See [CHANGELOG.md](https://github.com/ricemath/ricemath-nufft/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
