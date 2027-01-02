# ricemath-nufft for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-nufft/blob/main/blood/README.md)

The Go package `nufft` adds up waves at points that are not evenly spaced. It is written in Go and uses the standard library only. It has `float32` and `float64` forms of each function.

## Install

There is no release yet. Use the folder `go/` of the repository. See [INSTALL.md](INSTALL.md).

## Functions

See [the Go page](../docs/go.md) for each function and a complete program with its printed output.
See [the function page](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/functions.md) for plain-word explanations.

## Calls and errors

Use `Nufft1`, `Nufft2` and `Nufft3` for fast transforms.
Use `Nudft1Direct` and `Nudft2Direct` for direct sums.
Grid calls cover two and three dimensions.
Use `Plan1` or `Nufft1Batch` and `Nufft2Batch` to reuse points.
The `U` forms propagate uncertainties; `NewPolar` returns amplitude and phase.
Scratch length functions size the caller's work buffers.

For type 3, the same Go function handles one, two or three dimensions.
Each point and target is a slice with one coordinate per axis.
The C header names map to Go as follows:

| C header name without `rm_nufft_` | Go name |
|---|---|
| `nufft3_1d`, `nufft3_2d`, `nufft3_3d` | `Nufft3` |
| `nufft3_1d_u`, `nufft3_2d_u`, `nufft3_3d_u` | `Nufft3U` |
| `nufft3_scratch_len_1d`, `nufft3_scratch_len_2d`, `nufft3_scratch_len_3d` | `Nufft3ScratchLen` |

These calls support `float32` and `float64`.
The `cgo` package exposes the C calls with the same Go value types.

`InvalidInputError` maps Rust `InvalidInput`; its fields are `Name` and `Reason`.
`LengthError` maps Rust `Length`; its fields are `Name`, `Expected` and `Found`.
`OverflowError` maps Rust `Overflow`; its field is `Function`.
Use `errors.Is` with `ErrInvalidInput`, `ErrLength` or `ErrOverflow` to test a kind.
Use `errors.As` to read the fields.
The legacy `WriteError` has no transform call that returns it.
The cgo layer maps invalid input, length and overflow to these same types.
Null and internal C failures return formatted Go errors with the C status name.
See [the Go page](../docs/go.md) for the full call list and precision limits.

## Release notes

There is no release yet. See [CHANGELOG.md](https://github.com/ricemath/ricemath-nufft/blob/main/go/CHANGELOG.md) for the changes of the Go package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
