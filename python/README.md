# pyrmathnufft

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-nufft/blob/main/blood/README.md)

Fast Fourier transforms for points that are not on a regular grid.
The package also gives the variance of each result when you give the
uncertainty of the samples or of the points.

## Install

Install the package with `pip install pyrmathnufft`. If the registry does not have this version, build it from the source. You need a copy of this repository and the Rust toolchain.

1. Build the C library:

   ```sh
   cargo build --release
   ```

2. Run Python with `python/` on the module path. The package finds `target/release/libricemath_nufft_capi.so` by itself, or you can set `RICEMATH_NUFFT_LIB` to the file:

   ```sh
   cd python
   RICEMATH_NUFFT_LIB=../target/release/libricemath_nufft_capi.so python3 -c "import pyrmathnufft"
   ```

The wheel then holds the C library. It needs no other package.

## Example

```python
import pyrmathnufft as p

print(p.nufft1([0.0], [1.0], 3))
```

Output:

```
[(0.999999999999218+2.819617309103312e-16j), (0.9999999999977971+0j), (0.999999999999218+7.054942053739668e-17j)]
```

## Values and options

Points are angles in radians for types 1 and 2, reduced modulo `2 pi`.
For type 3, points and targets are not periodic; only their product must be in radians.
Strengths and modes are sequences of real or complex numbers.
In two and three dimensions, points may be nested tuples/lists such as `[(x, y), ...]` or flat sequences, and the last grid axis varies fastest.

Common keyword options:

- `sign`: `-1` (default, kernel `exp(-i k x)`) or `1` (`exp(i k x)`).
- `eps`: requested accuracy, finite, in `[1e-12, 0.1]` for `precision=64` and `[1e-5, 0.1]` for `precision=32`. Default is `1e-6`.
- `precision`: `64` (default, `f64`) or `32` (`f32`).
- `mode_order`: `"rising"` (default, modes from `-n // 2` up) or `"fft"` (`0, 1, ...`, then negative modes). Only `Plan1`, `nufft1_batch` and `nufft2_batch` take `mode_order`.
- `std_dev`: standard uncertainty of the strengths or modes, in the sample unit. Give one number for all samples or one per sample. A complex value gives `(re_std, im_std)`; a real number applies to both parts.
- `point_std_dev`: standard uncertainty of the point positions, in radians (or point unit for type 3). Give one number, one per axis, or one row per point.

When `std_dev` or `point_std_dev` is given, the function returns `(values, variances)` instead of `values`.
Each variance is a tuple `(var_re, var_im, covariance)`.
All input errors are independent.
Zero uncertainties give zero variance.
The value part matches the plain call bit for bit.

## Number types

The public names stay the same. Real inputs select the number form.
Python `float` inputs use f64. Integers and `fractions.Fraction` inputs use
checked conversion. A float beside an integer uses f64. An integer that
cannot be held exactly by f64 raises `NufftError`, including `2**53 + 1`.
`bool` is not a number input.

All real inputs of type `numpy.float32` select f32. This includes the real
parts supplied as sample values. A Python float beside them selects f64.
The package never imports NumPy. The caller must import it first.
For example, `p.nudft1_direct([np.float32(0)], [np.float32(1)], 1)` returns
`[(1+0j)]`. You can also request f32 with `precision=32`.
Supply an `eps` in the f32 range for fast transforms. The default `1e-6`
is below that range and raises `NufftError` for an f32 call.
A finite input above the f32 range raises `NufftOverflowError`.

The ratio form of `nufft_scratch_len` returns an exact `Fraction` through
the C ratio function. Its numerator and denominator must fit signed i64.
A zero denominator is rejected by `Fraction` before the call.
Transform ratio forms are rounded: points and complex samples use checked
f64 conversion. Their results stay complex numbers, not exact fractions.
The C library uses the buffers supplied by the Python binding. It adds no
allocation for these forms.

```python
from fractions import Fraction
import pyrmathnufft as p

print(p.nudft1_direct([0.0], [1.0], 1))
print(p.nudft1_direct([0], [1], 1))
print(repr(p.nufft_scratch_len(16, Fraction(1, 10**9))))
print(p.nudft1_direct([0.0], [1.0], 1, precision=32))
```

