//! One-dimensional Fourier sums with an exponential-of-semicircle kernel.
use crate::{Complex, ComplexVariance, Error, Float, InputStdDev, Sign, fft};

/// An index as a real number. Length validation bounds all indices to 32 bits.
pub(crate) fn real(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap_or(u32::MAX))
}

/// An error for one input rule.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The kernel width and the smallest grid length.
pub(crate) fn geometry<T: Float>(n: usize, eps: T) -> Result<(usize, usize), Error> {
    let minimum = if T::EPSILON.to_f64() > 1e-10 {
        1e-5
    } else {
        1e-12
    };
    if !eps.is_finite() || eps < T::from_f64(minimum) || eps > T::from_f64(0.1) {
        return Err(invalid(
            "eps",
            "must be between the precision limit and 0.1",
        ));
    }
    if n == 0 {
        return Err(invalid("modes", "must not be empty"));
    }
    let mut width = 7;
    let mut threshold = 0.1;
    while threshold > eps.to_f64() * 1.000_001 {
        threshold *= 0.1;
        width += 1;
    }
    let grid = n
        .max(width)
        .checked_next_power_of_two()
        .and_then(|v| v.checked_mul(2))
        .filter(|&v| u32::try_from(v).is_ok())
        .ok_or(Error::Overflow {
            function: "nufft_scratch_len",
        })?;
    Ok((width, grid))
}

/// Tells you how many working cells to give to the one-dimensional fast functions. Call it before
/// [`nufft1`](crate::nufft1) or [`nufft2`](crate::nufft2).
///
/// The number of complex scratch elements for `n` rising modes.
///
/// The grid has twice the next power of two of `max(n, kernel_width)` elements.
/// For [`nufft1_u`], request `2 * n + 1` modes to include the doubled frequencies.
/// The other functions need `n` modes. Extra scratch is accepted.
///
/// # How it fits
///
/// Call it before [`nufft1`](crate::nufft1), [`nufft2`](crate::nufft2),
/// [`nufft1_u`](crate::nufft1_u) and [`nufft2_u`](crate::nufft2_u). For two or three dimensions use
/// [`nufft_grid_scratch_len`](crate::nufft_grid_scratch_len); for type 3 use
/// [`nufft3_scratch_len`](crate::nufft3_scratch_len).
///
/// The result counts complex buffer items, not bytes.
/// There is no mode order or sign argument; angles, where present, are in radians.
/// For f32 and f64, geometry is computed in f64; no transform sum is computed.
/// No output buffer is changed on error.
///
/// # Errors
/// An error names `eps` for a non-finite value or a value outside `[1e-12, 0.1]`
/// for f64 or `[1e-5, 0.1]` for f32. Zero modes and integer overflow are errors.
///
/// # Examples
/// ```
/// use ricemath_nufft::nufft_scratch_len;
/// assert!(nufft_scratch_len(16, 1e-9_f64)? >= 32);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
pub fn nufft_scratch_len<T: Float>(n: usize, eps: T) -> Result<usize, Error> {
    geometry(n, eps).map(|(_, grid)| grid)
}

/// Check finite inputs and the output shape before any output is changed.
pub(crate) fn inputs<T: Float>(
    points: &[T],
    values: &[Complex<T>],
    expected: usize,
    name: &'static str,
) -> Result<(), Error> {
    if values.len() != expected {
        return Err(Error::Length {
            name,
            expected,
            found: values.len(),
        });
    }
    if !points.iter().all(|x| x.is_finite()) {
        return Err(invalid("points", "must be finite"));
    }
    if !values.iter().all(|c| c.re.is_finite() && c.im.is_finite()) {
        return Err(invalid(name, "must be finite"));
    }
    Ok(())
}

/// Select the grid prefix without a slice panic.
pub(crate) fn work<T: Float>(
    scratch: &mut [Complex<T>],
    n: usize,
    eps: T,
) -> Result<(&mut [Complex<T>], usize), Error> {
    let (width, len) = geometry(n, eps)?;
    let found = scratch.len();
    let grid = scratch.get_mut(..len).ok_or(Error::Length {
        name: "scratch",
        expected: len,
        found,
    })?;
    Ok((grid, width))
}

