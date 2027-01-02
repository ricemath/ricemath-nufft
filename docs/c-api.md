# C library

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-nufft/blob/main/blood/README.md)

The C library is the crate `capi/` (`ricemath-nufft-capi`). It has no state, no allocation and no thread-local data. No panic goes through the C boundary. All functions are safe to call from many threads, if the buffers are not shared.

## Build and link

```
cargo build --release --manifest-path capi/Cargo.toml
gcc -std=c99 -I capi/include prog.c target/release/libricemath_nufft_capi.a -ldl -lpthread -lm
```

The build gives `libricemath_nufft_capi.a` (static) and `libricemath_nufft_capi.so` (shared) in `target/release/`. The shared library names itself by its file name, not by the build folder, so a program finds it in a standard folder or through an rpath (`-Wl,-rpath,<folder>`) that points to the installed copy. The header is `capi/include/ricemath_nufft.h`. `tools/gen_capi.py` writes it from `capi/src/exports.rs`.

## Download a prebuilt archive

You do not need a Rust toolchain. A tag that starts with `v` or `c-v` makes a release. It has one archive for each platform and the file `SHA256SUMS.txt`.

1. Download the archive of your platform and `SHA256SUMS.txt` from the release.
2. Check it: `sha256sum -c --ignore-missing SHA256SUMS.txt`.
3. Unpack it. The folder `include/` has `ricemath_nufft.h`. The folder `lib/` has the shared and the static library. The licences are in the top folder.
4. Compile and link (Linux):

```
cc -std=c99 -I ricemath-nufft-capi-VERSION-TARGET/include prog.c ricemath-nufft-capi-VERSION-TARGET/lib/libricemath_nufft_capi.a -ldl -lpthread -lm
```

On Windows use the `.zip` archive. Link `ricemath_nufft_capi.dll.lib` and put the `.dll` next to the program.

| Platform | Target | Archive |
|---|---|---|
| Linux x86_64 | `x86_64-unknown-linux-gnu` | `.tar.gz` |
| Linux aarch64 | `aarch64-unknown-linux-gnu` | `.tar.gz` |
| macOS x86_64 | `x86_64-apple-darwin` | `.tar.gz` |
| macOS aarch64 | `aarch64-apple-darwin` | `.tar.gz` |
| Windows x86_64 | `x86_64-pc-windows-msvc` | `.zip` |
| Windows aarch64 | `aarch64-pc-windows-msvc` | `.zip` |

## Archives and processor levels

Take the normal archive. It runs on every processor of its platform and is the one we recommend. The archives with a level at the end of the name are for Linux x86_64 and Windows x86_64 only. They need a processor of that level. They give the same result bits as the normal archive: they are built with `-C target-feature=-fma`, so no fused multiply-add changes a bit. Each one is replayed on the fixtures before it is packed.

| Archive | Name ends with | Processor |
|---|---|---|
| Normal (recommended) | the target | any processor of the platform |
| Level 3 | `-x86-64-v3` | AVX2, BMI1, BMI2, FMA, MOVBE, F16C, LZCNT |
| Level 4 | `-x86-64-v4` | level 3 and AVX-512 F, BW, CD, DQ, VL |

The v4 archive is built on a machine that may have no v4. A builder without v4 does not run that archive, and it is then not replayed.

To see the level of a processor on Linux, run `ld.so --help | grep supported` (a line `x86-64-v4 (supported, searched)` is a match) or look for `avx512f` in `/proc/cpuinfo`. On Windows, use the tool CPU-Z or the command `wmic cpu get caption`, and look for AVX2 and AVX-512 in the name of your processor in the vendor documents.

A manual start of the workflow builds and tests the archives. It does not publish them.

## Names and types

