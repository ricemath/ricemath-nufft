# ricemath-nufft for Blood

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-nufft/blob/main/blood/README.md)

Fast Fourier transforms for points that are not evenly spaced. You choose the accuracy.
The library can also give the variance of each result when you give the uncertainty of the values or of the points.

**Blood itself is pre-alpha, changes often and is not for production use. The package is tested with Blood 0.0.25 only.**

## What it does

This is a native Blood package. It is written in Blood and calls no C library and no Rust library.

- Type 1 on a grid: values at scattered points in, evenly spaced Fourier modes out (`nufft1_2d`, `nufft1_3d`).
- Type 2 on a grid: Fourier modes in, values at scattered points out (`nufft2_2d`, `nufft2_3d`).
- Type 3: scattered points to scattered frequencies (`nufft3`).
- Direct sum (`nudft1_direct`) to check a result.
- Uncertainty: the functions with `_u` at the end give the variances too.
- Each function has a `f64` form and a form with `_f32` at the end (single precision).

The one-dimensional transforms `nufft1` and `nufft2`, the batch functions and `polar` are not in this version: see the end of the list of functions.

## Install

Blood has no package registry. Use `blood pkg add` with the Git address of this repository, a tag or a full commit, and the option `--path blood/nufft`. This repository has no tag for the Blood package, so use a full commit:

```sh
blood pkg add github:ricemath/ricemath-nufft@FULL-COMMIT-SHA --path blood/nufft
```

`FULL-COMMIT-SHA` is the 40 hex digits of a commit. Then run `blood pkg lock`. See `blood guide packages` for the other forms. The package name is `ricemath_nufft`, and it needs no host access (`caps: []`). Pin Blood 0.0.25 with `toolchain: "0.0.25"` in your `workspace.blood`.

## Example