/// Reduce the position before multiplication by a frequency or grid length.
///
/// A small position uses the float remainder. A large position uses the exact reduction of the
/// sine and cosine, because the rounded constant `2 pi` has an error that grows with the position.
pub(crate) fn angle<T: Float>(x: T) -> f64 {
    let v = x.to_f64();
    if v.abs() < 1.0e5 {
        v % core::f64::consts::TAU
    } else {
        let (sin, cos) = libm::sincos(v);
        libm::atan2(sin, cos)
    }
}

/// Return `Error::Overflow` when an output is not finite.
pub(crate) fn finite_out<T: Float>(
    out: &[Complex<T>],
    function: &'static str,
) -> Result<(), Error> {
    if out.iter().all(|c| c.re.is_finite() && c.im.is_finite()) {
        Ok(())
    } else {
        Err(Error::Overflow { function })
    }
}

/// Return `Error::Overflow` when a variance is not finite.
pub(crate) fn finite_variance<T: Float>(
    variance: &[ComplexVariance<T>],
    function: &'static str,
) -> Result<(), Error> {
    if variance
        .iter()
        .all(|v| v.re.is_finite() && v.im.is_finite() && v.covariance.is_finite())
    {
        Ok(())
    } else {
        Err(Error::Overflow { function })
    }
}

/// The exponential-of-semicircle kernel at a grid distance.
fn kernel(distance: f64, width: usize) -> f64 {
    let t = distance * 2.0 / real(width);
    if t.abs() >= 1.0 {
        return 0.0;
    }
    libm::exp(2.3 * real(width) * (libm::sqrt(1.0 - t * t) - 1.0))
}

/// Number of quadrature nodes of the Fourier integral of the kernel, less one.
const NODE_STEPS: usize = 256;

/// Quadrature nodes of the Fourier integral. They depend only on the kernel width,
/// so a call computes them once and reuses them for every mode.
#[derive(Clone, Copy)]
pub(crate) struct Nodes {
    /// Half the kernel width.
    half: f64,
    /// Sine of each node angle.
    sines: [f64; NODE_STEPS + 1],
    /// Weight times exponential times cosine of each node.
    weights: [f64; NODE_STEPS + 1],
}

impl Nodes {
    /// Compute the nodes for one kernel width.
    pub(crate) fn new(width: usize) -> Self {
        let half = real(width) / 2.0;
        let step = core::f64::consts::FRAC_PI_2 / real(NODE_STEPS);
        let mut sines = [0.0; NODE_STEPS + 1];
        let mut weights = [0.0; NODE_STEPS + 1];
        for (j, (sine, weight_to)) in sines.iter_mut().zip(weights.iter_mut()).enumerate() {
            let theta = real(j) * step;
            let (s, c) = libm::sincos(theta);
            let weight = if j == 0 || j == NODE_STEPS { 0.5 } else { 1.0 };
            *sine = s;
            *weight_to = weight * libm::exp(2.3 * real(width) * (c - 1.0)) * c;
        }
        Self {
            half,
            sines,
            weights,
        }
    }
}

/// Fourier integral of the kernel. The sine substitution removes the endpoint root.
pub(crate) fn response(k: f64, len: usize, nodes: &Nodes) -> f64 {
    let step = core::f64::consts::FRAC_PI_2 / real(NODE_STEPS);
    // The product TAU * k * half is the same in every node, so it is formed once.
    // Left to right, it gives the same bits as the product written out in each node.
    let phase = core::f64::consts::TAU * k * nodes.half;
    let length = real(len);
    let mut sum = 0.0;
    for (&s, &w) in nodes.sines.iter().zip(nodes.weights.iter()) {
        sum += w * libm::cos(phase * s / length);
    }
    2.0 * nodes.half * step * sum
}

/// Visit the compact support around one periodic point.
pub(crate) fn stencil<T: Float>(x: T, len: usize, width: usize, mut visit: impl FnMut(usize, T)) {
    let mut position = angle(x) * real(len) / core::f64::consts::TAU;
    if position < 0.0 {
        position += real(len);
    }
    // The reduced position lies within a validated 32-bit grid.
    let center = libm::floor(position);
    // The wrapped cell is a whole number, so integer arithmetic gives the same index as
    // the float remainder did. The float remainder is slow in software, so it is not used.
    let half = i64::try_from(width / 2).unwrap_or(i64::MAX);
    let period = i64::try_from(len).unwrap_or(i64::MAX);
    let origin = i64::try_from(float_index(center)).unwrap_or(0) + period - half;
    for offset in 0..=width {
        let cell = center + real(offset) - real(width / 2);
        let wrapped = (origin + i64::try_from(offset).unwrap_or(0)).rem_euclid(period);
        let index = usize::try_from(wrapped).unwrap_or(0);
        visit(index, T::from_f64(kernel(cell - position, width)));
    }
}

