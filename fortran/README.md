

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nufft/blob/main/docs/pages/under-construction.md#vb)

# ricemath-nufft for Fortran

Fast Fourier transforms for points that are not on a regular grid. The library can also give the variance of each result when you give the uncertainty of the values or of the points.

Languages: Rust, Python, JavaScript, C, R, Java, Fortran.

## Install

You need `gfortran` and [fpm](https://fpm.fortran-lang.org). Build the C library once, then run fpm through the helper script:

```text
cargo build --release --manifest-path capi/Cargo.toml
fortran/tools/fpm.sh build
fortran/tools/fpm.sh test
```

In your own program, add `use ricemath_nufft` and link with `-lricemath_nufft_capi -ldl -lpthread -lm`.

## Example

One point at angle 0 with strength 1. Every mode is 1.

```fortran
program example
  use ricemath_nufft
  implicit none
  real(dp) :: points(1)
  complex(dp) :: strengths(1), modes(4)
  integer :: status
  points = 0.0_dp
  strengths = (1.0_dp, 0.0_dp)
  call nufft1(points, strengths, modes, status, sign=1, eps=1.0e-9_dp)
  print *, status
  print *, real(modes)
end program example
```

The program prints `0`, then four values near 1. The exact number format depends on the compiler.

## How to read an error

Every function gives `status`. `0` means success. Any other value means the call was refused, and the program goes on. Pass the optional `error` argument (type `rm_nufft_error`) and call `nufft_error_text(error)` to get a sentence that names the input at fault, such as `points`, `out`, `eps` or `scratch`.

## Functions

Each function takes arrays. A standard deviation array is an optional argument on the plain name: `std_strengths`, `std_points` and `variance`. So `nufft1_u` of the C header is `nufft1` with those arguments. Both `real(dp)` and `real(sp)` work. Points are angles in radians. `sign` is `1` or `-1`. `eps` is the tolerance.

- `nudft1_direct`, `nudft2_direct`: slow exact sums, for checking a fast result.
- `nufft1`, `nufft2`: one dimension. Type 1 turns values at scattered points into Fourier modes. Type 2 does the reverse.
- `nufft1_2d`, `nufft2_2d`, `nufft1_3d`, `nufft2_3d`: the same for two and three dimensions.
- `nufft3_1d`, `nufft3_2d`, `nufft3_3d`: scattered points to scattered frequencies that you choose.
- `nufft1_batch`, `nufft2_batch`: many data vectors with the same points. One uncertainty list (`std_strengths`) serves all vectors. Its length is the length of one vector: `size(strengths) / n_vectors` for type 1, `size(modes) / n_vectors` for type 2.
- `nufft_scratch_len`, `nufft_grid_scratch_len`: the size of the work space. The functions of this module allocate it for you.
- `polar`: turn a result and its variance into an amplitude and a phase, each with its uncertainty.

For the full words on each function, with inputs, units and results, see the [function reference](../docs/pages/functions.md).

## Release notes

- First release: the whole C interface, in double and single precision, with uncertainty.

Source: https://github.com/ricemath/ricemath-nufft/tree/main/fortran

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