This program is in [blood/example/](https://github.com/ricemath/ricemath-nufft/blob/main/blood/example/main.blood). It sums two points and prints three modes. Then it gives an output slice of length 0 and prints the error.

```blood
namespace example

// Six decimals of x, with no sign for a zero.
priv fn show(x: f64) -> str {
    let scaled = x * 1000000.0f64
    let n = if scaled < 0.0f64 { 0.0f64 - scaled } else { scaled }
    let r = (n + 0.5f64).to_u64()
    let digits = "$r"
    while digits.len() < 7u64 { digits = "0$digits" }
    let cut = digits.len() - 6u64
    let text = "${digits[0..cut]}.${digits[cut..digits.len()]}"
    if scaled < 0.0f64 && r > 0u64 { "-$text" } else { text }
}

pub fn main() -> u8 needs { std.sys.Stdio } fails { std.sys.IoError } {
    let points: Vec<f64> = []
    points.push(0.0f64)
    points.push(0.5f64)
    let strengths: Vec<ricemath_nufft.Complex> = []
    strengths.push(ricemath_nufft.Complex.new(1.0f64, 0.0f64))
    strengths.push(ricemath_nufft.Complex.new(0.0f64, 1.0f64))
    let out: Vec<ricemath_nufft.Complex> = []
    for i in 0..3u64 { out.push(ricemath_nufft.Complex.zero()) }
    ricemath_nufft.nudft1_direct(points, strengths, ricemath_nufft.Sign.Plus, mut out) catch {
        e => {
            std.sys.Stdio.write_out("error: ${e.message()}\n")?
            return 1u8
        }
    }
    for i in 0..out.len() {
        let k = i.to_i64() - 1i64
        std.sys.Stdio.write_out("mode $k: ${show(out[i].re)} ${show(out[i].im)}\n")?
    }
    let bad: Vec<ricemath_nufft.Complex> = []
    ricemath_nufft.nudft1_direct(points, strengths, ricemath_nufft.Sign.Plus, mut bad) catch {
        e => std.sys.Stdio.write_out("error: ${e.message()}\n")?
    }
    0u8
}
```

Run it in a workspace with the package `example`:

```sh
blood run example.main
```

Output:

```
mode -1: 1.479426 0.877583
mode 0: 1.000000 1.000000
mode 1: 0.520574 0.877583
error: out: length 0, expected 1
```

## How to read an error

A function that can fail says `fails { Error }` and gives no result on an error. Write `catch { e => ... }` and call `e.message()` for the text. The error is one of three kinds:

- `InvalidInput { name, reason }`: the argument `name` breaks a rule, for example a value that is not finite. The text is `name: reason`.
- `Length { name, expected, found }`: the slice `name` has the wrong length. The text is `name: length FOUND, expected EXPECTED`.
- `Overflow { function }`: the value does not fit. The text is `function: the value does not fit`.

An output slice is not changed when the function fails.

## Functions

Each function is in the namespace `ricemath_nufft`. Angles are in radians. Each `_f32` form takes `f32` numbers and `Complex_f32` in place of `f64` and `Complex`.

### nudft1_direct

**In plain words:** Adds up the waves at your scattered points the slow, exact way. Use it to check a fast result, or when you have only a few points.

**Inputs:** `points`: angles in radians, finite, period `2 pi`. `strengths`: one finite Complex per point. `sign`: Sign. `out`: a slice for the result, with 1 to `2^32 - 1` items.

**Result:** `out[i]` is the sum over all points `j` of `strengths[j] e^(-+i k points[j])`, with `k = i - out.len() / 2`. With no points the result is 0.

**It fails when:** `strengths` has a different length from `points`; `out` is empty or has more than `2^32 - 1` items (Error::Length); a point or a strength is not finite (Error::InvalidInput). `out` is then unchanged.

**Blood call:**

```blood
pub fn nudft1_direct(points: Vec<f64>, strengths: Vec<Complex>, sign: Sign, mut out: Vec<Complex>) fails { Error }
```

### nudft1_direct_u

**In plain words:** The same slow, exact sum as [nudft1_direct](#nudft1_direct), plus the uncertainty of each output. Use it when you want to know how sure each mode is.

**Inputs:** `points`, `strengths`, `sign` and `out` as in nudft1_direct. `std_dev`: an InputStdDev; `strengths` and `points` each have one item per point, or one item for all; each value is finite and not negative. `variance`: a slice of ComplexVariance with the same length as `out`.

**Result:** `out` is the same as the result of nudft1_direct, bit for bit. `variance[i]` is the variance of the real part, of the imaginary part, and their covariance.

**It fails when:** `variance` has another length than `out`; a `std_dev` list has a wrong length or a value that is negative or not finite (the error names `std_dev` or `point_std_dev`); and every reason of nudft1_direct. The outputs are then unchanged.

**Blood call:**

```blood
pub fn nudft1_direct_u(points: Vec<f64>, strengths: Vec<Complex>, std_dev: InputStdDev, sign: Sign, mut out: Vec<Complex>, mut variance: Vec<ComplexVariance>) fails { Error }
```

### nufft_scratch_len

**In plain words:** Tells you how many working cells to give to the one-dimensional fast functions. Call it before [nufft1](#nufft1) or [nufft2](#nufft2).

**Inputs:** `n`: the number of modes, at least 1. `eps`: the tolerance, finite, in `[1e-12, 0.1]` for `f64` or `[1e-5, 0.1]` for `f32`.

**Result:** The number of Complex scratch elements: twice the next power of two of `max(n, kernel_width)`.

**It fails when:** `eps` is not finite or outside its range (the error names `eps`); `n` is zero; or the size overflows. For nufft1_u ask for `2 * n + 1` modes, to include the doubled frequencies.

**Blood call:**

```blood
pub fn nufft_scratch_len(n: u64, eps: f64) -> u64 fails { Error }
```

### nufft_grid_scratch_len

**In plain words:** Tells you how many working cells to give to the two- and three-dimensional fast functions. Call it before any grid function.

**Inputs:** `shape`: the number of modes on each axis (`[n0, n1]` or `[n0, n1, n2]`), none zero. `eps`: tolerance, finite, in `[1e-12, 0.1]` (`f64`) or `[1e-5, 0.1]` (`f32`).

**Result:** The number of Complex scratch elements. All grid functions, including the `_u` forms, use this size.

**It fails when:** an axis is zero, the number of dimensions is not two or three, the size overflows, or `eps` is out of range.

**Blood call:**

```blood
pub fn nufft_grid_scratch_len(shape: Vec<u64>, eps: f64) -> u64 fails { Error }
```

### nufft1_2d

**In plain words:** The type 1 transform for points in a plane. It turns values at scattered points `(x, y)` into a two-dimensional block of Fourier modes.

**Inputs:** `points`: `[x, y]` pairs of finite angles in radians. `strengths`: one finite Complex for each point. `shape`: `[n0, n1]`, none zero. `sign`, `eps`. `out`: `n0 * n1` items. `scratch`: at least nufft_grid_scratch_len`(shape, eps)` cells.

**Result:** `out` holds the modes; the last axis varies fastest. Each axis rises from `-shape[axis]/2`.

**It fails when:** a value is not finite; an axis is zero; the size overflows; an input or output length is wrong; `scratch` is short; `eps` is out of range.

**Blood call:**

```blood
pub fn nufft1_2d(points: Vec<Vec<f64>>, strengths: Vec<Complex>, shape: Vec<u64>, sign: Sign, eps: f64, mut out: Vec<Complex>, mut scratch: Vec<Complex>) fails { Error }
```

### nufft1_2d_u

**In plain words:** [nufft1_2d](#nufft1_2d) plus the uncertainty of each mode. Use it when strengths or positions are measured values with errors.

**Inputs:** The inputs of nufft1_2d, plus `std_dev` (GridStdDev) and `buffers`: the pair `(out, variance)`. `std_dev.strengths` has one pair for each sample or one for all. `std_dev.points` has one `[f; 2]` for each point or one for all, in radians. Each component is finite and not negative.

**Result:** `out` has the same bits as nufft1_2d. `variance` has one ComplexVariance for each output. Zero uncertainties give zero covariance.

**It fails when:** nufft1_2d fails; a `std_dev` list has a wrong length or a value that is negative or not finite (the error names `std_dev`); `variance` has not the length of `out`.

**Blood call:**

```blood
pub fn nufft1_2d_u(points: Vec<Vec<f64>>, strengths: Vec<Complex>, shape: Vec<u64>, std_dev: GridStdDev, sign: Sign, eps: f64, mut out: Vec<Complex>, mut variance: Vec<ComplexVariance>, mut scratch: Vec<Complex>) fails { Error }
```

### nufft2_2d

**In plain words:** The type 2 transform for points in a plane. It finds the wave sum at scattered points `(x, y)` from a two-dimensional block of modes.

**Inputs:** `points`: `[x, y]` pairs of finite angles in radians. `modes`: `n0 * n1` finite Complex values. `shape`: `[n0, n1]`. `sign`, `eps`. `out`: one item for each point. `scratch`: at least nufft_grid_scratch_len`(shape, eps)` cells.

**Result:** `out[j]` is the sum over all modes of the mode times `e^(sign i (k0 x + k1 y))` at point `j`. Each axis rises from `-shape[axis]/2`.

**It fails when:** a value is not finite; an axis is zero; the size overflows; a length is wrong; `scratch` is short; `eps` is out of range.

**Blood call:**

```blood
pub fn nufft2_2d(points: Vec<Vec<f64>>, modes: Vec<Complex>, shape: Vec<u64>, sign: Sign, eps: f64, mut out: Vec<Complex>, mut scratch: Vec<Complex>) fails { Error }
```

### nufft2_2d_u

**In plain words:** [nufft2_2d](#nufft2_2d) plus the uncertainty of each output value.

**Inputs:** The inputs of nufft2_2d, plus `std_dev` (GridStdDev) and `buffers`: the pair `(out, variance)`. `std_dev.strengths` has the uncertainty of the modes, one for each mode or one for all. `std_dev.points` has one `[f; 2]` for each output point, or one for all.

**Result:** `out` has the same bits as nufft2_2d. `variance` has one ComplexVariance for each output. Zero uncertainties give zero covariance.

**It fails when:** nufft2_2d fails; a `std_dev` list has a wrong length or an invalid value (the error names `std_dev`); `variance` has not the length of `out`.

**Blood call:**

```blood
pub fn nufft2_2d_u(points: Vec<Vec<f64>>, modes: Vec<Complex>, shape: Vec<u64>, std_dev: GridStdDev, sign: Sign, eps: f64, mut out: Vec<Complex>, mut variance: Vec<ComplexVariance>, mut scratch: Vec<Complex>) fails { Error }
```

### nufft1_3d

**In plain words:** The type 1 transform for points in space. It turns values at scattered points `(x, y, z)` into a three-dimensional block of Fourier modes.

**Inputs:** `points`: `[x, y, z]` triples of finite angles in radians. `strengths`: one finite Complex for each point. `shape`: `[n0, n1, n2]`, none zero. `sign`, `eps`. `out`: `n0 * n1 * n2` items. `scratch`: at least nufft_grid_scratch_len`(shape, eps)` cells.

**Result:** `out` holds the modes; the last axis varies fastest. Each axis rises from `-shape[axis]/2`.

**It fails when:** a value is not finite; an axis is zero; the size overflows; a length is wrong; `scratch` is short; `eps` is out of range.

**Blood call:**

```blood
pub fn nufft1_3d(points: Vec<Vec<f64>>, strengths: Vec<Complex>, shape: Vec<u64>, sign: Sign, eps: f64, mut out: Vec<Complex>, mut scratch: Vec<Complex>) fails { Error }
```

### nufft1_3d_u

**In plain words:** [nufft1_3d](#nufft1_3d) plus the uncertainty of each mode.

**Inputs:** The inputs of nufft1_3d, plus `std_dev` (GridStdDev, with `[f; 3]` position uncertainties in radians) and `buffers`: the pair `(out, variance)`.

**Result:** `out` has the same bits as nufft1_3d. `variance` has one ComplexVariance for each output. Zero uncertainties give zero covariance.

**It fails when:** nufft1_3d fails; a `std_dev` list has a wrong length or an invalid value (the error names `std_dev`); `variance` has not the length of `out`.

**Blood call:**

```blood
pub fn nufft1_3d_u(points: Vec<Vec<f64>>, strengths: Vec<Complex>, shape: Vec<u64>, std_dev: GridStdDev, sign: Sign, eps: f64, mut out: Vec<Complex>, mut variance: Vec<ComplexVariance>, mut scratch: Vec<Complex>) fails { Error }
```

### nufft2_3d

**In plain words:** The type 2 transform for points in space. It finds the wave sum at scattered points `(x, y, z)` from a three-dimensional block of modes.

**Inputs:** `points`: `[x, y, z]` triples of finite angles in radians. `modes`: `n0 * n1 * n2` finite Complex values. `shape`: `[n0, n1, n2]`. `sign`, `eps`. `out`: one item for each point. `scratch`: at least nufft_grid_scratch_len`(shape, eps)` cells.

**Result:** `out[j]` is the sum over all modes of the mode times `e^(sign i (k0 x + k1 y + k2 z))` at point `j`.

**It fails when:** a value is not finite; an axis is zero; the size overflows; a length is wrong; `scratch` is short; `eps` is out of range.

**Blood call:**

```blood
pub fn nufft2_3d(points: Vec<Vec<f64>>, modes: Vec<Complex>, shape: Vec<u64>, sign: Sign, eps: f64, mut out: Vec<Complex>, mut scratch: Vec<Complex>) fails { Error }
```

### nufft2_3d_u

**In plain words:** [nufft2_3d](#nufft2_3d) plus the uncertainty of each output value.

**Inputs:** The inputs of nufft2_3d, plus `std_dev` (GridStdDev, with `[f; 3]` position uncertainties) and `buffers`: the pair `(out, variance)`.

**Result:** `out` has the same bits as nufft2_3d. `variance` has one ComplexVariance for each output. Zero uncertainties give zero covariance.

**It fails when:** nufft2_3d fails; a `std_dev` list has a wrong length or an invalid value (the error names `std_dev`); `variance` has not the length of `out`.

**Blood call:**

```blood
pub fn nufft2_3d_u(points: Vec<Vec<f64>>, modes: Vec<Complex>, shape: Vec<u64>, std_dev: GridStdDev, sign: Sign, eps: f64, mut out: Vec<Complex>, mut variance: Vec<ComplexVariance>, mut scratch: Vec<Complex>) fails { Error }
```

### nufft3_scratch_len

**In plain words:** Tells you how many working cells to give to [nufft3](#nufft3) and [nufft3_u](#nufft3_u).

**Inputs:** `points`: source positions, an array of `[T; D]` with `D` = 1, 2 or 3, finite. `targets`: target frequencies in the same shape, finite. `eps`: tolerance, in `[1e-12, 0.1]` (`f64`) or `[1e-5, 0.1]` (`f32`).

**Result:** The number of Complex scratch elements, including what the `_u` form needs.

**It fails when:** a coordinate is not finite, or `D` is not 1, 2 or 3 (the error names `points` or `targets`); the grid would reach `2^32` cells, or a phase would overflow (the error names `targets`); `eps` is out of range (the error names `eps`).

**Blood call:**

```blood
pub fn nufft3_scratch_len(d: u64, points: Vec<Vec<f64>>, targets: Vec<Vec<f64>>, eps: f64) -> u64 fails { Error }
```

### nufft3

**In plain words:** Adds up waves at scattered points and gives the result at any frequencies you choose. Use it when neither the points nor the frequencies are on a grid.

**Inputs:** `points`: source positions `[T; D]` (`D` = 1, 2 or 3), finite. `strengths`: one finite Complex for each point. `targets`: the target frequencies, finite. `sign`, `eps`. `out`: one item for each target. `scratch`: at least nufft3_scratch_len`(points, targets, eps)` cells.

**Result:** `out[k]` is the sum over points `j` of `strengths[j] e^(sign i dot(points[j], targets[k]))`, where `dot` is the sum of the products over the axes.

**It fails when:** a length is wrong; a coordinate or strength is not finite; `eps` is out of range; the grid is too large. The error names `points`, `strengths`, `targets`, `eps`, `out` or `scratch`. `out` is then unchanged.

**Blood call:**

```blood
pub fn nufft3(d: u64, points: Vec<Vec<f64>>, strengths: Vec<Complex>, targets: Vec<Vec<f64>>, sign: Sign, eps: f64, mut out: Vec<Complex>, mut scratch: Vec<Complex>) fails { Error }
```

### nufft3_u

**In plain words:** [nufft3](#nufft3) plus the uncertainty of each output. Use it when the strengths or the source positions are measured values.

**Inputs:** The inputs of nufft3, plus `std_dev` (GridStdDev; one entry for each source or one for all) and `buffers`: the pair `(out, variance)`.

**Result:** `out` has the same bits as nufft3. `variance` has the variance of the real part, of the imaginary part and their covariance for each output. Zero deviations give zero. The targets are exact.

**It fails when:** nufft3 fails; a `std_dev` entry is malformed, negative or not finite (the error names `std_dev`); `variance` has the wrong length (the error names `variance`). Both outputs are then unchanged.

**Blood call:**

```blood
pub fn nufft3_u(d: u64, points: Vec<Vec<f64>>, strengths: Vec<Complex>, targets: Vec<Vec<f64>>, std_dev: GridStdDev, sign: Sign, eps: f64, mut out: Vec<Complex>, mut variance: Vec<ComplexVariance>, mut scratch: Vec<Complex>) fails { Error }
```

### Plan1::new

**In plain words:** Makes a plan for one-dimensional transforms of type 1 and 2 with `n` modes. Give it memory and set the points next.

**Inputs:** `n`: the number of modes, at least 1. `eps`: tolerance. `sign`: Sign. `mode_order`: `ModeOrder::Rising` or `ModeOrder::Fft`. `order`: a `usize` slice (at least as long as the points you set later). `scratch`: at least nufft_scratch_len`(n, eps)` cells.

**Result:** A `Plan1` that borrows `order` and `scratch`.

**It fails when:** `n` is 0 (the error names `modes`); `eps` is out of range (names `eps`); `scratch` is too short (names `scratch`).

**Blood call:**

```blood
pub fn Plan1.new(n: u64, eps: f64, sign: Sign, mode_order: ModeOrder, move order: Vec<u64>, move scratch: Vec<Complex>) -> Plan1 fails { Error }
```

Not in this language: `atan2`, `atan2f` (Blood 0.0.25 adds two NaN values of opposite sign with other bits than the C library, so no bit-exact version can be written); `nufft1`, `nufft1_f32`, `nufft2`, `nufft2_f32`, `nudft2_direct`, `nudft2_direct_f32`, `nufft1_u`, `nufft1_u_f32`, `nufft2_u`, `nufft2_u_f32`, `polar`, `polar_f32`, `Plan1::set_points`, `Plan1::set_points_f32`, `Plan1::execute1`, `Plan1::execute1_f32`, `Plan1::execute2`, `Plan1::execute2_f32`, `Plan1::execute1_u`, `Plan1::execute1_u_f32`, `Plan1::execute2_u`, `Plan1::execute2_u_f32`, `nufft1_batch`, `nufft1_batch_f32`, `nufft2_batch`, `nufft2_batch_f32`, `nufft1_batch_u`, `nufft1_batch_u_f32`, `nufft2_batch_u`, `nufft2_batch_u_f32` (each needs atan2 or atan2f, directly or through another function of this list); `nufft1_2d_ratio`, `nudft1_direct_ratio` and each other number form with the ending `_ratio`, `_i64` or `_propagate` (these forms need the shared number types as a Blood package).

## Release notes

There is no release yet. See [CHANGELOG.md](https://github.com/ricemath/ricemath-nufft/blob/main/CHANGELOG.md) for the changes of the library.

## Source

The source is in [blood/nufft/](https://github.com/ricemath/ricemath-nufft/tree/main/blood/nufft).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
