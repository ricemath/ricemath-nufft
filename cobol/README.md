# ricemath-nufft for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-nufft/blob/main/blood/README.md)

Fast Fourier transforms for points that are not on a regular grid. The library can also give the variance of each result when you give the uncertainty of the values or of the points.

Languages: Rust, Python, JavaScript, C, R, Java, Fortran, COBOL.

The binding uses [GnuCOBOL](https://gnucobol.sourceforge.io) 3 or later. It calls the C library with `CALL`. You write no C.

## Install

You need `cobc` (GnuCOBOL 3 or later) and the C library. Build the C library once:

```text
cargo build --release --manifest-path capi/Cargo.toml
```

The copybooks are in `cobol/copy/`:

- `RMNUFFT-CONST.cpy`: the status codes (`RM-NUFFT-OK`, `RM-NUFFT-INVALID-INPUT`, ...), the signs and the mode orders, as `78` constants.
- `RMNUFFT-TYPES.cpy`: the error record and the complex, variance and polar records. Write `COPY RMNUFFT-TYPES REPLACING ==:P:== BY ==RM==.` to get the names `RM-ERROR`, `RM-ERROR-NAME` and so on.

Compile and link your program with a static `CALL` (the name of the C function is a literal) and the library:

```text
cobc -x -free -fstatic-call -I cobol/copy prog.cob -L target/release -lricemath_nufft_capi -Q "-Wl,-rpath,$PWD/target/release"
```

To test the binding, run `bash cobol/tools/cobol.sh test`.

## How the types map

- `double` is `COMP-2`. `float` is `COMP-1`.
- `int32_t` is `USAGE BINARY-LONG`. `size_t` is `USAGE BINARY-DOUBLE UNSIGNED`.
- A number that the C function takes by value goes `BY VALUE`. An array or a record goes `BY REFERENCE`: pass its first item, for example `POINT(1)`.
- A table of complex numbers is a table of `COMP-2` (`COMP-1` for the `_f32` functions): real part, imaginary part, real part, and so on. A table of variances has three items for each number: `re`, `im` and `covariance`.
- Points of `D` axes are `n` rows of `D` values, one after the other. The last argument of each function is the error record: pass `RM-ERROR` `BY REFERENCE`.
- A `float` that goes `BY VALUE` (`eps` of the `_f32` functions): `cobc` passes a `COMP-1` as a double, so the C function would read wrong bits. Give a `COMP-2` item whose first four bytes are the `COMP-1` value and whose last four bytes are zero:

```cobol
01 EPS-FB.
   05 EPS-FL COMP-1 VALUE 1.0E-5.
   05 FILLER USAGE BINARY-LONG VALUE 0.
01 EPS-F REDEFINES EPS-FB COMP-2.
```

  Then pass `BY VALUE EPS-F`. This works on a little-endian computer (x86-64, aarch64).

## Type 3 scratch length for two and three axes

`nufft3_scratch_len_2d` gives the scratch length for type 3 in two dimensions.
Store each point and target as two consecutive `COMP-2` items in `POINT` and
`TARGET`. `N-POINTS` and `N-TARGETS` count points and targets, not coordinates.
Declare both counts and `OUT-LEN` as `USAGE BINARY-DOUBLE UNSIGNED`.
Declare `EPS` as `COMP-2` and `STATUS-CODE` as `USAGE BINARY-LONG`.
Use the error record from `RMNUFFT-TYPES.cpy` with the prefix `RM`.

```cobol
    CALL "rm_nufft_nufft3_scratch_len_2d" USING
        BY REFERENCE POINT(1)
        BY VALUE N-POINTS
        BY REFERENCE TARGET(1)
        BY VALUE N-TARGETS
        BY VALUE EPS
        BY REFERENCE OUT-LEN
        BY REFERENCE RM-ERROR
        RETURNING STATUS-CODE
```

`nufft3_scratch_len_3d` uses the same argument types. Store each point and
target as three consecutive `COMP-2` items instead of two.

```cobol
    CALL "rm_nufft_nufft3_scratch_len_3d" USING
        BY REFERENCE POINT(1)
        BY VALUE N-POINTS
        BY REFERENCE TARGET(1)
        BY VALUE N-TARGETS
        BY VALUE EPS
        BY REFERENCE OUT-LEN
        BY REFERENCE RM-ERROR
        RETURNING STATUS-CODE
```

For both calls, coordinates must be finite and `EPS` must be in `[1e-12, 0.1]`.
Check `STATUS-CODE` before you use `OUT-LEN`. On success, it holds the number
of complex scratch items to pass to the type 3 transform. An invalid input
or size overflow gives an error in `RM-ERROR`. The existing coverage test
checks valid and invalid calls. The fixture replay test calls both helpers
to size scratch memory for its type 3 cases.

## Example

Two points at angles 0 and pi/2 with strengths 1 and i. The program asks for three modes.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMNUFFT-CONST.
COPY RMNUFFT-TYPES REPLACING ==:P:== BY ==RM==.
01 POINTS.
   05 POINT COMP-2 OCCURS 2 TIMES.
01 STRENGTHS.
   05 STRENGTH COMP-2 OCCURS 4 TIMES.
01 MODES.
   05 MODE-VALUE COMP-2 OCCURS 6 TIMES.
01 N-POINTS USAGE BINARY-DOUBLE UNSIGNED VALUE 2.
01 N-MODES USAGE BINARY-DOUBLE UNSIGNED VALUE 3.
01 SIGN-FLAG USAGE BINARY-LONG VALUE RM-NUFFT-SIGN-PLUS.
01 STATUS-CODE USAGE BINARY-LONG.
01 K PIC 9.
01 SHOW-RE PIC -9.999999.
01 SHOW-IM PIC -9.999999.
01 SHOW-MODE PIC -9.
PROCEDURE DIVISION.
MAIN-PARA.
    MOVE 0.0 TO POINT(1)
    MOVE 1.5707963267948966 TO POINT(2)
    MOVE 1.0 TO STRENGTH(1)
    MOVE 0.0 TO STRENGTH(2)
    MOVE 0.0 TO STRENGTH(3)
    MOVE 1.0 TO STRENGTH(4)
    CALL "rm_nufft_nudft1_direct" USING
        BY REFERENCE POINT(1)
        BY VALUE N-POINTS
        BY REFERENCE STRENGTH(1)
        BY VALUE N-POINTS
        BY VALUE SIGN-FLAG
        BY REFERENCE MODE-VALUE(1)
        BY VALUE N-MODES
        BY REFERENCE RM-ERROR
        RETURNING STATUS-CODE
    IF STATUS-CODE NOT = RM-NUFFT-OK
        DISPLAY "error " STATUS-CODE ": " RM-ERROR-NAME ": " RM-ERROR-REASON
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    PERFORM VARYING K FROM 1 BY 1 UNTIL K > 3
        COMPUTE SHOW-MODE = K - 2
        MOVE MODE-VALUE(2 * K - 1) TO SHOW-RE
        MOVE MODE-VALUE(2 * K) TO SHOW-IM
        DISPLAY "mode " FUNCTION TRIM(SHOW-MODE) ": " SHOW-RE " " SHOW-IM
    END-PERFORM
    STOP RUN.
```

The program prints:

```text
mode -1:  2.000000  0.000000
mode 0:  1.000000  1.000000
mode 1:  0.000000  0.000000
```

## How to read an error

Every function gives an `int32_t` status. Use `RETURNING` to get it. `0` (`RM-NUFFT-OK`) means success. Any other value means the library refused the call. The program goes on, and the output tables stay as they were.

| Status | Constant | Meaning |
|---|---|---|
| 0 | `RM-NUFFT-OK` | success |
| 1 | `RM-NUFFT-INVALID-INPUT` | a value is not allowed (not finite, out of range) |
| 2 | `RM-NUFFT-LENGTH` | a length does not fit |
| 3 | `RM-NUFFT-OVERFLOW` | a size is too large |
| 4 | `RM-NUFFT-NULL-POINTER` | a pointer is missing |
| 5 | `RM-NUFFT-INTERNAL` | a fault in the library |

The error record has `KIND`, `NAME` (the argument that is wrong), `REASON` (words), and for a length error `EXPECTED` and `FOUND`.

## Names

Each function is `rm_nufft_<name>` for `COMP-2` and `rm_nufft_<name>_f32` for `COMP-1`. COBOL has no optional argument, so a function that takes the uncertainty of the samples has the name with `_u` at the end, as in the C library: `rm_nufft_nufft1_u` takes `std_strengths` and `std_points` and gives a `variance`. Zero uncertainties give the same values as the plain function and a zero variance.

## Functions

Each function takes arrays and gives a status. Angles and positions are in radians. Results are in the unit of the strengths. A scratch table has `n_scratch` complex items: ask for its length with the `..._scratch_len` function first. For the full words on each function see the [function reference](../docs/pages/functions.md).

- `nudft1_direct`, `nudft1_direct_u`, `nudft2_direct` (and `_f32`): slow exact sums, for checking a fast result. Inputs: points, strengths or modes, sign. Result: the sum in `out`.
- `scratch_len` (and `_f32`): how many working cells the one-dimensional fast functions need. Inputs: `n` (the number of modes, at least 1) and `eps`. Result: the length, in `out_len`.
- `nufft1`, `nufft2`, `nufft1_u`, `nufft2_u` (and `_f32`): one dimension. Type 1 turns values at scattered points into Fourier modes. Type 2 does the reverse. Inputs: points, strengths or modes, sign, `eps` (the tolerance, in `[1e-12, 0.1]` for `COMP-2`, in `[1e-5, 0.1]` for `COMP-1`), scratch. Result: the modes or the values in `out`.
- `grid_scratch_len_2d`, `grid_scratch_len_3d` (and `_f32`): the scratch length for two and three axes. Inputs: `shape` (one `size_t` for each axis) and `eps`.
- `nufft1_2d`, `nufft2_2d`, `nufft1_3d`, `nufft2_3d` and their `_u` and `_f32` forms: the same for two and three axes. The last axis varies fastest. Inputs: points, values, `shape`, sign, `eps`, scratch.
- `nufft3_scratch_len_1d`, `_2d`, `_3d` (and `_f32`): the scratch length of type 3. Inputs: points, targets, `eps`.
- `nufft3_1d`, `nufft3_2d`, `nufft3_3d` and their `_u` and `_f32` forms: scattered points to scattered frequencies that you choose. Inputs: points, strengths, targets, sign, `eps`, scratch. Result: one value for each target.
- `nufft1_batch`, `nufft2_batch` and their `_u` and `_f32` forms: many data vectors with the same points. `count` is the number of vectors; the vectors lie one after the other. `mode_order` is `RM-NUFFT-ORDER-RISING` or `RM-NUFFT-ORDER-FFT`. `order_buf` is a work table of `size_t`. The `variance` has the length of one vector.

## What COBOL cannot call

- `rm_nufft_polar` and `rm_nufft_polar_f32`: they take a record (the value and its variance) by value. `CALL ... BY VALUE` takes numbers and pointers only, so COBOL cannot pass a record by value.
- The C header has no function that takes a callback, so there is no `PROCEDURE-POINTER` in this binding.

Every other function of the header is covered by the tests: `cobol/tests/COVERAGE.cob` calls each one with good input and with input that the library rejects, and `cobol/tests/FIXTURES.cob` replays the cases of `tests/fixtures/values.tsv`.

## Release notes

- First release: the C interface in double and single precision, with uncertainty, except `polar`.

Source: https://github.com/ricemath/ricemath-nufft/tree/main/cobol

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
