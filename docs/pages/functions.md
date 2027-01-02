# ricemath-nufft

**Languages:** [Rust](https://github.com/ricemath/ricemath-nufft/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nufft/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nufft/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nufft/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nufft/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nufft/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nufft/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nufft/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nufft/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nufft/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nufft/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-nufft/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nufft/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nufft/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nufft/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nufft/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nufft/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nufft/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-nufft/blob/main/blood/README.md)

For numbers with an uncertainty, see [the guide](../guide/numbers-with-an-uncertainty.md).

## In plain words

This library adds up waves at points that are not evenly spaced, and it does this fast. You choose the accuracy, and the library can also tell you how uncertain each result is.

## Number types

Each function `name` takes `f64` or, when it is generic, `f32`. A generated `name_f32` form takes `f32` and rounds one time. The `name_u` form takes measured numbers. The `name_ratio` form takes integers and exact ratios. A ratio result is exact when the function has an exact formula in `docs/number-forms.tsv`; otherwise it has the `f64` result of the plain function. A 64-bit integer that `f64` cannot hold is an error.

For example, `nudft1_direct` takes points `[0.0]` as `f64`; the same generic function takes `[0.0_f32]` as `f32`; `nudft1_direct_u` takes measured values in `InputStdDev`; and `nudft1_direct_ratio` takes `[(1, 2)]`. With one point and unit strength, its middle mode is `1 + 0i` for each form. See `docs/number-forms.tsv` for the full list.

**What you can do with it:**

- Turn values measured at scattered points into evenly spaced Fourier modes: [nufft1](#nufft1), [nufft1_2d](#nufft1_2d), [nufft1_3d](#nufft1_3d).
- Do the reverse: find the wave sum at scattered points from evenly spaced modes: [nufft2](#nufft2), [nufft2_2d](#nufft2_2d), [nufft2_3d](#nufft2_3d).
- Go from scattered points to any scattered frequencies you pick: [nufft3](#nufft3).
- Carry the measurement uncertainty of the values and of the point positions through the transform: [nufft1_u](#nufft1_u), [nufft2_u](#nufft2_u), [nufft3_u](#nufft3_u).
- Turn a result and its variance into an amplitude and a phase, each with its uncertainty: [polar](#polar).
- Re-use the same points for many data vectors: [Plan1::new](#plan1new), [nufft1_batch](#nufft1_batch), [nufft2_batch](#nufft2_batch).
- Check a fast result against the slow, exact sum: [nudft1_direct](#nudft1_direct), [nudft2_direct](#nudft2_direct).

**Who uses it:**

- Medical-imaging scientists. Some [MRI](https://en.wikipedia.org/wiki/Magnetic_resonance_imaging) scans sample the signal at points that are not on a grid. A non-uniform transform turns those samples into an image.
- Radio astronomers. An array of dishes measures the sky at scattered spatial frequencies (see [aperture synthesis](https://en.wikipedia.org/wiki/Aperture_synthesis)).
- Scientists with uneven time series. Telescopes and sensors often miss nights or days (see [unevenly spaced time series](https://en.wikipedia.org/wiki/Unevenly_spaced_time_series)). A non-uniform transform finds the frequencies in such data.
- Engineers who must state how sure they are. The `_u` functions give the variance of each output, not only its value.

**Main topics:**

- [Non-uniform discrete Fourier transform](https://en.wikipedia.org/wiki/Non-uniform_discrete_Fourier_transform): the sum that this library computes. The sample points may lie anywhere.
- [Fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform): the fast method for evenly spaced points. This library uses it inside, on a fine grid.
- [Discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform): the plain version, with evenly spaced points and modes.
- [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): how an error in the input becomes an error in the output.
- [Variance](https://en.wikipedia.org/wiki/Variance) and [covariance](https://en.wikipedia.org/wiki/Covariance): how the library reports the uncertainty of a complex result.
- [Interpolation](https://en.wikipedia.org/wiki/Interpolation): how a value between grid points is found from the grid values around it.
- [Machine epsilon](https://en.wikipedia.org/wiki/Machine_epsilon): the limit of accuracy of a floating-point type. The tolerance `eps` that you choose cannot be smaller than this limit.

**A small example.** Two points, at angles 0 and 0.5 radians, both with strength 1. The sum for the middle mode (`k = 0`) has a term `1 · e^0 = 1` from each point, so it is 2. The code in the tests of this library does exactly this:

```rust
use ricemath_nufft::{Complex, Sign, nudft1_direct};
let mut out = [Complex::ZERO; 3];
nudft1_direct(&[0.0, 0.5], &[Complex::new(1.0, 0.0); 2], Sign::Plus, &mut out).unwrap();
assert_eq!(out[1].re, 2.0); // out[1] is the mode k = 0
```

A second small example, with an uncertainty. The number `3 + 4i` has variance 0.01 in each part. [polar](#polar) gives amplitude 5.0 and an amplitude uncertainty of 0.1.

## Words to know

- **point** (also *sample position*): where a sample was taken. In types 1 and 2 it is an angle in [radians](https://en.wikipedia.org/wiki/Radian). Angles that differ by `2 pi` are the same point.
- **strength**: the [complex number](https://en.wikipedia.org/wiki/Complex_number) that belongs to one point. It is the measured value.
- **mode**: one wave of the sum, numbered by the whole number `k`. The wave is `e^(i k x)`, see [Euler's formula](https://en.wikipedia.org/wiki/Euler%27s_formula). Modes run from `-n/2` up.
- **type 1, type 2, type 3**: the three kinds of non-uniform transform. Type 1 goes from scattered points to modes. Type 2 goes from modes to scattered points. Type 3 goes from scattered points to scattered frequencies. The first drawing below shows them.
- **sign**: the sign in the exponent, `e^(-i k x)` ([Sign](#sign) `Minus`) or `e^(i k x)` (`Plus`).
- **eps** (the tolerance): the accuracy that you ask for. Smaller eps costs more time. It must lie in `[1e-12, 0.1]` for `f64` and in `[1e-5, 0.1]` for `f32`.
- **grid**: a fine, evenly spaced set of cells that the fast method uses inside. The [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform) works on it.
- **kernel**: a smooth bump, with <abbr title="The kernel has a nonzero weight only for a short distance around its centre">compact support</abbr>, that spreads each point over a few grid cells. This library uses the <abbr title="The exponential of a semicircle: exp(2.3 w (sqrt(1 - t^2) - 1)), see the kernel drawing below">exponential-of-semicircle</abbr> kernel.
- **deconvolve**: undo the blur that the kernel adds. See [deconvolution](https://en.wikipedia.org/wiki/Deconvolution) and [convolution](https://en.wikipedia.org/wiki/Convolution).
- **scratch**: working memory that you give to a function. The library never allocates memory. A `*_scratch_len` function tells you how much to give.
- **direct sum** ([NUDFT](https://en.wikipedia.org/wiki/Non-uniform_discrete_Fourier_transform)): the sum written out term by term. It is exact but slow. The work grows with points times modes.
- **standard uncertainty**: the [standard deviation](https://en.wikipedia.org/wiki/Standard_deviation) of an input, in the unit of that input.
- **variance** and **covariance**: see [variance](https://en.wikipedia.org/wiki/Variance) and [covariance](https://en.wikipedia.org/wiki/Covariance). A complex result gets three numbers: the variance of the real part, of the imaginary part, and their covariance ([ComplexVariance](#complexvariance)).
- **first derivative rule**: for a position error the library uses the first [derivative](https://en.wikipedia.org/wiki/Derivative) of the result. This is accurate when `k` times the position uncertainty is small against 1.
- **amplitude** and **phase**: the size and the angle of a complex number. See [amplitude](https://en.wikipedia.org/wiki/Amplitude) and [phase](https://en.wikipedia.org/wiki/Phase_%28waves%29).
- **tensor grid**: in two or three dimensions the grid is the [tensor product](https://en.wikipedia.org/wiki/Tensor_product) of one-dimensional grids. The last axis varies fastest in memory.
- **<abbr title="The same bits in the result on every computer, because every sine, cosine and exponential comes from the libm library">bit-identical</abbr>**, **<abbr title="The library does not use the standard library or a heap, so it also runs on small chips">no_std</abbr>**: two facts about the build. See [floating point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) for the number format.
- **`f32`, `f64`**: [single](https://en.wikipedia.org/wiki/Single-precision_floating-point_format) and [double](https://en.wikipedia.org/wiki/Double-precision_floating-point_format) precision numbers.

![Three rows of dots on a line. Type 1 goes from scattered points to regular Fourier modes. Type 2 goes from regular modes to scattered points. Type 3 goes from scattered points to scattered frequencies.](../images/nufft-three-types.svg)

## How the parts fit together

![A flow chart: choose eps, ask for the scratch length, transform; then add uncertainty, re-use points for many vectors, or check against the direct sums; polar turns a result and variance into amplitude and phase.](../images/nufft-call-map.svg)

The usual order of calls:

1. Choose `eps` and the [sign](#sign).
2. Ask for the size of the scratch memory: [nufft_scratch_len](#nufft_scratch_len) (one dimension), [nufft_grid_scratch_len](#nufft_grid_scratch_len) (two or three dimensions) or [nufft3_scratch_len](#nufft3_scratch_len) (type 3). Make a slice of that many [Complex](#complex) zeros.
3. Call the transform.

The function groups:

- **Direct sums** ([nudft1_direct](#nudft1_direct), [nudft1_direct_u](#nudft1_direct_u), [nudft2_direct](#nudft2_direct)): slow and exact. Use them to check a fast result, or when you have few points.
- **One dimension** ([nufft1](#nufft1), [nufft2](#nufft2) and the `_u` forms): the fast versions of the direct sums.
- **Two and three dimensions** ([nufft1_2d](#nufft1_2d) to [nufft2_3d_u](#nufft2_3d_u)): the same idea on a grid with two or three axes.
- **Type 3** ([nufft3](#nufft3), [nufft3_u](#nufft3_u)): the targets are any frequencies, in one, two or three dimensions.
- **Plans and batches** ([Plan1::new](#plan1new), [nufft1_batch](#nufft1_batch), [nufft2_batch](#nufft2_batch)): use these when the points stay the same and the data changes.
- **The `_u` forms** give the same values as the plain forms, plus a variance for each output. Pass the uncertainties in [InputStdDev](#inputstddev) (one dimension) or [GridStdDev](#gridstddev) (more dimensions).
- **[polar](#polar)** turns a value and its variance into amplitude and phase.

How a fast type 1 transform works:

![Three boxes in a row: spread each point onto a fine grid with a smooth kernel, take a fast Fourier transform of the grid, divide each mode by the Fourier transform of the kernel. Below, orange points sit above a row of grid cells.](../images/nufft-type1-steps.svg)

The kernel is the smooth bump that spreads a point over a few cells. Its width grows as `eps` shrinks:

![A bell-shaped curve. The weight is 1 at distance 0 and falls to nearly 0 at 6 grid cells on each side. The curve is the kernel for width 12, which is the width for eps = 1e-6.](../images/nufft-kernel.svg)

## Types

These types carry the data. They have no section of their own below.

- **<a id="complex"></a>Complex**: a [complex number](https://en.wikipedia.org/wiki/Complex_number) `re + i im` with two floats, real part first. `Complex::new(re, im)` makes one. `Complex::ZERO` is 0. You can add, subtract and multiply them.
- **<a id="sign"></a>Sign**: `Minus` means the kernel `e^(-i k x)`. `Plus` means `e^(i k x)`.
- **<a id="complexvariance"></a>ComplexVariance**: the variance of the real part (`re`), the variance of the imaginary part (`im`) and the `covariance` of the two. `ComplexVariance::ZERO` means no uncertainty.
- **Polar**: `amplitude`, `amplitude_std_dev`, `phase` (radians, from `-pi` to `pi`) and `phase_std_dev` (radians).
- **<a id="inputstddev"></a>InputStdDev**: the standard uncertainties of the inputs of the one-dimensional `_u` functions. Field `strengths` holds one [Complex](#complex) per sample (the uncertainty of the real and of the imaginary part), or one for all. Field `points` holds one value per point in radians, or one for all. Give `&[0]` for exact positions. All errors are independent.
- **<a id="gridstddev"></a>GridStdDev**: the same for the grid and type 3 functions. Field `points` holds one array per point, with one uncertainty per axis, or one array for all points.
- **ModeOrder**: `Rising` lists modes from `-n/2` to `n - n/2 - 1`. `Fft` lists `0, 1, ...`, then the negative modes, as an FFT gives them.
- **BatchSetup**: `count` (number of vectors, not zero), `sign`, `eps` and `mode_order`. **Memory**: `order` (a `usize` slice for point numbers) and `scratch`.
- **Float**: the sealed trait for `f32` and `f64`. **Error**: why a function gave no result: `InvalidInput { name, reason }`, `Length { name, expected, found }`, `Overflow { function }` or `Write`.

Every function in the sections below keeps its output unchanged when it returns an error, except where the section says otherwise.

## Direct sums

These functions write the sum out term by term. They are slow and exact. The fast functions copy their rules.

### nudft1_direct

**In plain words:** Adds up the waves at your scattered points the slow, exact way. Use it to check a fast result, or when you have only a few points.

**Inputs:** `points`: angles in radians, finite, period `2 pi`. `strengths`: one finite [Complex](#complex) per point. `sign`: [Sign](#sign). `out`: a slice for the result, with 1 to `2^32 - 1` items.

**Result:** `out[i]` is the sum over all points `j` of `strengths[j] e^(-+i k points[j])`, with `k = i - out.len() / 2`. With no points the result is 0.

**It fails when:** `strengths` has a different length from `points`; `out` is empty or has more than `2^32 - 1` items ([Error::Length](#types)); a point or a strength is not finite ([Error::InvalidInput](#types)). `out` is then unchanged.

**Method:** The defining sum, one term for each point and each mode.

**More detail:** Each output is one mode `k`. The sum is the [non-uniform discrete Fourier transform](https://en.wikipedia.org/wiki/Non-uniform_discrete_Fourier_transform) of type 1. The work is `points.len() * out.len()`, so it is slow for many points. The fast functions are faster, but they match this result only to the tolerance `eps`.

**How it fits:** The fast version is [nufft1](#nufft1). With uncertainties, use [nudft1_direct_u](#nudft1_direct_u). The type 2 direct sum is [nudft2_direct](#nudft2_direct).

**Sources:** Non-uniform discrete Fourier transform (not read). Method: `docs/methods/nudft.md#nudft1_direct`.

### nudft1_direct_u

**In plain words:** The same slow, exact sum as [nudft1_direct](#nudft1_direct), plus the uncertainty of each output. Use it when you want to know how sure each mode is.

**Inputs:** `points`, `strengths`, `sign` and `out` as in [nudft1_direct](#nudft1_direct). `std_dev`: an [InputStdDev](#inputstddev); `strengths` and `points` each have one item per point, or one item for all; each value is finite and not negative. `variance`: a slice of [ComplexVariance](#complexvariance) with the same length as `out`.

**Result:** `out` is the same as the result of [nudft1_direct](#nudft1_direct), bit for bit. `variance[i]` is the variance of the real part, of the imaginary part, and their covariance.

**It fails when:** `variance` has another length than `out`; a `std_dev` list has a wrong length or a value that is negative or not finite (the error names `std_dev` or `point_std_dev`); and every reason of [nudft1_direct](#nudft1_direct). The outputs are then unchanged.

**Method:** Exact linear propagation for the strengths and the first derivative for the positions.

**More detail:** The sum is linear in the strengths, so their part of the variance is exact. A position error moves a term by `i k` times that term, so the library uses the first [derivative](https://en.wikipedia.org/wiki/Derivative). This is correct when `k` times the position uncertainty is small against 1. All input errors are independent (see [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty)). The sign of the exponent has no effect on the position part.

**How it fits:** [nufft1_u](#nufft1_u) is the fast version. Use [polar](#polar) to turn a result and its variance into amplitude and phase.

**Sources:** Propagation of uncertainty (not read). Method: `docs/methods/nudft.md#nudft1_direct_u`.

### nudft2_direct

**In plain words:** Finds the wave sum at your scattered points from evenly numbered modes, the slow and exact way. Use it to check [nufft2](#nufft2).

**Inputs:** `points`: finite angles in radians (reduced modulo `2 pi`). `modes`: finite [Complex](#complex) values, not empty, at most `2^32 - 1`. `sign`: [Sign](#sign). `out`: one item for each point.

**Result:** `out[j]` is the sum over modes `k` of `modes[k] e^(-+i k points[j])`. Modes rise from `-modes.len()/2`. An empty point list gives an empty output.

**It fails when:** `out` has another length than `points`; a value is not finite; `modes` is empty or has more than `2^32 - 1` items. The error names `out`, `points` or `modes`.

**Method:** The defining sum, one term for each mode and each point.

**More detail:** This is type 2: from modes to points. Each output is a trigonometric sum, like a [Fourier series](https://en.wikipedia.org/wiki/Fourier_series) at the point `x`. The work is `points.len() * modes.len()`.

**How it fits:** The fast version is [nufft2](#nufft2). The type 1 direct sum is [nudft1_direct](#nudft1_direct).

**Sources:** Fourier series (not read). Method: `docs/methods/line.md#nudft2_direct`.

## Uncertainty helper

### polar

**In plain words:** Turns a complex result and its variance into an amplitude and a phase, each with its uncertainty. Use it after a `_u` function.

**Inputs:** `value`: a finite [Complex](#complex). `variance`: a [ComplexVariance](#complexvariance) with finite values; the two variances are not negative.

**Result:** A `Polar` with `amplitude`, `amplitude_std_dev`, `phase` (radians, from `-pi` to `pi`) and `phase_std_dev` (radians).

**It fails when:** `value` or `variance` is not finite, or a variance is negative; or `value` is zero within its uncertainty. Then its squared amplitude is not above the largest variance in any direction, so the phase has no meaning. The error is `Error::InvalidInput`.

**Method:** The first derivative of amplitude and phase with respect to the real and the imaginary part.

**More detail:** The amplitude is the [absolute value](https://en.wikipedia.org/wiki/Absolute_value) of the complex number. The phase is its angle, found with [atan2](https://en.wikipedia.org/wiki/Atan2). The uncertainty of the amplitude is the spread of the result along the direction of the number. The uncertainty of the phase is the spread across that direction, divided by the amplitude. In the tests, `3 + 4i` with variance 0.01 in each part gives amplitude 5.0 and an amplitude uncertainty of 0.1.

**How it fits:** Feed it one output of [nufft1_u](#nufft1_u), [nufft2_u](#nufft2_u), [nufft3_u](#nufft3_u) or a grid `_u` function, with its [ComplexVariance](#complexvariance).

**Sources:** Propagation of uncertainty (not read); atan2 (not read). Method: `docs/methods/uncertainty.md#polar`.

## One dimension

The modes of these functions rise from `-n/2`. Points are angles in radians with period `2 pi`.

### nufft_scratch_len

**In plain words:** Tells you how many working cells to give to the one-dimensional fast functions. Call it before [nufft1](#nufft1) or [nufft2](#nufft2).

**Inputs:** `n`: the number of modes, at least 1. `eps`: the tolerance, finite, in `[1e-12, 0.1]` for `f64` or `[1e-5, 0.1]` for `f32`.

**Result:** The number of [Complex](#complex) scratch elements: twice the next power of two of `max(n, kernel_width)`.

**It fails when:** `eps` is not finite or outside its range (the error names `eps`); `n` is zero; or the size overflows. For [nufft1_u](#nufft1_u) ask for `2 * n + 1` modes, to include the doubled frequencies.

**Method:** The kernel width follows `eps`; the grid is a power of two, so the FFT can use its fast form.

**More detail:** The kernel width is 7 cells for `eps = 0.1`. It grows by one each time `eps` falls below the next power of ten (for example, it is 12 for `eps = 1e-6`). The grid is oversampled: it has twice the next power of two that is at least `max(n, width)`. Extra scratch is accepted. A smaller `eps` gives a wider kernel and so costs more time.

**How it fits:** Call it before [nufft1](#nufft1), [nufft2](#nufft2), [nufft1_u](#nufft1_u) and [nufft2_u](#nufft2_u). For two or three dimensions use [nufft_grid_scratch_len](#nufft_grid_scratch_len).

**Sources:** definition in this repository. Method: `docs/methods/line.md#nufft_scratch_len`.

### nufft1

**In plain words:** Fast version of [nudft1_direct](#nudft1_direct). It turns values at scattered points into evenly numbered Fourier modes, to the accuracy `eps` that you choose.

**Inputs:** `points`: finite angles in radians (reduced modulo `2 pi`). `strengths`: one finite [Complex](#complex) per point. `sign`: [Sign](#sign). `eps`: tolerance, in `[1e-12, 0.1]` (`f64`) or `[1e-5, 0.1]` (`f32`). `out`: the modes, not empty. `scratch`: at least [nufft_scratch_len](#nufft_scratch_len)`(out.len(), eps)` cells.

**Result:** `out[i]` is the sum over points `j` of `strengths[j] e^(sign i k points[j])` with `k = i - out.len()/2`; the modes rise from `-out.len()/2`.

**It fails when:** a length is wrong, a value is not finite, `eps` is out of range or `scratch` is too short. The error names `strengths`, `points`, `out`, `eps` or `scratch`.

**Method:** Spread the strengths onto a grid with an exponential-of-semicircle kernel, take an FFT, then deconvolve.

**More detail:** This is a type 1 [non-uniform fast Fourier transform](https://en.wikipedia.org/wiki/Non-uniform_fast_Fourier_transform). Each point puts its strength on a few nearby grid cells, weighted by the kernel. A [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform) of the grid then gives all modes at once. A last step divides each mode by the Fourier transform of the kernel, which removes the blur. The kernel is the one of Barnett, Magland and af Klinteberg (2019), as `PROVENANCE.md` lists. The spread costs a few cells for each point and the FFT costs about `N log N` for a grid of `N` cells, so the work does not grow with the product of points and modes.

**How it fits:** Check it against [nudft1_direct](#nudft1_direct). Get `scratch` from [nufft_scratch_len](#nufft_scratch_len). For uncertainties use [nufft1_u](#nufft1_u). For many vectors with the same points use [nufft1_batch](#nufft1_batch).

**Sources:** A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel (not read); Fast Fourier Transforms for Nonequispaced Data (not read); Accelerating the Nonuniform Fast Fourier Transform (not read); Non-uniform fast Fourier transform (not read). Method: `docs/methods/line.md#nufft1`.

### nufft2

**In plain words:** Fast version of [nudft2_direct](#nudft2_direct). It finds the wave sum at scattered points from evenly numbered modes, to the accuracy `eps`.

**Inputs:** `points`: finite angles in radians (period `2 pi`). `modes`: finite [Complex](#complex) values, not empty. `sign`: [Sign](#sign). `eps`: tolerance as in [nufft1](#nufft1). `out`: one item for each point. `scratch`: at least [nufft_scratch_len](#nufft_scratch_len)`(modes.len(), eps)` cells.

**Result:** `out[j]` is the sum over modes `k` of `modes[k] e^(sign i k points[j])`. Modes rise from `-modes.len()/2`.

**It fails when:** a length is wrong, a value is not finite, `modes` is empty, `eps` is out of range or `scratch` is too short. The error names `out`, `points`, `modes`, `eps` or `scratch`.

**Method:** Deconvolve the modes, take an FFT onto a fine grid, then interpolate the grid at each point with the kernel.

**More detail:** This is type 2: it runs the steps of [nufft1](#nufft1) in the other direction. The modes are first divided by the Fourier transform of the kernel. An FFT then gives the values on a fine grid. Each output is a kernel-weighted [interpolation](https://en.wikipedia.org/wiki/Interpolation) of the grid cells next to its point.

**How it fits:** It is the partner of [nufft1](#nufft1). Check it against [nudft2_direct](#nudft2_direct). For uncertainties use [nufft2_u](#nufft2_u). For many vectors use [nufft2_batch](#nufft2_batch).

**Sources:** A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel (not read); Fast Fourier Transforms for Nonequispaced Data (not read); Accelerating the Nonuniform Fast Fourier Transform (not read); Non-uniform fast Fourier transform (not read). Method: `docs/methods/line.md#nufft2`.

### nufft1_u

**In plain words:** [nufft1](#nufft1) plus the uncertainty of each mode. Use it when your strengths or your point positions are measured values with errors.

**Inputs:** The inputs of [nufft1](#nufft1), plus `std_dev` ([InputStdDev](#inputstddev), independent errors) and `variance` (one [ComplexVariance](#complexvariance) for each output). `scratch` must hold [nufft_scratch_len](#nufft_scratch_len) cells for `2 * out.len() + 1` modes.

**Result:** `out` has the same bits as the result of [nufft1](#nufft1). `variance[i]` is the variance of the real part, of the imaginary part and their covariance.

**It fails when:** [nufft1](#nufft1) fails; a `std_dev` list has a wrong length, or a value that is negative or not finite (the error names `std_dev`); `variance` has the wrong length (the error names `variance`). The outputs are then unchanged.

**Method:** Exact linear rule for the strengths and the first derivative for the positions, both as Fourier sums at twice each mode.

**More detail:** The squares of Fourier waves are waves at twice the frequency. So the variances come from more fast transforms, not from a slow sum. The strength part is exact. The position part uses the first derivative, and it needs `abs(k)` times the position uncertainty to be small against 1. All errors are independent (see [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty)).

**How it fits:** Pass the result to [polar](#polar) for amplitude and phase. The direct form is [nudft1_direct_u](#nudft1_direct_u). The type 2 partner is [nufft2_u](#nufft2_u).

**Sources:** same as `nufft1`. Method: `none`.

### nufft2_u

**In plain words:** [nufft2](#nufft2) plus the uncertainty of each output value. Use it when the modes or the point positions are measured values with errors.

**Inputs:** The inputs of [nufft2](#nufft2), plus `std_dev` ([InputStdDev](#inputstddev)) and `variance` (one [ComplexVariance](#complexvariance) for each point). `std_dev.strengths` has one pair for each mode or one pair for all modes. `std_dev.points` has one value for each output point or one for all.

**Result:** `out` has the same bits as the result of [nufft2](#nufft2). `variance[j]` is the variance of the real part, of the imaginary part and their covariance.

**It fails when:** [nufft2](#nufft2) fails; `std_dev` has a wrong length or an invalid value (the error names `std_dev`); `variance` has the wrong length (the error names `variance`). The outputs are then unchanged.

**Method:** Exact linear rule for the modes and the first derivative for the positions, using extra transforms.

**More detail:** The mode errors give an exact variance. The position error uses the first derivative, which is one more transform with the factor `i k` on each mode. A position error changes only its own output value. All errors are independent.

**How it fits:** Pass an output and its variance to [polar](#polar). The type 1 partner is [nufft1_u](#nufft1_u). The direct sum for the values is [nudft2_direct](#nudft2_direct).

**Sources:** same as `nufft2`. Method: `none`.

## Two and three dimensions

In these functions the modes have one axis for each dimension. The shape `[n0, n1]` or `[n0, n1, n2]` gives the number of modes on each axis. Each axis rises from `-shape[axis]/2`. The last axis varies fastest in memory. Points are arrays `[x0, x1]` or `[x0, x1, x2]` of angles in radians, reduced modulo `2 pi`. The scratch size is the same for the plain and the `_u` form: [nufft_grid_scratch_len](#nufft_grid_scratch_len).

### nufft_grid_scratch_len

**In plain words:** Tells you how many working cells to give to the two- and three-dimensional fast functions. Call it before any grid function.

**Inputs:** `shape`: the number of modes on each axis (`[n0, n1]` or `[n0, n1, n2]`), none zero. `eps`: tolerance, finite, in `[1e-12, 0.1]` (`f64`) or `[1e-5, 0.1]` (`f32`).

**Result:** The number of [Complex](#complex) scratch elements. All grid functions, including the `_u` forms, use this size.

**It fails when:** an axis is zero, the number of dimensions is not two or three, the size overflows, or `eps` is out of range.

**Method:** Each axis uses the grid size of [nufft_scratch_len](#nufft_scratch_len) for `2 * n + 1` modes; the scratch is the product of these sizes plus the longest axis.

**More detail:** Each axis has its own power-of-two grid, with room for the doubled frequencies that the `_u` forms use. The scratch holds the whole grid, so its size is the product of the axis sizes plus the length of the longest axis. This grows quickly with the number of dimensions: a three-dimensional grid needs much more memory than a line. Extra scratch is accepted.

**How it fits:** It sizes the memory for [nufft1_2d](#nufft1_2d), [nufft2_2d](#nufft2_2d), [nufft1_3d](#nufft1_3d), [nufft2_3d](#nufft2_3d) and their `_u` forms. For one dimension use [nufft_scratch_len](#nufft_scratch_len).

**Sources:** definition in this repository. Method: `docs/methods/grid.md#nufft_grid_scratch_len`.

### nufft1_2d

**In plain words:** The type 1 transform for points in a plane. It turns values at scattered points `(x, y)` into a two-dimensional block of Fourier modes.

**Inputs:** `points`: `[x, y]` pairs of finite angles in radians. `strengths`: one finite [Complex](#complex) for each point. `shape`: `[n0, n1]`, none zero. `sign`, `eps`. `out`: `n0 * n1` items. `scratch`: at least [nufft_grid_scratch_len](#nufft_grid_scratch_len)`(shape, eps)` cells.

**Result:** `out` holds the modes; the last axis varies fastest. Each axis rises from `-shape[axis]/2`.

**It fails when:** a value is not finite; an axis is zero; the size overflows; an input or output length is wrong; `scratch` is short; `eps` is out of range.

**Method:** Spread onto a tensor grid with the exponential-of-semicircle kernel, a Fourier sum along each axis, then deconvolve.

**More detail:** This is [nufft1](#nufft1) with one more axis. Each point is spread on a small square of grid cells, with the product of one-dimensional kernel weights. Then an FFT runs along each axis. The time grows quickly with the dimension (see the measured times in the README). The grid tests check that both signs and both transform types agree with the direct sums to 10 `eps`, in relative L2 error and in absolute error scaled by the sum of the input amplitudes.

**How it fits:** The three-dimensional version is [nufft1_3d](#nufft1_3d). Its inverse partner is [nufft2_2d](#nufft2_2d). With uncertainties use [nufft1_2d_u](#nufft1_2d_u).

**Sources:** A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel (not read); Fast Fourier Transforms for Nonequispaced Data (not read); Accelerating the Nonuniform Fast Fourier Transform (not read). Method: `docs/methods/grid.md#nufft1_2d`.

### nufft1_2d_u

**In plain words:** [nufft1_2d](#nufft1_2d) plus the uncertainty of each mode. Use it when strengths or positions are measured values with errors.

**Inputs:** The inputs of [nufft1_2d](#nufft1_2d), plus `std_dev` ([GridStdDev](#gridstddev)) and `buffers`: the pair `(out, variance)`. `std_dev.strengths` has one pair for each sample or one for all. `std_dev.points` has one `[f; 2]` for each point or one for all, in radians. Each component is finite and not negative.

**Result:** `out` has the same bits as [nufft1_2d](#nufft1_2d). `variance` has one [ComplexVariance](#complexvariance) for each output. Zero uncertainties give zero covariance.

**It fails when:** [nufft1_2d](#nufft1_2d) fails; a `std_dev` list has a wrong length or a value that is negative or not finite (the error names `std_dev`); `variance` has not the length of `out`.

**Method:** The exact linear rule through doubled frequencies for strengths; the first derivative for positions.

**More detail:** All strengths, samples and position axes have independent errors. The strength part is exact up to the error of the transform. The position part is the first derivative, one more set of sums for each axis.

**How it fits:** Convert any result with [polar](#polar). The plain form is [nufft1_2d](#nufft1_2d). The type 2 partner is [nufft2_2d_u](#nufft2_2d_u).

**Sources:** same as `nufft1_2d`. Method: `none`.

### nufft2_2d

**In plain words:** The type 2 transform for points in a plane. It finds the wave sum at scattered points `(x, y)` from a two-dimensional block of modes.

**Inputs:** `points`: `[x, y]` pairs of finite angles in radians. `modes`: `n0 * n1` finite [Complex](#complex) values. `shape`: `[n0, n1]`. `sign`, `eps`. `out`: one item for each point. `scratch`: at least [nufft_grid_scratch_len](#nufft_grid_scratch_len)`(shape, eps)` cells.

**Result:** `out[j]` is the sum over all modes of the mode times `e^(sign i (k0 x + k1 y))` at point `j`. Each axis rises from `-shape[axis]/2`.

**It fails when:** a value is not finite; an axis is zero; the size overflows; a length is wrong; `scratch` is short; `eps` is out of range.

**Method:** Deconvolve the modes, take an FFT along each axis, then interpolate the grid at each point.

**More detail:** This runs [nufft1_2d](#nufft1_2d) backwards. Each output value is read from a small square of grid cells around its point, weighted by the kernel.

**How it fits:** Its type 1 partner is [nufft1_2d](#nufft1_2d). For three axes use [nufft2_3d](#nufft2_3d). With uncertainties use [nufft2_2d_u](#nufft2_2d_u).

**Sources:** A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel (not read); Fast Fourier Transforms for Nonequispaced Data (not read); Accelerating the Nonuniform Fast Fourier Transform (not read). Method: `docs/methods/grid.md#nufft2_2d`.

### nufft2_2d_u

**In plain words:** [nufft2_2d](#nufft2_2d) plus the uncertainty of each output value.

**Inputs:** The inputs of [nufft2_2d](#nufft2_2d), plus `std_dev` ([GridStdDev](#gridstddev)) and `buffers`: the pair `(out, variance)`. `std_dev.strengths` has the uncertainty of the modes, one for each mode or one for all. `std_dev.points` has one `[f; 2]` for each output point, or one for all.

**Result:** `out` has the same bits as [nufft2_2d](#nufft2_2d). `variance` has one [ComplexVariance](#complexvariance) for each output. Zero uncertainties give zero covariance.

**It fails when:** [nufft2_2d](#nufft2_2d) fails; a `std_dev` list has a wrong length or an invalid value (the error names `std_dev`); `variance` has not the length of `out`.

**Method:** The exact linear rule through doubled frequencies for the modes; the first derivative for the positions.

**More detail:** All components are independent. A position error changes only the output at that point. The derivative needs one extra transform for each axis.

**How it fits:** Use [polar](#polar) on a result. The plain form is [nufft2_2d](#nufft2_2d). The type 1 partner is [nufft1_2d_u](#nufft1_2d_u).

**Sources:** same as `nufft2_2d`. Method: `none`.

### nufft1_3d

**In plain words:** The type 1 transform for points in space. It turns values at scattered points `(x, y, z)` into a three-dimensional block of Fourier modes.

**Inputs:** `points`: `[x, y, z]` triples of finite angles in radians. `strengths`: one finite [Complex](#complex) for each point. `shape`: `[n0, n1, n2]`, none zero. `sign`, `eps`. `out`: `n0 * n1 * n2` items. `scratch`: at least [nufft_grid_scratch_len](#nufft_grid_scratch_len)`(shape, eps)` cells.

**Result:** `out` holds the modes; the last axis varies fastest. Each axis rises from `-shape[axis]/2`.

**It fails when:** a value is not finite; an axis is zero; the size overflows; a length is wrong; `scratch` is short; `eps` is out of range.

**Method:** Spread onto a tensor grid with the exponential-of-semicircle kernel, a Fourier sum along each axis, then deconvolve.

**More detail:** It is [nufft1_2d](#nufft1_2d) with a third axis. Each point is spread on a small cube of grid cells. The memory and the time grow fast with each added axis, so keep the shape as small as the task allows. The README lists measured times.

**How it fits:** Its type 2 partner is [nufft2_3d](#nufft2_3d). With uncertainties use [nufft1_3d_u](#nufft1_3d_u). For one or two axes see [nufft1](#nufft1) and [nufft1_2d](#nufft1_2d).

**Sources:** A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel (not read); Fast Fourier Transforms for Nonequispaced Data (not read); Accelerating the Nonuniform Fast Fourier Transform (not read). Method: `docs/methods/grid.md#nufft1_3d`.

### nufft1_3d_u

**In plain words:** [nufft1_3d](#nufft1_3d) plus the uncertainty of each mode.

**Inputs:** The inputs of [nufft1_3d](#nufft1_3d), plus `std_dev` ([GridStdDev](#gridstddev), with `[f; 3]` position uncertainties in radians) and `buffers`: the pair `(out, variance)`.

**Result:** `out` has the same bits as [nufft1_3d](#nufft1_3d). `variance` has one [ComplexVariance](#complexvariance) for each output. Zero uncertainties give zero covariance.

**It fails when:** [nufft1_3d](#nufft1_3d) fails; a `std_dev` list has a wrong length or an invalid value (the error names `std_dev`); `variance` has not the length of `out`.

**Method:** The exact linear rule through doubled frequencies for strengths; the first derivative for positions.

**More detail:** All components are independent. The strength part is exact up to the error of the transform. The position part is a first-order estimate, so it needs small position errors.

**How it fits:** The two-dimensional form is [nufft1_2d_u](#nufft1_2d_u). The type 2 partner is [nufft2_3d_u](#nufft2_3d_u). Use [polar](#polar) for amplitude and phase.

**Sources:** same as `nufft1_3d`. Method: `none`.

### nufft2_3d

**In plain words:** The type 2 transform for points in space. It finds the wave sum at scattered points `(x, y, z)` from a three-dimensional block of modes.

**Inputs:** `points`: `[x, y, z]` triples of finite angles in radians. `modes`: `n0 * n1 * n2` finite [Complex](#complex) values. `shape`: `[n0, n1, n2]`. `sign`, `eps`. `out`: one item for each point. `scratch`: at least [nufft_grid_scratch_len](#nufft_grid_scratch_len)`(shape, eps)` cells.

**Result:** `out[j]` is the sum over all modes of the mode times `e^(sign i (k0 x + k1 y + k2 z))` at point `j`.

**It fails when:** a value is not finite; an axis is zero; the size overflows; a length is wrong; `scratch` is short; `eps` is out of range.

**Method:** Deconvolve the modes, take an FFT along each axis, then interpolate the grid at each point.

**More detail:** It runs [nufft1_3d](#nufft1_3d) backwards. Each output value is read from a small cube of grid cells around its point. The grid tests also try shapes such as `[7, 9, 11]` at the precision limits.

**How it fits:** The type 1 partner is [nufft1_3d](#nufft1_3d). With uncertainties use [nufft2_3d_u](#nufft2_3d_u). The two-dimensional form is [nufft2_2d](#nufft2_2d).

**Sources:** A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel (not read); Fast Fourier Transforms for Nonequispaced Data (not read); Accelerating the Nonuniform Fast Fourier Transform (not read). Method: `docs/methods/grid.md#nufft2_3d`.

### nufft2_3d_u

**In plain words:** [nufft2_3d](#nufft2_3d) plus the uncertainty of each output value.

**Inputs:** The inputs of [nufft2_3d](#nufft2_3d), plus `std_dev` ([GridStdDev](#gridstddev), with `[f; 3]` position uncertainties) and `buffers`: the pair `(out, variance)`.

**Result:** `out` has the same bits as [nufft2_3d](#nufft2_3d). `variance` has one [ComplexVariance](#complexvariance) for each output. Zero uncertainties give zero covariance.

**It fails when:** [nufft2_3d](#nufft2_3d) fails; a `std_dev` list has a wrong length or an invalid value (the error names `std_dev`); `variance` has not the length of `out`.

**Method:** The exact linear rule through doubled frequencies for the modes; the first derivative for the positions.

**More detail:** All components are independent. A position error changes only the output at that point. The derivative needs one extra transform for each axis.

**How it fits:** The two-dimensional form is [nufft2_2d_u](#nufft2_2d_u). The type 1 partner is [nufft1_3d_u](#nufft1_3d_u). Use [polar](#polar) on a result.

**Sources:** same as `nufft2_3d`. Method: `none`.

## Type 3: any targets

Type 3 has scattered points and scattered target frequencies. It works in one, two and three dimensions. Coordinates are **not** reduced modulo `2 pi`.

### nufft3_scratch_len

**In plain words:** Tells you how many working cells to give to [nufft3](#nufft3) and [nufft3_u](#nufft3_u).

**Inputs:** `points`: source positions, an array of `[T; D]` with `D` = 1, 2 or 3, finite. `targets`: target frequencies in the same shape, finite. `eps`: tolerance, in `[1e-12, 0.1]` (`f64`) or `[1e-5, 0.1]` (`f32`).

**Result:** The number of [Complex](#complex) scratch elements, including what the `_u` form needs.

**It fails when:** a coordinate is not finite, or `D` is not 1, 2 or 3 (the error names `points` or `targets`); the grid would reach `2^32` cells, or a phase would overflow (the error names `targets`); `eps` is out of range (the error names `eps`).

**Method:** The grid size follows the range of the points times the range of the targets.

**More detail:** The product of the two ranges says how fast the waves oscillate, and so how fine the grid must be. A wide range of points and of targets needs a large grid. Extra scratch is accepted.

**How it fits:** Call it before [nufft3](#nufft3) or [nufft3_u](#nufft3_u). For types 1 and 2 use [nufft_scratch_len](#nufft_scratch_len) or [nufft_grid_scratch_len](#nufft_grid_scratch_len).

**Sources:** definition in this repository. Method: `docs/methods/targets.md#nufft3_scratch_len`.

### nufft3

**In plain words:** Adds up waves at scattered points and gives the result at any frequencies you choose. Use it when neither the points nor the frequencies are on a grid.

**Inputs:** `points`: source positions `[T; D]` (`D` = 1, 2 or 3), finite. `strengths`: one finite [Complex](#complex) for each point. `targets`: the target frequencies, finite. `sign`, `eps`. `out`: one item for each target. `scratch`: at least [nufft3_scratch_len](#nufft3_scratch_len)`(points, targets, eps)` cells.

**Result:** `out[k]` is the sum over points `j` of `strengths[j] e^(sign i dot(points[j], targets[k]))`, where `dot` is the sum of the products over the axes.

**It fails when:** a length is wrong; a coordinate or strength is not finite; `eps` is out of range; the grid is too large. The error names `points`, `strengths`, `targets`, `eps`, `out` or `scratch`. `out` is then unchanged.

**Method:** A Gaussian type 1 spread, followed by a type 2 transform; small sums use direct evaluation.

**More detail:** The result is a type 3 non-uniform transform. The idea is to move the points to a grid by spreading them with a [Gaussian function](https://en.wikipedia.org/wiki/Gaussian_function), to take an evenly spaced transform, and then to read it at the targets, as in type 2. The coordinates are not periodic, so the cost depends on how wide the points and the targets range. No allocation is used. Unlike types 1 and 2, the units are free: only the product of a point and a target must make a phase in radians.

**How it fits:** The scratch size comes from [nufft3_scratch_len](#nufft3_scratch_len). For errors on the inputs use [nufft3_u](#nufft3_u). If your targets are the regular modes, [nufft1](#nufft1) is the better choice.

In Perl, `nufft3`, `nufft3_u` and `nufft3_scratch_len` select the dimension from
coordinate rows. `nufft_grid_scratch_len` selects it from the shape.
See the [Perl reference](../perl.md#type-3-coordinate-rows).

**Sources:** A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel (not read); Fast Fourier Transforms for Nonequispaced Data (not read); Accelerating the Nonuniform Fast Fourier Transform (not read). Method: `docs/methods/targets.md#nufft3`.

### nufft3_u

**In plain words:** [nufft3](#nufft3) plus the uncertainty of each output. Use it when the strengths or the source positions are measured values.

**Inputs:** The inputs of [nufft3](#nufft3), plus `std_dev` ([GridStdDev](#gridstddev); one entry for each source or one for all) and `buffers`: the pair `(out, variance)`.

**Result:** `out` has the same bits as [nufft3](#nufft3). `variance` has the variance of the real part, of the imaginary part and their covariance for each output. Zero deviations give zero. The targets are exact.

**It fails when:** [nufft3](#nufft3) fails; a `std_dev` entry is malformed, negative or not finite (the error names `std_dev`); `variance` has the wrong length (the error names `variance`). Both outputs are then unchanged.

**Method:** The exact linear rule for the strengths and the first derivative for the source positions, with transforms at twice the frequencies.

**More detail:** The squares of the Fourier kernel are a transform at twice the frequencies, so the variances use the same fast method. The position part is first order. All real and imaginary parts, positions and samples are independent.

**How it fits:** The plain form is [nufft3](#nufft3). Use [polar](#polar) on one output. The scratch size is the one from [nufft3_scratch_len](#nufft3_scratch_len).

**Sources:** same as `nufft3`. Method: `none`.

## Plans and batches

A plan sorts the points into grid cells one time. After that you can run many data vectors with the same points. Use this when you transform many data sets that share one set of points. The values of a plan can differ from [nufft1](#nufft1) in the last bits, because the sum has another order. Two runs of one plan give the same bits.

### Plan1::new

**In plain words:** Makes a plan for one-dimensional transforms of type 1 and 2 with `n` modes. Give it memory and set the points next.

**Inputs:** `n`: the number of modes, at least 1. `eps`: tolerance. `sign`: [Sign](#sign). `mode_order`: `ModeOrder::Rising` or `ModeOrder::Fft`. `order`: a `usize` slice (at least as long as the points you set later). `scratch`: at least [nufft_scratch_len](#nufft_scratch_len)`(n, eps)` cells.

**Result:** A `Plan1` that borrows `order` and `scratch`.

**It fails when:** `n` is 0 (the error names `modes`); `eps` is out of range (names `eps`); `scratch` is too short (names `scratch`).

**Method:** It stores the settings and checks the size of the scratch memory.

**More detail:** The plan borrows the memory of the caller, so it allocates nothing. `Rising` order lists modes from `-n/2` to `n - n/2 - 1`. `Fft` order starts at mode 0 and puts the negative modes last, as an FFT gives them.

**How it fits:** Next call [Plan1::set_points](#plan1set_points), then [Plan1::execute1](#plan1execute1) or [Plan1::execute2](#plan1execute2) as often as you like.

**Sources:** definition in this repository. Method: `docs/methods/plan.md#plan1new`.

### Plan1::set_points

**In plain words:** Gives a plan its points. It sorts them into grid cells one time.

**Inputs:** `points`: finite angles in radians. The slice must live as long as the plan.

**Result:** The plan holds the points. You can call it again to change the points.

**It fails when:** a point is not finite (names `points`); the `order` buffer is shorter than `points` (names `order`). On error the old points stay.

**Method:** It sorts the point numbers by their grid cell.

**More detail:** The runs then take the points in the order of their cells. This helps memory access. The sort is done only once. After that each run costs only the transform.

**How it fits:** Call it after [Plan1::new](#plan1new) and before [Plan1::execute1](#plan1execute1), [Plan1::execute2](#plan1execute2) and the `_u` forms.

**Sources:** definition in this repository. Method: `docs/methods/plan.md#plan1set_points`.

### Plan1::execute1

**In plain words:** Runs the type 1 transform with the plan. Use it for each new vector of strengths.

**Inputs:** `strengths`: one finite [Complex](#complex) for each point of the plan. `out`: `n` items.

**Result:** `out[k] = sum over j of strengths[j] exp(sign i k points[j])`, listed in the order of the plan.

**It fails when:** `strengths` or `out` has the wrong length; a strength is not finite. `out` is then unchanged.

**Method:** Spread in the sorted order, take an FFT, deconvolve.

**More detail:** It is the same method as [nufft1](#nufft1), but the points are already sorted. For the same input, two runs give the same bits.

**How it fits:** Many vectors at once: [nufft1_batch](#nufft1_batch). With uncertainties: [Plan1::execute1_u](#plan1execute1_u). Type 2: [Plan1::execute2](#plan1execute2).

**Sources:** A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel (not read); Fast Fourier Transforms for Nonequispaced Data (not read); Accelerating the Nonuniform Fast Fourier Transform (not read). Method: `docs/methods/plan.md#plan1execute1`.

### Plan1::execute2

**In plain words:** Runs the type 2 transform with the plan. Use it for each new vector of modes.

**Inputs:** `modes`: `n` finite [Complex](#complex) values in the order of the plan. `out`: one item for each point.

**Result:** `out[j] = sum over k of modes[k] exp(sign i k points[j])`.

**It fails when:** `modes` or `out` has the wrong length, or a value is not finite (names `modes` or `out`). `out` is then unchanged.

**Method:** Deconvolve, take an FFT, interpolate at each point.

**More detail:** It is the same method as [nufft2](#nufft2), with the settings of the plan. The plan stores the points, so you pass only the modes.

**How it fits:** Many vectors at once: [nufft2_batch](#nufft2_batch). With uncertainties: [Plan1::execute2_u](#plan1execute2_u). Type 1: [Plan1::execute1](#plan1execute1).

**Sources:** A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel (not read); Fast Fourier Transforms for Nonequispaced Data (not read); Accelerating the Nonuniform Fast Fourier Transform (not read). Method: `docs/methods/plan.md#plan1execute2`.

### Plan1::execute1_u

**In plain words:** [Plan1::execute1](#plan1execute1) plus the uncertainty of each mode.

**Inputs:** `strengths`, `std_dev` ([InputStdDev](#inputstddev)), `out`, `variance` (one [ComplexVariance](#complexvariance) for each mode). The scratch of the plan must fit `2 * n + 1` modes.

**Result:** `out` has the same bits as [Plan1::execute1](#plan1execute1). `variance` is in the order of the plan.

**It fails when:** [nufft1_u](#nufft1_u) fails. `out` and `variance` are then unchanged.

**Method:** It calls [nufft1_u](#nufft1_u) and puts the variances in the order of the plan.

**More detail:** If the order is `Fft`, the variances are rotated to match the order of the modes.

**How it fits:** The type 2 partner is [Plan1::execute2_u](#plan1execute2_u). The plain form is [Plan1::execute1](#plan1execute1).

**Sources:** same as `Plan1::execute1`. Method: `none`.

### Plan1::execute2_u

**In plain words:** [Plan1::execute2](#plan1execute2) plus the uncertainty of each output value. It works only with `Rising` order.

**Inputs:** `modes`, `std_dev` ([InputStdDev](#inputstddev)), `out`, `variance` (one for each point).

**Result:** `out` has the same bits as [Plan1::execute2](#plan1execute2). `variance[j]` is as in [nufft2_u](#nufft2_u).

**It fails when:** [nufft2_u](#nufft2_u) fails, or the order of the plan is `Fft` (the error names `mode_order`).

**Method:** It calls [nufft2_u](#nufft2_u) with the settings of the plan.

**More detail:** The uncertainty form needs the modes in rising order. Make a second plan with `Rising` if you need it.

**How it fits:** The type 1 partner is [Plan1::execute1_u](#plan1execute1_u). The plain form is [Plan1::execute2](#plan1execute2).

**Sources:** same as `Plan1::execute2`. Method: `none`.

### nufft1_batch

**In plain words:** Runs the type 1 transform on many strength vectors that share the same points. Use it to save time when only the data changes.

**Inputs:** `points`: finite angles in radians. `strengths`: `count` vectors of `points.len()` values, one after the other. `setup`: a `BatchSetup` (`count`, `sign`, `eps`, `mode_order`). `out`: `count` results, one after the other; each has `out.len() / count` items. `memory`: a `Memory` with `order` and `scratch`.

**Result:** Each result has the order `mode_order`. Each vector gives the same bits as [Plan1::execute1](#plan1execute1) for it alone.

**It fails when:** `count` is 0; `strengths` or `out` has a length that does not fit `count` (names `strengths` or `out`); or any error of [Plan1](#plan1new).

**Method:** One plan, one sort of the points, then one run for each vector.

**More detail:** The sort of the points happens one time, so the work for the second vector and the later ones is smaller. The results match the one-vector plan exactly, bit for bit.

**How it fits:** The type 2 form is [nufft2_batch](#nufft2_batch). With uncertainties use [nufft1_batch_u](#nufft1_batch_u). For a single vector use [nufft1](#nufft1).

**Sources:** A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel (not read); Fast Fourier Transforms for Nonequispaced Data (not read); Accelerating the Nonuniform Fast Fourier Transform (not read). Method: `docs/methods/plan.md#nufft1_batch`.

### nufft2_batch

**In plain words:** Runs the type 2 transform on many mode vectors that share the same points.

**Inputs:** `points`: finite angles in radians. `modes`: `count` vectors of `n` modes, one after the other. `setup`, `memory` as in [nufft1_batch](#nufft1_batch). `out`: `count * points.len()` items.

**Result:** Each result has `points.len()` items. Each vector gives the same bits as [Plan1::execute2](#plan1execute2) for it alone.

**It fails when:** `count` is 0; `modes` or `out` has a length that does not fit `count` (names `modes` or `out`); or any error of [Plan1](#plan1new).

**Method:** One plan, one sort of the points, then one run for each vector.

**More detail:** The number of modes `n` is `modes.len() / count`. The points are sorted one time.

**How it fits:** The type 1 form is [nufft1_batch](#nufft1_batch). With uncertainties use [nufft2_batch_u](#nufft2_batch_u). For a single vector use [nufft2](#nufft2).

**Sources:** A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel (not read); Fast Fourier Transforms for Nonequispaced Data (not read); Accelerating the Nonuniform Fast Fourier Transform (not read). Method: `docs/methods/plan.md#nufft2_batch`.

### nufft1_batch_u

**In plain words:** [nufft1_batch](#nufft1_batch) with the uncertainty of each mode. One uncertainty list serves all vectors.

**Inputs:** The inputs of [nufft1_batch](#nufft1_batch), plus `std_dev` ([InputStdDev](#inputstddev)) and `variance`. The point uncertainties in `std_dev.points` must all be zero. The scratch must fit `2 * n + 1` modes.

**Result:** `out` has the same bits as [nufft1_batch](#nufft1_batch). `variance` has one result of `n` items, computed one time.

**It fails when:** [nufft1_batch](#nufft1_batch) fails; a `std_dev` list is bad, or a point uncertainty is not zero (names `std_dev`).

**Method:** The variance of the first vector comes from [Plan1::execute1_u](#plan1execute1_u); the other vectors use [Plan1::execute1](#plan1execute1).

**More detail:** With exact positions the variance does not depend on the strengths, so one variance serves every vector. That is why the point uncertainties must be zero.

**How it fits:** The type 2 form is [nufft2_batch_u](#nufft2_batch_u). The plain form is [nufft1_batch](#nufft1_batch).

**Sources:** same as `nufft1_batch`. Method: `none`.

### nufft2_batch_u

**In plain words:** [nufft2_batch](#nufft2_batch) with the uncertainty of each output. One uncertainty list serves all vectors. It works only with `Rising` order.

**Inputs:** The inputs of [nufft2_batch](#nufft2_batch), plus `std_dev` ([InputStdDev](#inputstddev)) and `variance`. The point uncertainties must all be zero.

**Result:** `out` has the same bits as [nufft2_batch](#nufft2_batch). `variance` has one result of `points.len()` items, computed one time.

**It fails when:** [nufft2_batch](#nufft2_batch) fails; the mode order is not `Rising` (names `mode_order`); a `std_dev` list is bad or a point uncertainty is not zero (names `std_dev`).

**Method:** The variance of the first vector comes from [Plan1::execute2_u](#plan1execute2_u); the other vectors use [Plan1::execute2](#plan1execute2).

**More detail:** The variance from the mode errors does not depend on the mode values, so one variance serves every vector.

**How it fits:** The type 1 form is [nufft1_batch_u](#nufft1_batch_u). The plain form is [nufft2_batch](#nufft2_batch).

**Sources:** same as `nufft2_batch`. Method: `none`.

## Functions in each language

Each language folder has each function of the C header. `tools/check_language_functions.py` checks this, and `tools/gate.sh` runs it. The one table of exceptions is in `docs/language-coverage.md`.

- R, the Excel add-in and the Excel XLL have no `_f32` form. A number in R or in a cell is a 64-bit double.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nufft/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