/// Convert a bounded, non-negative grid coordinate to an index.
fn float_index(value: f64) -> usize {
    // Use bit decomposition to avoid a narrowing float cast.
    let bits = value.to_bits();
    let exponent = i32::try_from((bits >> 52) & 0x7ff).unwrap_or(0) - 1023;
    if exponent < 0 {
        return 0;
    }
    let mantissa = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
    usize::try_from(mantissa >> u32::try_from(52 - exponent).unwrap_or(52)).unwrap_or(0)
}

/// Spread generated strengths and take their Fourier sum.
fn spread<T: Float>(
    points: &[T],
    coefficient: impl Fn(usize) -> Complex<T>,
    sign: Sign,
    grid: &mut [Complex<T>],
    width: usize,
) {
    grid.fill(Complex::ZERO);
    let len = grid.len();
    for (j, &x) in points.iter().enumerate() {
        let c = coefficient(j);
        stencil(x, len, width, |i, weight| {
            if let Some(to) = grid.get_mut(i) {
                *to = *to + c * Complex::new(weight, T::ZERO);
            }
        });
    }
    fft::transform(grid, sign);
}

/// Select a signed Fourier frequency from the periodic grid.
fn frequency_index(i: usize, middle: usize, len: usize) -> usize {
    if i >= middle {
        i - middle
    } else {
        len - (middle - i)
    }
}

/// Deconvolve one Fourier coefficient.
pub(crate) fn coefficient<T: Float>(
    grid: &[Complex<T>],
    i: usize,
    middle: usize,
    nodes: &Nodes,
) -> Complex<T> {
    let k = real(i) - real(middle);
    let value = grid
        .get(frequency_index(i, middle, grid.len()))
        .copied()
        .unwrap_or(Complex::ZERO);
    let scale = T::from_f64(1.0 / response(k, grid.len(), nodes));
    value * Complex::new(scale, T::ZERO)
}

/// Fast version of [`nudft1_direct`](crate::nudft1_direct): it turns values at scattered points
/// into evenly numbered Fourier modes, to the accuracy `eps` that you choose.
///
/// The type 1 sum `sum_j strengths[j] exp(sign i k points[j])`.
/// Modes rise from `-out.len()/2`. Points are reduced modulo `2 pi`.
/// The grid uses the exponential-of-semicircle kernel and Fourier quadrature.
///
/// # How it fits
///
/// Check it against [`nudft1_direct`](crate::nudft1_direct). Get `scratch` from
/// [`nufft_scratch_len`](crate::nufft_scratch_len). For uncertainties use
/// [`nufft1_u`](crate::nufft1_u); for many vectors with the same points use
/// [`nufft1_batch`](crate::nufft1_batch). The method is a [non-uniform fast Fourier
/// transform](https://en.wikipedia.org/wiki/Non-uniform_fast_Fourier_transform) of type 1 with an
/// exponential-of-semicircle kernel.
///
/// Points and position uncertainties are in radians, with point period `2 pi`.
/// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
/// Each mode axis rises from `-floor(n/2)`; the last grid axis varies fastest.
/// For f32, geometry and kernel coefficients are computed in f64 and rounded once at conversion.
/// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
/// No published coefficient table is used.
/// Validation errors leave `out` unchanged.
/// After arithmetic `Error::Overflow`, `out` is not defined.
///
/// # Errors
/// Errors name `strengths`, `points`, `out`, `eps` or `scratch` for a wrong
/// length, non-finite input, unsupported tolerance or short work buffer.
/// On validation error `out` is unchanged. See [`nufft_scratch_len`] for tolerance limits.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, Sign, nufft1};
/// let mut out = [Complex::ZERO; 3];
/// nufft1(&[0.0], &[Complex::new(1.0, 0.0)], Sign::Plus, 1e-6, &mut out, &mut [Complex::ZERO; 64])?;
/// assert!((out[1].re - 1.0_f64).abs() < 1e-5);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// - Barnett, A. H., Magland, J., af Klinteberg, L. (2019), A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel: constants, not read.
/// - Dutt, A., Rokhlin, V. (1993), Fast Fourier Transforms for Nonequispaced Data: algorithm, not read.
/// - Greengard, L., Lee, J. Y. (2004), Accelerating the Nonuniform Fast Fourier Transform: algorithm, not read.
/// - no named author (2026), Non-uniform fast Fourier transform: see-also, not read.
/// - Method: `docs/methods/line.md#nufft1`.
/// <!-- bibliography:end -->
pub fn nufft1<T: Float>(
    points: &[T],
    strengths: &[Complex<T>],
    sign: Sign,
    eps: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    inputs(points, strengths, points.len(), "strengths")?;
    if out.is_empty() {
        return Err(invalid("out", "must not be empty"));
    }
    let (grid, width) = work(scratch, out.len(), eps)?;
    spread(
        points,
        |j| strengths.get(j).copied().unwrap_or(Complex::ZERO),
        sign,
        grid,
        width,
    );
    let middle = out.len() / 2;
    let nodes = Nodes::new(width);
    for (i, to) in out.iter_mut().enumerate() {
        *to = coefficient(grid, i, middle, &nodes);
    }
    finite_out(out, "nufft1")
}

