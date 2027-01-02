# ricemath-nufft

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-nufft/blob/main/blood/README.md)

This library adds up waves at points that are not evenly spaced, and it does this fast. You choose the accuracy, and the library can also tell you how uncertain each result is.

**What you can do with it:**

- Turn values measured at scattered points into evenly spaced Fourier modes: `nufft1`, `nufft1_2d`, `nufft1_3d`.
- Do the reverse: find the wave sum at scattered points from evenly spaced modes: `nufft2`, `nufft2_2d`, `nufft2_3d`.
- Go from scattered points to any scattered frequencies you pick: `nufft3`.
- Carry the measurement uncertainty of the values and of the point positions through the transform: `nufft1_u`, `nufft2_u`, `nufft3_u`.
- Turn a result and its variance into an amplitude and a phase, each with its uncertainty: `polar`.
- Re-use the same points for many data vectors: `Plan1`, `nufft1_batch`, `nufft2_batch`.
- Check a fast result against the slow, exact sum: `nudft1_direct`, `nudft2_direct`.

See [the function page](docs/pages/functions.md) for plain-word explanations, drawings and every function. For numbers with an uncertainty, see [the guide](docs/guide/numbers-with-an-uncertainty.md).

Technical summary: non-uniform fast Fourier transform of types 1, 2 and 3 in one, two and three dimensions for f32 and f64, to an error that you choose, with uncertainties of the values and of the sample positions. no_std, no allocation, bit-identical on every platform through libm.

## Install

```sh
cargo add ricemath-nufft
```

For a system without the standard library, put this line in `Cargo.toml` instead:

```toml
ricemath-nufft = { version = "0.1.0", default-features = false }
```

The feature `std` is on by default. In this version no code in `src/` depends on it, so the crate is `no_std` with or without it.

The crate has no other feature that you can select.

- [Task guides](docs/guide/index.md)

## Quick start

This program adds up two points with equal strength at three modes.

```rust
use ricemath_nufft::{Complex, Sign, nudft1_direct};

fn main() {
    let points = [0.0, 0.5];
    let values = [Complex::new(1.0, 0.0); 2];
    let mut out = [Complex::ZERO; 3];
    nudft1_direct(&points, &values, Sign::Plus, &mut out).unwrap();
    for (k, c) in out.iter().enumerate() {
        println!("mode {k}: {} {}", c.re, c.im);
    }
}
```

It prints:

```text
mode 0: 1.8775825618903728 -0.479425538604203
mode 1: 2 0
mode 2: 1.8775825618903728 0.479425538604203
```

## Functions

See [the function page](docs/pages/functions.md) for each function.

- `nufft3_scratch_len`, `nufft3`, `nufft3_u` for arbitrary targets in one to three dimensions.
- `ModeOrder`, `Plan1`, `nufft1_batch`, `nufft2_batch` and their `_u` forms: points sorted one time, many vectors, modes in rising or FFT order.
  The uncertainty form takes `GridStdDev` and `(out, variance)`.

- `nufft_grid_scratch_len`, `GridStdDev`
- `nufft1_2d`, `nufft2_2d`, `nufft1_3d`, `nufft2_3d` and their `_u` forms
  The `_u` forms take `(out, variance)` as one output buffer pair.

- `nufft_scratch_len`, `nufft1`, `nufft2`, `nufft1_u`, `nufft2_u`, `nudft2_direct`
- `nudft1_direct`, `nudft1_direct_u`, `polar`, types `Complex`, `ComplexVariance`, `InputStdDev` and `Sign`

### Number types

Each function `name` takes `f64` or, when it is generic, `f32`. A generated `name_f32` form takes `f32` and rounds one time. The `name_u` form takes measured numbers. The `name_ratio` form takes integers and exact ratios. A ratio result is exact when the function has an exact formula in `docs/number-forms.tsv`; otherwise it has the `f64` result of the plain function. A 64-bit integer that `f64` cannot hold is an error.

For example, `nudft1_direct` takes points `[0.0]` as `f64`; the same generic function takes `[0.0_f32]` as `f32`; `nudft1_direct_u` takes measured values in `InputStdDev`; and `nudft1_direct_ratio` takes `[(1, 2)]`. With one point and unit strength, its middle mode is `1 + 0i` for each form. See `docs/number-forms.tsv` for the full list.

## C library

`capi/` builds a static and a shared C library with a generated header. See `docs/c-api.md`.