Output:

```
[(1+0j)]
[(1+0j)]
Fraction(32, 1)
[(1+0j)]
```

The shared list marks no ratio or integer form for `nufft_grid_scratch_len`,
`nufft3_scratch_len`, `nufft3`, or `polar`. The grid and type 3 forms need
const dimension parameters that the shared generator does not retain.
`polar` takes a complex value and a covariance structure. These calls keep
their present conversions and results; they have no exact ratio result.

There is no separate uncertainty form for the three scratch length calls:
they return buffer counts. `nudft2_direct` has no native uncertainty call.
`polar` already propagates its covariance input.
`Plan1` keeps its existing stored points and options. Use `precision=32`
when you create a plan for f32. It has no exact ratio result.

## Functions

| Function | Inputs before keyword options | Result |
|---|---|---|
| `nudft1_direct` | `points`, `strengths`, `modes` | type 1 sum by its definition |
| `nudft2_direct` | `points`, `modes` | type 2 sum by its definition |
| `polar` | `value`, `variance` | `Polar(amplitude, amplitude_std_dev, phase, phase_std_dev)` |
| `nufft_scratch_len` | `n`, `eps` | 1D work memory length in complex numbers |
| `nufft1` | `points`, `strengths`, `modes` | fast 1D type 1 sum |
| `nufft2` | `points`, `modes` | fast 1D type 2 sum |
| `nufft_grid_scratch_len` | `shape`, `eps` | 2D/3D work memory length in complex numbers |
| `nufft1_2d` | `points`, `strengths`, `shape` | fast 2D type 1 sum |
| `nufft2_2d` | `points`, `modes`, `shape` | fast 2D type 2 sum |
| `nufft1_3d` | `points`, `strengths`, `shape` | fast 3D type 1 sum |
| `nufft2_3d` | `points`, `modes`, `shape` | fast 3D type 2 sum |
| `nufft3_scratch_len` | `points`, `targets`, `eps` | type 3 work memory length in complex numbers |
| `nufft3` | `points`, `strengths`, `targets` | fast type 3 sum in 1, 2 or 3 dimensions |
| `Plan1` | `modes` | plan for repeated 1D transforms |
| `Plan1.set_points` | `points` | stores points on the plan |
| `Plan1.execute1` | `strengths` | runs type 1 on the plan |
| `Plan1.execute2` | `modes` | runs type 2 on the plan |
| `nufft1_batch` | `points`, `strengths`, `modes` | `count` vectors of type 1 results |
| `nufft2_batch` | `points`, `modes` | `count` vectors of type 2 results |

Not in this language: `nudft1_direct_u`, `nufft1_u`, `nufft2_u`, `nufft1_2d_u`, `nufft2_2d_u`, `nufft1_3d_u`, `nufft2_3d_u`, `nufft3_u`, `Plan1::execute1_u`, `Plan1::execute2_u`, `nufft1_batch_u`, `nufft2_batch_u`.

In Python, pass `std_dev` or `point_std_dev` to the plain function instead of calling a separate `_u` function.

## Direct sums

### nudft1_direct

**In plain words:** Adds up the waves at your scattered points the slow, exact way. Use it to check a fast result, or when you have only a few points.

**Call:** `nudft1_direct(points: Sequence[float], strengths: Sequence[complex], modes: int, *, sign: int = -1, std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> list[complex] | tuple[list[complex], list[tuple[float, float, float]]]`

**Inputs:** `points` are finite angles in radians (period `2 pi`). `strengths` holds one finite complex value per point. `modes` is an integer in `[1, 2^32 - 1]`. `sign`, `std_dev`, `point_std_dev` and `precision` follow the common rules.

**Result:** `modes` complex values for `k = -modes // 2` up to `modes - modes // 2 - 1`. With `std_dev` or `point_std_dev`, returns `(values, variances)`.

**Errors:** Raises `NufftError` when `strengths` and `points` have different lengths, `modes` is out of range, an input is not finite, or a standard deviation is negative or malformed. Raises `NufftOverflowError` when an integer size does not fit.