/// Fill the grid with deconvolved modes and take its Fourier sum.
pub(crate) fn mode_grid<T: Float>(
    n: usize,
    value: impl Fn(usize) -> Complex<T>,
    sign: Sign,
    grid: &mut [Complex<T>],
    width: usize,
) {
    grid.fill(Complex::ZERO);
    let len = grid.len();
    let nodes = Nodes::new(width);
    for i in 0..n {
        let scale = T::from_f64(1.0 / response(real(i) - real(n / 2), len, &nodes));
        if let Some(to) = grid.get_mut(frequency_index(i, n / 2, len)) {
            *to = value(i) * Complex::new(scale, T::ZERO);
        }
    }
    fft::transform(grid, sign);
}

/// Interpolate the Fourier grid at one point.
pub(crate) fn interpolate<T: Float>(x: T, grid: &[Complex<T>], width: usize) -> Complex<T> {
    let mut sum = Complex::ZERO;
    stencil(x, grid.len(), width, |i, weight| {
        if let Some(&v) = grid.get(i) {
            sum = sum + v * Complex::new(weight, T::ZERO);
        }
    });
    sum
}

/// Fast version of [`nudft2_direct`](crate::nudft2_direct): it finds the wave sum at scattered
/// points from evenly numbered modes, to the accuracy `eps` that you choose.
///
/// The type 2 sum `sum_k modes[k] exp(sign i k points[j])`.
/// Modes rise from `-modes.len()/2`. Angles have period `2 pi`.
///
/// # How it fits
///
/// Its partner is [`nufft1`](crate::nufft1). Check it against
/// [`nudft2_direct`](crate::nudft2_direct). For uncertainties use [`nufft2_u`](crate::nufft2_u);
/// for many vectors use [`nufft2_batch`](crate::nufft2_batch). The method is a [non-uniform fast
/// Fourier transform](https://en.wikipedia.org/wiki/Non-uniform_fast_Fourier_transform) of type 2.
///
/// Points and position uncertainties are in radians, with point period `2 pi`.
/// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
/// Each mode axis rises from `-floor(n/2)`; the last grid axis varies fastest.
/// For f32, geometry and kernel coefficients are computed in f64 and rounded once at conversion.
/// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
/// No published coefficient table is used.
/// Validation errors leave output buffers unchanged.
///
/// # Errors
/// Errors name `out`, `points`, `modes`, `eps` or `scratch` for a wrong length,
/// non-finite input, empty modes, unsupported tolerance or short scratch.
/// On error `out` is unchanged. See [`nufft_scratch_len`].
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, Sign, nufft2};
/// let mut out = [Complex::ZERO];
/// nufft2(&[0.0], &[Complex::new(2.0, 0.0)], Sign::Plus, 1e-6, &mut out, &mut [Complex::ZERO; 64])?;
/// assert!((out[0].re - 2.0_f64).abs() < 1e-5);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// - Barnett, A. H., Magland, J., af Klinteberg, L. (2019), A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel: constants, not read.
/// - Dutt, A., Rokhlin, V. (1993), Fast Fourier Transforms for Nonequispaced Data: algorithm, not read.
/// - Greengard, L., Lee, J. Y. (2004), Accelerating the Nonuniform Fast Fourier Transform: algorithm, not read.
/// - no named author (2026), Non-uniform fast Fourier transform: see-also, not read.
/// - Method: `docs/methods/line.md#nufft2`.
/// <!-- bibliography:end -->
pub fn nufft2<T: Float>(
    points: &[T],
    modes: &[Complex<T>],
    sign: Sign,
    eps: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    inputs(points, modes, modes.len(), "modes")?;
    output_len(out.len(), points.len(), "out")?;
    let (grid, width) = work(scratch, modes.len(), eps)?;
    mode_grid(
        modes.len(),
        |i| modes.get(i).copied().unwrap_or(Complex::ZERO),
        sign,
        grid,
        width,
    );
    for (&x, to) in points.iter().zip(out.iter_mut()) {
        *to = interpolate(x, grid, width);
    }
    finite_out(out, "nufft2")?;
    Ok(())
}