A pure Go port of every function is in `go/` (package `nufft`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

An Ada 2022 port of every function is in `ada/` (Alire crate `ricemath_nufft`, `Float` and `Long_Float`); see [docs/ada.md](docs/ada.md).

A Perl binding of the C library is in `perl/` (module `Math::RiceMath::Nufft`, FFI::Platypus); see [docs/perl.md](docs/perl.md).

The MATLAB and Octave functions (`ricemath.nufft`, one MEX file over the C library) are in `matlab/`; see [docs/matlab.md](docs/matlab.md).

- [Excel XLL](docs/excel-xll.md)
- [Excel add-in](docs/excel.md)

## Limits

No GPU, no threads, no derivatives with respect to the inputs for optimisers. Each library has its own private FFT: no library of this family depends on another. Lomb-Scargle is in `ricemath-spectral-est`.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.

## Grid measurements

These results are measurements, not pass conditions.
The timing run uses one thread, f64, release mode, and epsilon 1e-6.
It measures type 1 execution. It excludes buffer creation.
Each run has 1,000,000 points and eight modes on each axis.
For point index j, x is `(j * 0.6180339887498949) % (2 pi)`.
The second coordinate is `0.7 x - 1`. The third is `0.3 x + 0.5`.
Each strength is `0.7 - 0.2 i`.

| Dimensions | Shape | Seconds |
|---|---|---|
| 1 | [8] | 0.758094 |
| 2 | [8, 8] | 4.065597 |
| 3 | [8, 8, 8] | 27.976614 |

No other transform library was run. There is no speed ratio.
The mode count is small. These times do not measure a million modes.

The grid tests replay every two- and three-dimensional fixture in f64 and f32.
They test random shapes at every supported epsilon decade.
They also test shapes [19, 23] and [7, 9, 11] at the precision limits.
Both signs and both transform types agree with direct sums to 10 epsilon.
The limit applies to relative L2 error and to absolute error scaled by the
sum of the input amplitudes.

A separate release run measures larger grids against the direct sum.
It uses 37 points, f64, the plus sign, and epsilon 1e-12.
Coordinate a of point j is `3 sin(0.37 j + 0.9 a)`.
Input j is `sin(0.73 j) + i cos(0.91 j)`.
Both indices start at zero. Modes rise. The last axis varies fastest.
The error is the L2 norm of the difference divided by the direct result norm.

| Type | Shape | Relative L2 error |
|---|---|---|
| 1 | [65, 97] | 7.198802e-15 |
| 2 | [65, 97] | 1.059458e-13 |
| 1 | [17, 19, 21] | 2.627333e-15 |
| 2 | [17, 19, 21] | 3.104778e-15 |

## Type 3 measurements

These results are measurements, not pass conditions.
The timing run uses f64, release mode, one thread, and epsilon 1e-6.
It has 1,000,000 source points and eight arbitrary targets.
It excludes buffer creation. Other validation ran at the same time.
For point index j, x is `(j * 0.6180339887498949) % (2 pi)`.
The source axes are x, `0.7 x - 1`, and `0.3 x + 0.5`.
Each strength is `0.7 - 0.2 i`.
Target axis a at index k is `0.13 k + 0.07 a - 0.4`.
Both indices start at zero. No other transform library was run.

| Dimensions | Seconds |
|---|---|
| 1 | 1.483676 |
| 2 | 12.373330 |
| 3 | 226.338587 |

The larger error run uses 4097 sources and 257 targets.
It uses f64, the plus sign and epsilon 1e-12.
Source axis a at index j is `0.6 sin(0.37 j + 0.9 a) + 1`.
Target axis a at index k is `0.7 cos(0.51 k + 0.4 a) - 0.2`.
Strength j is `sin(0.73 j) + i cos(0.91 j)`.
The error is the L2 difference norm divided by the direct result norm.

| Dimensions | Relative L2 error |
|---|---|
| 1 | 1.076762e-14 |
| 2 | 5.950825e-15 |
| 3 | 1.415667e-14 |

C# and .NET: the assembly `RiceMath.Nufft` is in `csharp/`. See [the C# page](csharp/README.md).

JavaScript and TypeScript: the WebAssembly package is in `wasm/`.
See [the package page](wasm/js/README.md) for each function and the build steps.
Install the package with `npm install @ricemath/nufft`. If the registry does not have this version, build it from the source as shown on the [package page](wasm/js/README.md).

The [bibliography](docs/pages/bibliography.md) names the source of each function.

## Release notes

These are the changes in CHANGELOG.md:

- Type 1, type 2 and type 3 transforms in one, two and three dimensions, with uncertainty forms.
- `Plan1`, `ModeOrder` and batch transforms of types 1 and 2.
- A C library in `capi/` with a header, and one package for each language that is listed above.

See [CHANGELOG.md](https://github.com/ricemath/ricemath-nufft/blob/main/CHANGELOG.md) for all changes.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