### nudft2_direct

**In plain words:** Finds the wave sum at your scattered points from evenly numbered modes, the slow and exact way. Use it to check [nufft2](#nufft2).

**Call:** `nudft2_direct(points: Sequence[float], modes: Sequence[complex], *, sign: int = -1, precision: int = 64) -> list[complex]`

**Inputs:** `points` are finite angles in radians (period `2 pi`). `modes` holds `1` to `2^32 - 1` finite complex values, rising from `-len(modes) // 2`. `sign` is `-1` or `1`. `precision` is `64` or `32`. This function has no `std_dev` argument.

**Result:** One complex value for each point. An empty `points` sequence gives `[]`.

**Errors:** Raises `NufftError` when `modes` is empty or too long, a value is not finite, or `sign` or `precision` is invalid.

Example for direct sums:

```python
import pyrmathnufft as p

print(p.nudft1_direct([0.0], [1.0], 3))
print(p.nudft2_direct([0.0], [1.0, 1.0, 1.0]))
```

Output:

```
[(1+0j), (1+0j), (1+0j)]
[(3+0j)]
```

## Uncertainty helper

### polar

**In plain words:** Turns a complex result and its variance into an amplitude and a phase, each with its uncertainty. Use it after a `_u` function.

**Call:** `polar(value: complex, variance: Sequence[float], *, precision: int = 64) -> Polar`

**Inputs:** `value` is a finite number. `variance` is a 3-element sequence `(var_re, var_im, covariance)` of finite numbers with non-negative variances, in the square of the unit of `value`. `precision` is `64` or `32`.

**Result:** A `Polar` named tuple `(amplitude, amplitude_std_dev, phase, phase_std_dev)`. `phase` is in radians in `[-pi, pi]`, and `phase_std_dev` is in radians.

**Errors:** Raises `NufftError` when `value` or `variance` is not finite, `variance` does not have 3 items, a variance is negative, or `value` is zero within its uncertainty.

Example for the uncertainty helper:

```python
import pyrmathnufft as p

print(p.polar(3.0 + 4.0j, (0.01, 0.01, 0.0)))
```

Output:

```
Polar(amplitude=5.0, amplitude_std_dev=0.1, phase=0.9272952180016122, phase_std_dev=0.02)
```

## One dimension

### nufft_scratch_len

**In plain words:** Tells you how many working cells to give to the one-dimensional fast functions. Call it before [nufft1](#nufft1) or [nufft2](#nufft2).

**Call:** `nufft_scratch_len(n: int, eps: float = 1e-6, *, precision: int = 64) -> int`

**Inputs:** `n` is the mode count, an integer at least `1`. `eps` is the tolerance in `[1e-12, 0.1]` (`precision=64`) or `[1e-5, 0.1]` (`precision=32`).

**Result:** The number of complex scratch cells needed by the underlying C library. Python allocates this buffer for you automatically.

**Errors:** Raises `NufftError` when `n` is zero or negative, or `eps` or `precision` is invalid. Raises `NufftOverflowError` on size overflow.

### nufft1

**In plain words:** Fast version of [nudft1_direct](#nudft1_direct). It turns values at scattered points into evenly numbered Fourier modes, to the accuracy `eps` that you choose.

**Call:** `nufft1(points: Sequence[float], strengths: Sequence[complex], modes: int, *, sign: int = -1, eps: float = 1e-6, std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> list[complex] | tuple[list[complex], list[tuple[float, float, float]]]`

**Inputs:** `points` are finite angles in radians. `strengths` holds one finite complex value per point. `modes` is at least `1`. `sign`, `eps`, `std_dev`, `point_std_dev` and `precision` follow the common rules.

**Result:** `modes` complex values rising from `-modes // 2`. With `std_dev` or `point_std_dev`, returns `(values, variances)`.

**Errors:** Raises `NufftError` when lengths disagree, `modes` is invalid, a value is not finite, `eps` is out of range, or a standard deviation is invalid. Raises `NufftOverflowError` on size overflow.

### nufft2

**In plain words:** Fast version of [nudft2_direct](#nudft2_direct). It finds the wave sum at scattered points from evenly numbered modes, to the accuracy `eps`.

**Call:** `nufft2(points: Sequence[float], modes: Sequence[complex], *, sign: int = -1, eps: float = 1e-6, std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> list[complex] | tuple[list[complex], list[tuple[float, float, float]]]`

**Inputs:** `points` are finite angles in radians. `modes` is a non-empty sequence of finite complex values rising from `-len(modes) // 2`. `std_dev` gives the uncertainty of the modes. `sign`, `eps`, `point_std_dev` and `precision` follow the common rules.

**Result:** One complex value per point. With `std_dev` or `point_std_dev`, returns `(values, variances)`.

**Errors:** Raises `NufftError` when `modes` is empty, a value is not finite, `eps` is out of range, or a standard deviation is invalid. Raises `NufftOverflowError` on size overflow.

Example for one dimension:

```python
import pyrmathnufft as p

print(p.nufft_scratch_len(16, 1e-6))
print(p.nufft1([0.0], [1.0], 3))
print(p.nufft2([0.0], [1.0, 1.0, 1.0]))
```

Output:

```
32
[(0.999999999999218+2.819617309103312e-16j), (0.9999999999977971+0j), (0.999999999999218+7.054942053739668e-17j)]
[(2.999999999996233+2.885130165441762e-16j)]
```

## Two and three dimensions

### nufft_grid_scratch_len

**In plain words:** Tells you how many working cells to give to the two- and three-dimensional fast functions. Call it before any grid function.

**Call:** `nufft_grid_scratch_len(shape: Sequence[int], eps: float = 1e-6, *, precision: int = 64) -> int`

**Inputs:** `shape` is `(n0, n1)` or `(n0, n1, n2)` with each axis an integer at least `1`. `eps` and `precision` follow the common rules.

**Result:** The number of complex scratch cells for the grid. Python allocates this buffer for you automatically.

**Errors:** Raises `NufftError` when `shape` does not have 2 or 3 positive integers, or `eps` or `precision` is invalid. Raises `NufftOverflowError` on size overflow.

### nufft1_2d

**In plain words:** The type 1 transform for points in a plane. It turns values at scattered points `(x, y)` into a two-dimensional block of Fourier modes.

**Call:** `nufft1_2d(points: Sequence[Any], strengths: Sequence[complex], shape: Sequence[int], *, sign: int = -1, eps: float = 1e-6, std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> list[complex] | tuple[list[complex], list[tuple[float, float, float]]]`

**Inputs:** `points` holds `(x, y)` pairs in radians (nested or flat). `strengths` has one finite complex value per point. `shape` is `(n0, n1)` with positive integers. `sign`, `eps`, `std_dev`, `point_std_dev` and `precision` follow the common rules.

**Result:** `n0 * n1` complex modes, last axis fastest, each axis rising from `-n // 2`. With `std_dev` or `point_std_dev`, returns `(values, variances)`.

**Errors:** Raises `NufftError` when `shape` does not have 2 positive axes, coordinate count is odd, lengths disagree, a value is not finite, `eps` is out of range, or a standard deviation is invalid. Raises `NufftOverflowError` on size overflow.

### nufft2_2d

**In plain words:** The type 2 transform for points in a plane. It finds the wave sum at scattered points `(x, y)` from a two-dimensional block of modes.

**Call:** `nufft2_2d(points: Sequence[Any], modes: Sequence[complex], shape: Sequence[int], *, sign: int = -1, eps: float = 1e-6, std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> list[complex] | tuple[list[complex], list[tuple[float, float, float]]]`

**Inputs:** `points` holds `(x, y)` pairs in radians. `modes` holds `n0 * n1` finite complex values (last axis fastest). `shape` is `(n0, n1)` with positive integers. `sign`, `eps`, `std_dev`, `point_std_dev` and `precision` follow the common rules.

**Result:** One complex value per point. With `std_dev` or `point_std_dev`, returns `(values, variances)`.

**Errors:** Raises `NufftError` when `shape` is invalid, lengths disagree, a value is not finite, `eps` is out of range, or a standard deviation is invalid. Raises `NufftOverflowError` on size overflow.

### nufft1_3d

**In plain words:** The type 1 transform for points in space. It turns values at scattered points `(x, y, z)` into a three-dimensional block of Fourier modes.

**Call:** `nufft1_3d(points: Sequence[Any], strengths: Sequence[complex], shape: Sequence[int], *, sign: int = -1, eps: float = 1e-6, std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> list[complex] | tuple[list[complex], list[tuple[float, float, float]]]`

**Inputs:** `points` holds `(x, y, z)` triples in radians (nested or flat). `strengths` has one finite complex value per point. `shape` is `(n0, n1, n2)` with positive integers. `sign`, `eps`, `std_dev`, `point_std_dev` and `precision` follow the common rules.

**Result:** `n0 * n1 * n2` complex modes, last axis fastest, each axis rising from `-n // 2`. With `std_dev` or `point_std_dev`, returns `(values, variances)`.

**Errors:** Raises `NufftError` when `shape` does not have 3 positive axes, coordinate count is not a multiple of 3, lengths disagree, a value is not finite, `eps` is out of range, or a standard deviation is invalid. Raises `NufftOverflowError` on size overflow.

### nufft2_3d

**In plain words:** The type 2 transform for points in space. It finds the wave sum at scattered points `(x, y, z)` from a three-dimensional block of modes.

**Call:** `nufft2_3d(points: Sequence[Any], modes: Sequence[complex], shape: Sequence[int], *, sign: int = -1, eps: float = 1e-6, std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> list[complex] | tuple[list[complex], list[tuple[float, float, float]]]`

**Inputs:** `points` holds `(x, y, z)` triples in radians. `modes` holds `n0 * n1 * n2` finite complex values (last axis fastest). `shape` is `(n0, n1, n2)` with positive integers. `sign`, `eps`, `std_dev`, `point_std_dev` and `precision` follow the common rules.

**Result:** One complex value per point. With `std_dev` or `point_std_dev`, returns `(values, variances)`.

**Errors:** Raises `NufftError` when `shape` is invalid, lengths disagree, a value is not finite, `eps` is out of range, or a standard deviation is invalid. Raises `NufftOverflowError` on size overflow.

Example for two and three dimensions:

```python
import pyrmathnufft as p

print(p.nufft_grid_scratch_len((2, 2), 1e-6))
print(p.nufft1_2d([(0.0, 0.0)], [1.0], (2, 2)))
print(p.nufft2_2d([(0.0, 0.0)], [1.0, 1.0, 1.0, 1.0], (2, 2)))
print(p.nufft1_3d([(0.0, 0.0, 0.0)], [1.0], (2, 2, 2)))
print(p.nufft2_3d([(0.0, 0.0, 0.0)], [1.0] * 8, (2, 2, 2)))
```

Output:

```
1056
[(0.999999999998436+5.259876627369194e-16j), (0.9999999999970149+2.3535903246960373e-16j), (0.9999999999970149+2.673878410208542e-16j), (0.999999999995594+0j)]
[(3.99999999998806+7.557126171086987e-16j)]
[(0.9999999999976543+8.162071586863912e-16j), (0.9999999999962331+5.201151785811279e-16j), (0.9999999999962331+5.420382930654571e-16j), (0.999999999994812+2.829232795650041e-16j), (0.9999999999962331+5.279220107769348e-16j), (0.999999999994812+2.456748314198693e-16j), (0.999999999994812+2.6131291964359517e-16j), (0.9999999999933911+0j)]
[(7.999999999964204+2.2239236635007e-15j)]
```

## Type 3: any targets

### nufft3_scratch_len

**In plain words:** Tells you how many working cells to give to [nufft3](#nufft3) and [nufft3_u](#nufft3_u).

**Call:** `nufft3_scratch_len(points: Sequence[float], targets: Sequence[float], eps: float = 1e-6, *, dimension: int = 1, precision: int = 64) -> int`

**Inputs:** `points` and `targets` hold finite coordinates with `dimension` numbers per entry (`dimension` is `1`, `2` or `3`). `eps` and `precision` follow the common rules.

**Result:** The number of complex scratch cells needed for `nufft3`. Python allocates this buffer for you automatically.

**Errors:** Raises `NufftError` when `dimension` is not `1`, `2` or `3`, coordinate counts do not fit `dimension`, a value is not finite, or `eps` is out of range. Raises `NufftOverflowError` when the grid is too large.

### nufft3

**In plain words:** Adds up waves at scattered points and gives the result at any frequencies you choose. Use it when neither the points nor the frequencies are on a grid.

**Call:** `nufft3(points: Sequence[Any], strengths: Sequence[complex], targets: Sequence[Any], *, dimension: int = 1, sign: int = -1, eps: float = 1e-6, std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> list[complex] | tuple[list[complex], list[tuple[float, float, float]]]`

**Inputs:** `points` and `targets` hold finite coordinates with `dimension` numbers per entry (`1`, `2` or `3`); their product is in radians. `strengths` holds one finite complex value per point. `sign`, `eps`, `std_dev`, `point_std_dev` and `precision` follow the common rules.

**Result:** One complex value per target. With `std_dev` or `point_std_dev`, returns `(values, variances)`. Targets are exact.

**Errors:** Raises `NufftError` when `dimension` is invalid, lengths disagree, a value is not finite, `eps` is out of range, or a standard deviation is invalid. Raises `NufftOverflowError` when the grid is too large.

Example for type 3:

```python
import pyrmathnufft as p

print(p.nufft3_scratch_len([0.0, 1.0], [0.0, 2.0], 1e-6))
print(p.nufft3([0.0], [1.0], [0.0, 1.0]))
```

Output:

```
289
[(1+0j), (1+0j)]
```

## Plans and batches

### Plan1

**In plain words:** Makes a plan for one-dimensional transforms of type 1 and 2 with `n` modes. Give it memory and set the points next.

**Call:** `Plan1(modes: int, *, sign: int = -1, eps: float = 1e-6, mode_order: str = "rising", precision: int = 64)`

**Inputs:** `modes` is an integer at least `1`. `sign` is `-1` or `1`. `eps` is the tolerance. `mode_order` is `"rising"` or `"fft"`. `precision` is `64` or `32`.

**Result:** A `Plan1` object that holds the transform settings. Call `set_points` before executing.

**Errors:** Raises `NufftError` when `modes` is zero or negative, or `sign`, `eps`, `mode_order` or `precision` is invalid.

### Plan1.set_points

**In plain words:** Gives a plan its points. It sorts them into grid cells one time.

**Call:** `plan.set_points(points: Sequence[float]) -> None`

**Inputs:** `points` is a sequence of real angles in radians.

**Result:** Stores the points on the plan for later `execute1` and `execute2` calls.

**Errors:** Raises `NufftError` when `points` contains a non-numeric value. Non-finite values fail on execution.

### Plan1.execute1

**In plain words:** Runs the type 1 transform with the plan. Use it for each new vector of strengths.

**Call:** `plan.execute1(strengths: Sequence[complex], *, std_dev: Any = None, point_std_dev: Any = None) -> list[complex] | tuple[list[complex], list[tuple[float, float, float]]]`

**Inputs:** `strengths` holds one finite complex value per stored point. `std_dev` and `point_std_dev` follow the common rules, except `point_std_dev` must be zero because the plan delegates to the batch path.

**Result:** `modes` complex values in the `mode_order` of the plan. With `std_dev` or `point_std_dev`, returns `(values, variances)`.

**Errors:** Raises `NufftError` when lengths disagree, a value is not finite, or `std_dev` or `point_std_dev` is invalid.

### Plan1.execute2

**In plain words:** Runs the type 2 transform with the plan. Use it for each new vector of modes.

**Call:** `plan.execute2(modes: Sequence[complex], *, std_dev: Any = None, point_std_dev: Any = None) -> list[complex] | tuple[list[complex], list[tuple[float, float, float]]]`

**Inputs:** `modes` holds `plan.modes` finite complex values in the `mode_order` of the plan. `std_dev` and `point_std_dev` follow the common rules; with uncertainties, `mode_order` must be `"rising"` and `point_std_dev` must be zero.

**Result:** One complex value per stored point. With `std_dev` or `point_std_dev`, returns `(values, variances)`.

**Errors:** Raises `NufftError` when `len(modes) != plan.modes`, a value is not finite, `mode_order` is `"fft"` with uncertainties, or a standard deviation is invalid.

### nufft1_batch

**In plain words:** Runs the type 1 transform on many strength vectors that share the same points. Use it to save time when only the data changes.

**Call:** `nufft1_batch(points: Sequence[float], strengths: Sequence[complex], modes: int, *, count: int = 1, sign: int = -1, eps: float = 1e-6, mode_order: str = "rising", std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> list[complex] | tuple[list[complex], list[tuple[float, float, float]]]`

**Inputs:** `points` are finite angles in radians. `strengths` holds `count` vectors of `len(points)` finite complex values, one after another. `modes` and `count` are integers at least `1`. `mode_order` is `"rising"` or `"fft"`. With uncertainties, `point_std_dev` must be zero.

**Result:** `count * modes` complex values, one result vector after another. With `std_dev` or `point_std_dev`, returns `(values, variances)` where `variances` has length `modes` and serves all vectors.

**Errors:** Raises `NufftError` when `count` is zero, lengths do not fit `count`, a value is not finite, `point_std_dev` is non-zero, or an option is invalid. Raises `NufftOverflowError` on size overflow.

### nufft2_batch

**In plain words:** Runs the type 2 transform on many mode vectors that share the same points.

**Call:** `nufft2_batch(points: Sequence[float], modes: Sequence[complex], *, count: int = 1, sign: int = -1, eps: float = 1e-6, mode_order: str = "rising", std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> list[complex] | tuple[list[complex], list[tuple[float, float, float]]]`

**Inputs:** `points` are finite angles in radians. `modes` holds `count` vectors of `n` finite complex values, one after another. `count` is an integer at least `1`. `mode_order` is `"rising"` or `"fft"`. With uncertainties, `mode_order` must be `"rising"` and `point_std_dev` must be zero.

**Result:** `count * len(points)` complex values, one result vector after another. With `std_dev` or `point_std_dev`, returns `(values, variances)` where `variances` has length `len(points)` and serves all vectors.

**Errors:** Raises `NufftError` when `count` is zero, lengths do not fit `count`, `mode_order` is `"fft"` with uncertainties, `point_std_dev` is non-zero, a value is not finite, or an option is invalid. Raises `NufftOverflowError` on size overflow.

Example for plans and batches:

```python
import pyrmathnufft as p

plan = p.Plan1(3)
plan.set_points([0.0])
print(plan.execute1([1.0]))
print(plan.execute2([1.0, 1.0, 1.0]))
print(p.nufft1_batch([0.0], [1.0, 2.0], 3, count=2))
print(p.nufft2_batch([0.0], [1.0] * 6, count=2))
```

Output:

```
[(0.999999999999218+2.819617309103312e-16j), (0.9999999999977971+0j), (0.999999999999218+7.054942053739668e-17j)]
[(2.999999999996233+2.885130165441762e-16j)]
[(0.999999999999218+2.819617309103312e-16j), (0.9999999999977971+0j), (0.999999999999218+7.054942053739668e-17j), (1.999999999998436+5.639234618206624e-16j), (1.9999999999955942+0j), (1.999999999998436+1.4109884107479335e-16j)]
[(2.999999999996233+2.885130165441762e-16j), (2.999999999996233+2.885130165441762e-16j)]
```

## Errors

A bad argument raises `NufftError`. It names the argument and the reason.

```python
import pyrmathnufft as p

p.nufft1([0.0], [1.0], -1)
```

Output:

```
NufftError: size: must not be negative
```

`NufftOverflowError` means a size is too large for the library.

## Release notes

There is no release yet. See [CHANGELOG.md](https://github.com/ricemath/ricemath-nufft/blob/main/CHANGELOG.md) for the changes of the library.

## Technical notes

### Tests

`tools/gate.sh` builds the C library and runs all tests of `python/tests/` against `target/release`. To run them by hand, from `python/`:

```sh
RICEMATH_NUFFT_LIB=../target/release/libricemath_nufft_capi.so python3 -I -m unittest discover -s tests -t .
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