/// Check an output length.
pub(crate) fn output_len(found: usize, expected: usize, name: &'static str) -> Result<(), Error> {
    if found != expected {
        return Err(Error::Length {
            name,
            expected,
            found,
        });
    }
    Ok(())
}

/// Finds the wave sum at your scattered points from evenly numbered modes, the slow, exact way. Use
/// it to check [`nufft2`](crate::nufft2).
///
/// The type 2 transform by its defining sum. Modes rise from `-modes.len()/2`.
/// Points are reduced modulo `2 pi`. An empty point list gives an empty output.
///
/// # How it fits
///
/// The fast version is [`nufft2`](crate::nufft2). The type 1 direct sum is
/// [`nudft1_direct`](crate::nudft1_direct). Each output is like a [Fourier
/// series](https://en.wikipedia.org/wiki/Fourier_series) evaluated at one point.
///
/// Points and position uncertainties are in radians, with point period `2 pi`.
/// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
/// Each mode axis rises from `-floor(n/2)`; the last grid axis varies fastest.
/// The general algorithm uses the caller's type, f32 or f64.
/// No published coefficient table is used.
/// Validation errors leave output buffers unchanged.
///
/// # Errors
/// Errors name `out`, `points` or `modes` for a wrong length, non-finite value,
/// empty mode list or mode count above 32 bits. The output is unchanged.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, Sign, nudft2_direct};
/// let mut out = [Complex::ZERO];
/// nudft2_direct(&[0.0], &[Complex::new(2.0, 0.0)], Sign::Plus, &mut out)?;
/// assert_eq!(out[0].re, 2.0);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// - no named author (2026), Fourier series: see-also, not read.
/// - Method: `docs/methods/line.md#nudft2_direct`.
/// <!-- bibliography:end -->
pub fn nudft2_direct<T: Float>(
    points: &[T],
    modes: &[Complex<T>],
    sign: Sign,
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    inputs(points, modes, modes.len(), "modes")?;
    output_len(out.len(), points.len(), "out")?;
    if modes.is_empty() || u32::try_from(modes.len()).is_err() {
        return Err(invalid(
            "modes",
            "length must fit in 32 bits and not be zero",
        ));
    }
    let direction = if sign == Sign::Plus { 1.0 } else { -1.0 };
    for (&x, to) in points.iter().zip(out.iter_mut()) {
        let mut sum = Complex::ZERO;
        for (i, &c) in modes.iter().enumerate() {
            let (s, coss) = libm::sincos(direction * (real(i) - real(modes.len() / 2)) * angle(x));
            sum = sum + c * Complex::new(T::from_f64(coss), T::from_f64(s));
        }
        *to = sum;
    }
    finite_out(out, "nudft2_direct")?;
    Ok(())
}