- Each function is `rm_nufft_<name>` for `double` and `rm_nufft_<name>_f32` for `float`. The types are `rm_nufft_complex` (`re`, `im`), `rm_nufft_complex_variance` (`re`, `im`, `covariance`) and `rm_nufft_polar_value`. The `float` types end in `_f32`.
- A slice is a pointer and a length (the number of items). A null pointer with length 0 is an empty slice. Points of `D` axes are `n` rows of `D` values, one after the other; the length is `n`.
- Rust `usize` is `size_t`. The library has no 128-bit integer in its interface.
- A Rust function that is generic over the number of axes has one C function for each count: `nufft3` is `nufft3_1d`, `nufft3_2d` and `nufft3_3d`; `nufft_grid_scratch_len` is `grid_scratch_len_2d` and `grid_scratch_len_3d`; `nufft_scratch_len` is `scratch_len`. `shape` is a pointer to `D` values of `size_t`.
- `sign_flag` is `RM_NUFFT_SIGN_MINUS` (0) or `RM_NUFFT_SIGN_PLUS` (1). `mode_order` is `RM_NUFFT_ORDER_RISING` (0) or `RM_NUFFT_ORDER_FFT` (1).
- Angles and positions are in radians. Results of a transform are in the unit of the strengths.
- A function that needs a scratch buffer has a `..._scratch_len` function that returns the needed length (in complex items) through `out_len`.
- `Plan1` is a Rust object that borrows memory. It has no C object. Use `nufft1_batch` and `nufft2_batch`: they reuse the points for many vectors.

## Functions

| Function | Inputs | Result |
|---|---|---|
| `nudft1_direct`, `nudft2_direct` | points, strengths or modes, sign | the exact sum in `out` |
| `nufft1`, `nufft2` | points, strengths or modes, sign, `eps`, scratch | the fast transform in `out` |
| `nufft1_2d`, `nufft2_2d`, `nufft1_3d`, `nufft2_3d` | points, values, `shape`, sign, `eps`, scratch | the grid transform; the last axis varies fastest |
| `nufft3_1d`, `nufft3_2d`, `nufft3_3d` | points, strengths, targets, sign, `eps`, scratch | type 3 values at the targets |
| `nufft1_batch`, `nufft2_batch` | points, `count` vectors, sign, `eps`, `mode_order`, `order_buf`, scratch | `count` results, one after the other |
| `polar` | a value and its variance | amplitude, phase and their standard uncertainties |

Each fast transform and `nudft1_direct` has a second function with the suffix `_u`.
`nudft2_direct` has no uncertainty form; use `nufft2_u` instead. It takes `std_strengths` and `std_points` (pointer and length each) and a `variance` output. Values have the same bits as the function without `_u`.

## Uncertainties

- `std_strengths` has one standard uncertainty for each sample, in the unit of the sample, or one item for all samples. For complex samples it has `re` and `im`. The errors of two samples are independent.
- `std_points` has one standard uncertainty for each point (one row of `D` values), or one row for all points. It is in radians. Position uncertainties use the first derivative. A batch needs zeros.
- Each value is finite and not negative; if not, the status is invalid input and the detail names `std_dev` or `point_std_dev`.
- The variance of a complex output is `re`, `im` and `covariance`. A `std_dev` of zeros gives zero.
- `polar` gives an error at a value that is zero within its uncertainty.

## Errors

Each function returns an `int32_t`. 0 is success. The other values are `RM_NUFFT_INVALID_INPUT` (1), `RM_NUFFT_LENGTH` (2), `RM_NUFFT_OVERFLOW` (3), `RM_NUFFT_NULL_POINTER` (4) and `RM_NUFFT_INTERNAL` (5). The last argument is `rm_nufft_error *`, or NULL. It gets `kind`, `name` (the argument), `reason`, and for a length error `expected` and `found`. On an error the output buffers are unchanged.

Validation failures leave the value buffers unchanged.
An error in a later batch vector can leave earlier vectors in `out`.
After arithmetic overflow, output values are undefined.
Rust `InvalidInput`, `Length` and `Overflow` map to status values 1, 2 and 3.
A null required pointer maps to 4; a caught internal failure maps to 5.

## Example

This program prints the output in the block below.

```c
#include <stdio.h>

#include "ricemath_nufft.h"

#include "f32_calls.inc"

int main(void)
{
    const double points[2] = {0.0, 1.5707963267948966};
    const rm_nufft_complex strengths[2] = {{1.0, 0.0}, {0.0, 1.0}};
    rm_nufft_complex out[3];
    rm_nufft_error error;
    size_t k;
    int32_t status = rm_nufft_nudft1_direct(points, 2, strengths, 2, RM_NUFFT_SIGN_PLUS, out, 3,
                                            &error);
    if (status != RM_NUFFT_OK) {
        (void)printf("error %d: %s: %s\n", (int)status, error.name, error.reason);
        return 1;
    }
    for (k = 0; k < 3; k++) {
        (void)printf("mode %d: %.6f %.6f\n", (int)k - 1, out[k].re, out[k].im);
    }
    if (f32_replay() != 0) {
        (void)printf("f32 replay failed\n");
        return 1;
    }
    return 0;
}
```

