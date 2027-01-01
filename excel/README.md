# Excel Office.js add-in

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md)

The add-in uses the namespace `NUFFT`. See [the Excel guide](../docs/excel.md)
for arguments, errors, installation and examples.

## Shared function names

The C dimension-specific functions use these Excel names. No extra wrapper is needed.

| C function              | Excel name                     | Dimension input         |
| ----------------------- | ------------------------------ | ----------------------- |
| `grid_scratch_len_2d`   | `NUFFT.NUFFT_GRID_SCRATCH_LEN` | shape has two entries   |
| `grid_scratch_len_3d`   | `NUFFT.NUFFT_GRID_SCRATCH_LEN` | shape has three entries |
| `nufft3_1d`             | `NUFFT.NUFFT3`                 | dimension is 1          |
| `nufft3_1d_u`           | `NUFFT.NUFFT3_u`               | dimension is 1          |
| `nufft3_2d`             | `NUFFT.NUFFT3`                 | dimension is 2          |
| `nufft3_2d_u`           | `NUFFT.NUFFT3_u`               | dimension is 2          |
| `nufft3_3d`             | `NUFFT.NUFFT3`                 | dimension is 3          |
| `nufft3_3d_u`           | `NUFFT.NUFFT3_u`               | dimension is 3          |
| `nufft3_scratch_len_1d` | `NUFFT.NUFFT3_SCRATCH_LEN`     | dimension is 1          |
| `nufft3_scratch_len_2d` | `NUFFT.NUFFT3_SCRATCH_LEN`     | dimension is 2          |
| `nufft3_scratch_len_3d` | `NUFFT.NUFFT3_SCRATCH_LEN`     | dimension is 3          |

The uncertain form returns five columns: real, imaginary, variance of real,
variance of imaginary and covariance. Scratch lengths count complex values.
The replay test uses the generated fixture rows in `tests/fixtures/values.tsv`.
It checks all three type 3 dimensions and both grid dimensions against the wasm wrapper.

## Release notes

See [the release notes](../CHANGELOG.md).

---

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