/// Validate one uncertainty list. Both lists use the argument name `std_dev`.
pub(crate) fn deviations<T: Float>(
    std_dev: InputStdDev<'_, T>,
    samples: usize,
    points: usize,
) -> Result<(), Error> {
    for (found, expected) in [
        (std_dev.strengths.len(), samples),
        (std_dev.points.len(), points),
    ] {
        if found != 1 && found != expected {
            return Err(Error::Length {
                name: "std_dev",
                expected,
                found,
            });
        }
    }
    let good = |v: T| v.is_finite() && v >= T::ZERO;
    if !std_dev.strengths.iter().all(|v| good(v.re) && good(v.im))
        || !std_dev.points.iter().copied().all(good)
    {
        return Err(invalid("std_dev", "must be finite and not negative"));
    }
    Ok(())
}

/// Broadcast a standard uncertainty after validation.
fn deviation<S: Copy>(values: &[S], i: usize, zero: S) -> S {
    values
        .get(if values.len() == 1 { 0 } else { i })
        .copied()
        .unwrap_or(zero)
}

/// [`nufft1`](crate::nufft1) plus the uncertainty of each mode. Use it when your strengths or point
/// positions are measured values with errors.
///
/// Type 1 with independent strength and position uncertainties.
///
/// Strength variances are exact linear propagation. Position variances use the first
/// derivative and require `abs(k) * std_dev.points[j]` small compared with one.
/// Each list has one item or one item per point. The strength items hold the standard
/// uncertainties of the real and imaginary parts. The output values have the same
/// bits as [`nufft1`]. Variances use Fourier sums at twice each mode.
/// Scratch must have [`nufft_scratch_len`] elements for `2 * out.len() + 1` modes.
///
/// # How it fits
///
/// The plain form is [`nufft1`](crate::nufft1). The direct form is
/// [`nudft1_direct_u`](crate::nudft1_direct_u). The type 2 partner is
/// [`nufft2_u`](crate::nufft2_u). Use [`polar`](crate::polar) for amplitude and phase.
///
/// Points and position uncertainties are in radians, with point period `2 pi`.
/// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
/// Each mode axis rises from `-floor(n/2)`; the last grid axis varies fastest.
/// For f32, geometry and kernel coefficients are computed in f64 and rounded once at conversion.
/// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
/// No published coefficient table is used.
/// Validation errors leave `out` unchanged.
/// After arithmetic `Error::Overflow`, `out` is not defined.
/// If the value transform overflows, `variance` has not yet been written.
///
/// # Errors
/// The errors of [`nufft1`], plus errors naming `std_dev` for invalid uncertainties
/// or their lengths, and `variance` for a wrong output length. Validation errors leave outputs unchanged.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, ComplexVariance, InputStdDev, Sign, nufft1_u};
/// let mut out = [Complex::ZERO];
/// let mut variance = [ComplexVariance::ZERO];
/// let s = InputStdDev { strengths: &[Complex::new(0.1, 0.1)], points: &[0.0] };
/// nufft1_u(&[0.0], &[Complex::new(1.0, 0.0)], s, Sign::Plus, 1e-6, &mut out, &mut variance, &mut [Complex::ZERO; 64])?;
/// assert!((variance[0].re - 0.01_f64).abs() < 1e-6);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// Same method as [`nufft1`]; see its references.
/// <!-- bibliography:end -->
pub fn nufft1_u<T: Float>(
    points: &[T],
    strengths: &[Complex<T>],
    std_dev: InputStdDev<'_, T>,
    sign: Sign,
    eps: T,
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    deviations(std_dev, points.len(), points.len())?;
    output_len(variance.len(), out.len(), "variance")?;
    let doubled = out
        .len()
        .checked_mul(2)
        .and_then(|n| n.checked_add(1))
        .ok_or(Error::Overflow {
            function: "nufft1_u",
        })?;
    work(scratch, doubled, eps)?;
    nufft1(points, strengths, sign, eps, out, scratch)?;
    let (grid, width) = work(scratch, doubled, eps)?;
    let half = T::from_f64(0.5);
    let mut total = T::ZERO;
    for j in 0..points.len() {
        let s = deviation(std_dev.strengths, j, Complex::ZERO);
        total = total + s.re * s.re + s.im * s.im;
    }
    spread(
        points,
        |j| {
            let s = deviation(std_dev.strengths, j, Complex::ZERO);
            Complex::new(s.re * s.re - s.im * s.im, T::ZERO)
        },
        sign,
        grid,
        width,
    );
    let middle = out.len() / 2;
    let nodes = Nodes::new(width);
    for (i, to) in variance.iter_mut().enumerate() {
        let q = coefficient(grid, 2 * i, 2 * middle, &nodes);
        *to = ComplexVariance {
            re: half * (total + q.re),
            im: half * (total - q.re),
            covariance: half * q.im,
        };
    }
    let mut moved_total = T::ZERO;
    for (j, &c) in strengths.iter().enumerate() {
        let p = deviation(std_dev.points, j, T::ZERO);
        moved_total = moved_total + p * p * (c.re * c.re + c.im * c.im);
    }
    spread(
        points,
        |j| {
            let p = deviation(std_dev.points, j, T::ZERO);
            let c = strengths.get(j).copied().unwrap_or(Complex::ZERO);
            c * c * Complex::new(p * p, T::ZERO)
        },
        sign,
        grid,
        width,
    );
    for (i, to) in variance.iter_mut().enumerate() {
        let q = coefficient(grid, 2 * i, 2 * middle, &nodes);
        let k = T::from_f64(real(i) - real(middle));
        let factor = half * k * k;
        to.re = to.re + factor * (moved_total - q.re);
        to.im = to.im + factor * (moved_total + q.re);
        to.covariance = to.covariance - factor * q.im;
    }
    finite_out(out, "nufft1_u")?;
    finite_variance(variance, "nufft1_u")?;
    Ok(())
}