Output:

```text
mode -1: 2.000000 0.000000
mode 0: 1.000000 1.000000
mode 1: 0.000000 0.000000
```

## Number types


Plain functions take `double`. Functions with `_f32` take and give `float`.
Use a value that fits in `float` before a call. A larger finite `double`
converted to `float` can become infinity. Invalid accuracy values are errors.

The scalar `rm_nufft_scratch_len_ratio` takes `rm_ratio { num, den }`.
It rounds a non-integral ratio once to `double`. A zero denominator is an error.
An integral ratio that `double` cannot hold exactly is an error.
The output is an exact `rm_ratio` with denominator 1.
A result whose numerator does not fit in `int64_t` is an overflow error.

`rm_nufft_scratch_len_i64` takes `int64_t` for its real input.
C changes an `int64_t` to `double` with no message, even above 2^53.
This form checks the integer first. An `int32_t` goes into it with no loss.
The accuracy must be between 0 and 1, so an integer accuracy is always an error.

Examples (each call returns a status and writes the output only on success):

```c
size_t length;
rm_ratio exact;
rm_nufft_scratch_len(16, 1e-9, &length, NULL);
rm_nufft_scratch_len_f32(16, 1e-4f, &length, NULL);
rm_nufft_scratch_len_ratio(16, (rm_ratio){1, 1000000000}, &exact, NULL);
rm_nufft_scratch_len_i64(16, 1, &exact, NULL);
```

The first call writes `32`. The second call writes `32`.
The third call writes `{32, 1}`. The last call returns
`RM_NUFFT_INVALID_INPUT` and leaves `exact` unchanged.

### Forms that the C binding cannot carry

All listed functions have their `f32` form. The following groups have no C
ratio or integer form. Their present binding has no conversion buffer for
ratio arrays or structures. Conversion would need storage that the library
cannot allocate. Existing floating buffers retain their types.

| Functions in the shared list | Reason |
|---|---|
| `nudft1_direct`, `nudft2_direct`, `nufft1`, `nufft2` | No conversion buffer for point arrays and complex values. |
| `nufft1_2d`, `nufft2_2d`, `nufft1_3d`, `nufft2_3d` | No conversion buffer for point arrays and complex values. |
| `nufft1_batch`, `nufft2_batch` | No conversion buffer for point arrays, complex values, and batch setup. |
| `nufft_grid_scratch_len` | Ratio and integer forms are absent from the shared list; the const dimension is not retained. |
| `nufft3_scratch_len`, `nufft3` | Ratio and integer forms are absent from the shared list; the const dimension is not retained. |
| `polar` | Ratio and integer forms are absent from the shared list; inputs are complex values and a covariance structure. |

## Release notes

The C library has the version of the Rust crate. See [CHANGELOG.md](https://github.com/ricemath/ricemath-nufft/blob/main/CHANGELOG.md).

## Technical notes

The gate fails when the committed header differs.

The gate builds and runs the example program and compares its output with the Example section.

### Fixture results file

The program `wasm/examples/fixture_results.rs` prints the results of the Rust core for the rows of `tests/fixtures/values.tsv`. The replay rows of the other languages compare their result bits with this file.

Run it from the repository root: `cargo run --offline --locked --quiet -p ricemath-nufft-wasm --example fixture_results`.

The fields of a line are separated by tabs. A line is `R`, type, function number, `name:case`, arguments, results, status, detail. The last line is `END` and the number of `R` lines.

- The type is `f64`, `f32`, or `text` for a function with text or integers only.
- The function number is the position of the function name in the sorted list of the names in the fixture file, from 0.
- A fixture row has no case name, so the case is the line number of the row in the fixture file.
- A floating-point number is its bits as 16 (f64) or 8 (f32) hexadecimal digits. An integer is `i` and its decimal digits. A text is `t` and its UTF-8 bytes as hexadecimal digits. A complex number is two numbers.
- A slice argument is `n` and its length, then its elements. An empty list is `-`.
- The status is the C status number. 0 is success. The detail is the name of the argument that the error names, or `-`.

The program ends with a failure status when a result does not agree with the fixture value.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