/// [`nufft2`](crate::nufft2) plus the uncertainty of each output value. Use it when your modes or
/// point positions are measured values with errors.
///
/// Type 2 with independent mode and output-position uncertainties.
///
/// `std_dev.strengths` has one pair per mode or one pair for all modes.
/// `std_dev.points` has one value per output point or one value for all points.
/// Mode variances are exact linear propagation. Position variances use the first
/// derivative from one further transform with factors `i k`. A position error
/// contributes only to its own output. Values have the same bits as [`nufft2`].
///
/// # How it fits
///
/// The plain form is [`nufft2`](crate::nufft2). The type 1 partner is
/// [`nufft1_u`](crate::nufft1_u). Use [`polar`](crate::polar) for amplitude and phase.
///
/// Points and position uncertainties are in radians, with point period `2 pi`.
/// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
/// Each mode axis rises from `-floor(n/2)`; the last grid axis varies fastest.
/// For f32, geometry and kernel coefficients are computed in f64 and rounded once at conversion.
/// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
/// No published coefficient table is used.
/// Validation errors leave output buffers unchanged.
///
/// # Errors
/// The errors of [`nufft2`], plus `std_dev` for invalid uncertainties or lengths,
/// and `variance` for a wrong output length. Outputs are unchanged on error.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, ComplexVariance, InputStdDev, Sign, nufft2_u};
/// let mut out = [Complex::ZERO];
/// let mut variance = [ComplexVariance::ZERO];
/// let s = InputStdDev { strengths: &[Complex::new(0.1, 0.1)], points: &[0.0] };
/// nufft2_u(&[0.0], &[Complex::new(1.0, 0.0)], s, Sign::Plus, 1e-6, &mut out, &mut variance, &mut [Complex::ZERO; 64])?;
/// assert!((variance[0].im - 0.01_f64).abs() < 1e-6);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// Same method as [`nufft2`]; see its references.
/// <!-- bibliography:end -->
pub fn nufft2_u<T: Float>(
    points: &[T],
    modes: &[Complex<T>],
    std_dev: InputStdDev<'_, T>,
    sign: Sign,
    eps: T,
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    deviations(std_dev, modes.len(), points.len())?;
    output_len(variance.len(), points.len(), "variance")?;
    nufft2(points, modes, sign, eps, out, scratch)?;
    let (grid, width) = work(scratch, modes.len(), eps)?;
    let mut total = T::ZERO;
    for j in 0..modes.len() {
        let s = deviation(std_dev.strengths, j, Complex::ZERO);
        total = total + s.re * s.re + s.im * s.im;
    }
    mode_grid(
        modes.len(),
        |j| {
            let s = deviation(std_dev.strengths, j, Complex::ZERO);
            Complex::new(s.re * s.re - s.im * s.im, T::ZERO)
        },
        sign,
        grid,
        width,
    );
    let half = T::from_f64(0.5);
    for (&x, to) in points.iter().zip(variance.iter_mut()) {
        let doubled = T::from_f64(2.0 * angle(x));
        let q = interpolate(doubled, grid, width);
        *to = ComplexVariance {
            re: half * (total + q.re),
            im: half * (total - q.re),
            covariance: half * q.im,
        };
    }
    mode_grid(
        modes.len(),
        |j| {
            let c = modes.get(j).copied().unwrap_or(Complex::ZERO);
            let k = T::from_f64(real(j) - real(modes.len() / 2));
            Complex::new(-k * c.im, k * c.re)
        },
        sign,
        grid,
        width,
    );
    for (j, (&x, to)) in points.iter().zip(variance.iter_mut()).enumerate() {
        let p = deviation(std_dev.points, j, T::ZERO);
        let d = interpolate(x, grid, width) * Complex::new(p, T::ZERO);
        to.re = to.re + d.re * d.re;
        to.im = to.im + d.im * d.im;
        to.covariance = to.covariance + d.re * d.im;
    }
    finite_out(out, "nufft2_u")?;
    finite_variance(variance, "nufft2_u")?;
    Ok(())
}

/// The grid cell that holds the periodic position of `x`, for ordering points.
pub(crate) fn cell_of<T: Float>(x: T, len: usize) -> usize {
    let mut position = angle(x) * real(len) / core::f64::consts::TAU;
    if position < 0.0 {
        position += real(len);
    }
    float_index(libm::floor(position))
}

#[rustfmt::skip]
#[path = "generated/line.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::*;

    /// Most cells one stencil visits in these tests.
    #[cfg(test)]
    const CELLS: usize = 40;

    /// The stencil before the integer index change, kept to compare bits.
    #[cfg(test)]
    fn old_stencil<T: Float>(x: T, len: usize, width: usize) -> [(usize, u64); CELLS] {
        let mut out = [(0, 0); CELLS];
        let mut position = angle(x) * real(len) / core::f64::consts::TAU;
        if position < 0.0 {
            position += real(len);
        }
        let center = libm::floor(position);
        for offset in 0..=width {
            let cell = center + real(offset) - real(width / 2);
            let wrapped = (cell + real(len)) % real(len);
            let index = float_index(wrapped);
            let weight = T::from_f64(kernel(cell - position, width));
            if let Some(slot) = out.get_mut(offset) {
                *slot = (index, weight.to_f64().to_bits());
            }
        }
        out
    }

    #[cfg(test)]
    fn new_stencil<T: Float>(x: T, len: usize, width: usize) -> [(usize, u64); CELLS] {
        let mut out = [(0, 0); CELLS];
        let mut count = 0;
        stencil(x, len, width, |i, w| {
            if let Some(slot) = out.get_mut(count) {
                *slot = (i, w.to_f64().to_bits());
            }
            count += 1;
        });
        out
    }

    /// Edge inputs and a fixed pseudo-random sweep over [-6, 6).
    #[cfg(test)]
    fn sample_points() -> [f64; 15 + 200] {
        let mut v = [0.0; 15 + 200];
        let edges = [
            0.0,
            -0.0,
            5e-324,
            -5e-324,
            1e-300,
            -1e-300,
            1.0,
            -1.0,
            3.0,
            -3.0,
            core::f64::consts::TAU,
            -core::f64::consts::TAU,
            1e9,
            -1e9,
            2.5e-7,
        ];
        v[..15].copy_from_slice(&edges);
        let mut seed = 987_654_u64;
        for slot in &mut v[15..] {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            *slot =
                f64::from(u32::try_from(seed >> 32).unwrap_or(0)) / 4_294_967_296.0 * 12.0 - 6.0;
        }
        v
    }

    #[test]
    fn stencil_matches_old_bits_f64_and_f32() {
        for &len in &[8_usize, 64, 1000, 4096] {
            for &width in &[2_usize, 7, 13, 16] {
                for &x in &sample_points() {
                    assert_eq!(new_stencil(x, len, width), old_stencil(x, len, width));
                    let y = f64::from(<f32 as Float>::from_f64(x));
                    assert_eq!(new_stencil(y, len, width), old_stencil(y, len, width));
                    let z = <f32 as Float>::from_f64(x);
                    assert_eq!(new_stencil(z, len, width), old_stencil(z, len, width));
                }
            }
        }
    }
}
