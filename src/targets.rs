//! Fourier sums at arbitrary target frequencies.
mod kernel {
    //! Gaussian gridding for a spread followed by a type 2 Fourier sum.
    use crate::{Complex, Float, Sign, fft};

    /// A bounded grid index as a real number.
    pub(super) fn real(n: usize) -> f64 {
        f64::from(u32::try_from(n).unwrap_or(u32::MAX))
    }

    /// Convert a nonnegative coordinate bounded by the grid limit.
    pub(super) fn index(v: f64) -> usize {
        let bits = v.to_bits();
        let exponent = i32::try_from((bits >> 52) & 0x7ff).unwrap_or(0) - 1023;
        if exponent < 0 {
            return 0;
        }
        let mantissa = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
        usize::try_from(mantissa >> u32::try_from(52 - exponent).unwrap_or(52)).unwrap_or(0)
    }

    /// Unit complex phase, computed in double precision for either sample type.
    pub(super) fn phase<T: Float>(angle: f64, sign: Sign) -> Complex<T> {
        let (s, c) = libm::sincos(angle);
        Complex::new(
            T::from_f64(c),
            T::from_f64(if sign == Sign::Plus { s } else { -s }),
        )
    }

    /// A tensor of compact Gaussian weights.
    pub(super) fn stencil<const D: usize>(
        position: [f64; D],
        shape: [usize; D],
        radius: usize,
        alpha: f64,
        mut visit: impl FnMut(usize, f64),
    ) {
        let mut weights = [[(0, 0.0); 65]; D];
        for ((axis, &x), &n) in weights.iter_mut().zip(&position).zip(&shape) {
            let center = libm::floor(x);
            for (offset, to) in axis.iter_mut().take(2 * radius + 1).enumerate() {
                let cell = center + real(offset) - real(radius);
                let distance = cell - x;
                *to = (
                    index((cell + real(n)) % real(n)),
                    libm::exp(-alpha * distance * distance),
                );
            }
        }
        walk(&weights, &shape, 2 * radius + 1, 0, 1.0, &mut visit);
    }

    /// Visit the Cartesian product of cached weights.
    fn walk(
        weights: &[[(usize, f64); 65]],
        shape: &[usize],
        used: usize,
        index: usize,
        weight: f64,
        visit: &mut impl FnMut(usize, f64),
    ) {
        if let (Some((axis, tail)), Some((&n, rest))) = (weights.split_first(), shape.split_first())
        {
            for &(j, w) in axis.iter().take(used) {
                walk(tail, rest, used, index * n + j, weight * w, visit);
            }
        } else {
            visit(index, weight);
        }
    }

    /// Transform each tensor axis with the caller's line buffer.
    pub(super) fn transform<T: Float, const D: usize>(
        grid: &mut [Complex<T>],
        shape: [usize; D],
        line: &mut [Complex<T>],
        sign: Sign,
    ) {
        let mut stride = 1;
        for &n in shape.iter().rev() {
            for block in grid.chunks_exact_mut(n * stride) {
                for offset in 0..stride {
                    for (j, to) in line.iter_mut().take(n).enumerate() {
                        *to = block
                            .get(offset + j * stride)
                            .copied()
                            .unwrap_or(Complex::ZERO);
                    }
                    if let Some(work) = line.get_mut(..n) {
                        fft::transform(work, sign);
                    }
                    for (j, &v) in line.iter().take(n).enumerate() {
                        if let Some(to) = block.get_mut(offset + j * stride) {
                            *to = v;
                        }
                    }
                }
            }
            stride *= n;
        }
    }

    /// Continuous Gaussian Fourier integral at an angular frequency.
    pub(super) fn response(v: f64, alpha: f64) -> f64 {
        libm::sqrt(core::f64::consts::PI / alpha) * libm::exp(-v * v / (4.0 * alpha))
    }
}
use crate::{Complex, ComplexVariance, Error, Float, GridStdDev, Sign};
use kernel::{index, phase, real, response};

/// A named input error.
fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Validate an exact buffer length.
fn length(found: usize, expected: usize, name: &'static str) -> Result<(), Error> {
    if found == expected {
        Ok(())
    } else {
        Err(Error::Length {
            name,
            expected,
            found,
        })
    }
}

/// Center and half range without overflow in the subtraction.
fn range<T: Float, const D: usize>(values: &[[T; D]], axis: usize) -> (f64, f64) {
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for p in values {
        let x = p.get(axis).copied().unwrap_or(T::ZERO).to_f64();
        low = low.min(x);
        high = high.max(x);
    }
    if values.is_empty() {
        (0.0, 0.0)
    } else {
        (low * 0.5 + high * 0.5, high * 0.5 - low * 0.5)
    }
}

/// Work geometry includes twice the target frequencies for covariance sums.
#[derive(Clone, Copy)]
struct Geometry<const D: usize> {
    center: [f64; D],
    target: [f64; D],
    step: [f64; D],
    shape: [usize; D],
    fft: [usize; D],
    cells: usize,
    modes: usize,
    radius: usize,
    alpha: f64,
    needed: usize,
}

/// Bound every grid product by 2^32 cells.
fn product(shape: impl IntoIterator<Item = usize>) -> Result<usize, Error> {
    shape.into_iter().try_fold(1_usize, |a, b| {
        a.checked_mul(b)
            .filter(|&n| u32::try_from(n).is_ok())
            .ok_or(invalid("targets", "grid must have fewer than 2^32 cells"))
    })
}

/// Select scales from the products of source and target ranges.
fn geometry<T: Float, const D: usize>(
    points: &[[T; D]],
    targets: &[[T; D]],
    eps: T,
) -> Result<Geometry<D>, Error> {
    if !(1..=3).contains(&D) {
        return Err(invalid("points", "dimension must be 1, 2 or 3"));
    }
    crate::nufft_scratch_len(1, eps)?;
    for (values, name) in [(points, "points"), (targets, "targets")] {
        if !values.iter().flatten().all(|x| x.is_finite()) {
            return Err(invalid(name, "must be finite"));
        }
    }
    let log = -libm::log(eps.to_f64() * 0.0001);
    let alpha = (core::f64::consts::PI * core::f64::consts::PI) / (2.0 * log);
    let radius = index(libm::ceil(libm::sqrt(1.25 * log / alpha))) + 1;
    let mut g = Geometry {
        center: [0.0; D],
        target: [0.0; D],
        step: [1.0; D],
        shape: [1; D],
        fft: [1; D],
        cells: 0,
        modes: 0,
        radius,
        alpha,
        needed: 0,
    };
    let mut phase_bound = 0.0;
    for axis in 0..D {
        let (x, xr) = range(points, axis);
        let (s, sr) = range(targets, axis);
        let h = if sr > 0.0 {
            (core::f64::consts::FRAC_PI_4 / sr).min(xr.max(1.0))
        } else {
            xr.max(1.0)
        };
        let extent = xr / h + real(radius) + 2.0;
        phase_bound += (x.abs() + xr) * (s.abs() + sr) * 2.0;
        if !extent.is_finite()
            || extent > f64::from(u32::MAX / 4)
            || !phase_bound.is_finite()
            || h == 0.0
        {
            return Err(invalid("targets", "range product or phase is too large"));
        }
        let n = index(libm::ceil(extent)) * 2 + 1;
        let fft = n
            .checked_mul(2)
            .and_then(usize::checked_next_power_of_two)
            .ok_or(invalid("targets", "grid must have fewer than 2^32 cells"))?;
        if let (Some(cx), Some(cs), Some(step), Some(shape), Some(to)) = (
            g.center.get_mut(axis),
            g.target.get_mut(axis),
            g.step.get_mut(axis),
            g.shape.get_mut(axis),
            g.fft.get_mut(axis),
        ) {
            *cx = x;
            *cs = s;
            *step = h;
            *shape = n;
            *to = fft;
        }
    }
    g.cells = product(g.fft)?;
    g.modes = product(g.shape)?;
    g.needed = g
        .cells
        .checked_add(g.modes)
        .and_then(|n| n.checked_add(g.fft.iter().copied().max().unwrap_or(0)))
        .ok_or(invalid("targets", "scratch size does not fit"))?;
    Ok(g)
}

/// Tells you how many working cells to give to [`nufft3`](crate::nufft3) and
/// [`nufft3_u`](crate::nufft3_u).
///
/// Number of complex scratch elements for type 3, including its uncertainty form.
///
/// The grid size depends on each point range times its target range. Extra
/// scratch is accepted. Storage is owned by the caller.
///
/// # How it fits
///
/// Call it before [`nufft3`](crate::nufft3) or [`nufft3_u`](crate::nufft3_u). For types 1 and 2 use
/// [`nufft_scratch_len`](crate::nufft_scratch_len) or
/// [`nufft_grid_scratch_len`](crate::nufft_grid_scratch_len).
///
/// The result counts complex buffer items, not bytes.
/// There is no mode order or sign argument; angles, where present, are in radians.
/// For f32 and f64, geometry is computed in f64; no transform sum is computed.
/// No output buffer is changed on error.
///
/// # Errors
/// Names `points` or `targets` for non-finite coordinates or unsupported
/// dimensions. Names `targets` if the grid reaches 2^32 cells or a phase
/// overflows. Names `eps` outside `[1e-12, 0.1]` (f64) or `[1e-5, 0.1]` (f32).
///
/// # Examples
/// ```
/// use ricemath_nufft::nufft3_scratch_len;
/// assert!(nufft3_scratch_len(&[[0.0]], &[[1.0]], 1e-6_f64)? > 0);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
pub fn nufft3_scratch_len<T: Float, const D: usize>(
    points: &[[T; D]],
    targets: &[[T; D]],
    eps: T,
) -> Result<usize, Error> {
    geometry(points, targets, eps).map(|g| g.needed)
}

/// Dot product in double precision; input validation bounds its magnitude.
fn dot<T: Float, const D: usize>(p: &[T; D], q: &[T; D]) -> f64 {
    p.iter()
        .zip(q)
        .map(|(&x, &s)| x.to_f64() * s.to_f64())
        .sum()
}

/// Execute a generated strength transform, with an optional doubled phase.
fn execute<T: Float, const D: usize>(
    points: &[[T; D]],
    targets: &[[T; D]],
    value: impl Fn(usize) -> Complex<T>,
    sign: Sign,
    factor: f64,
    scratch: &mut [Complex<T>],
    g: Geometry<D>,
    mut output: impl FnMut(usize, Complex<T>),
) {
    // Small sums avoid FFT setup. Both paths use the same generated values.
    if points.len().saturating_mul(targets.len()) <= 4096 {
        for (k, s) in targets.iter().enumerate() {
            let mut sum = Complex::ZERO;
            for (j, p) in points.iter().enumerate() {
                sum = sum + value(j) * phase(factor * dot(p, s), sign);
            }
            output(k, sum);
        }
        return;
    }
    let (modes, rest) = scratch.split_at_mut(g.modes);
    let (grid, line) = rest.split_at_mut(g.cells);
    spread(points, &value, sign, factor, modes, g);
    type_two(modes, grid, line, g, sign);
    for (k, s) in targets.iter().enumerate() {
        let mut correction = Complex::new(T::ONE, T::ZERO);
        let position = core::array::from_fn(|a| {
            let v = factor
                * (s.get(a).copied().unwrap_or(T::ZERO).to_f64()
                    - g.target.get(a).copied().unwrap_or(0.0))
                * g.step.get(a).copied().unwrap_or(1.0);
            correction =
                correction * Complex::new(T::from_f64(1.0 / response(v, g.alpha)), T::ZERO);
            (v / core::f64::consts::TAU + 1.0) % 1.0 * real(g.fft.get(a).copied().unwrap_or(1))
        });
        let mut sum = Complex::ZERO;
        kernel::stencil(position, g.fft, g.radius, g.alpha, |j, w| {
            sum = sum
                + grid.get(j).copied().unwrap_or(Complex::ZERO)
                    * Complex::new(T::from_f64(w), T::ZERO);
        });
        let shift: f64 = s
            .iter()
            .zip(g.center)
            .map(|(&s, x)| s.to_f64() * x * factor)
            .sum();
        output(k, sum * correction * phase(shift, sign));
    }
}

/// Spread centered, modulated sources onto an aperiodic integer grid.
fn spread<T: Float, const D: usize>(
    points: &[[T; D]],
    value: &impl Fn(usize) -> Complex<T>,
    sign: Sign,
    factor: f64,
    modes: &mut [Complex<T>],
    g: Geometry<D>,
) {
    modes.fill(Complex::ZERO);
    for (j, p) in points.iter().enumerate() {
        let mut shift = 0.0;
        let position = core::array::from_fn(|a| {
            let x = p.get(a).copied().unwrap_or(T::ZERO).to_f64()
                - g.center.get(a).copied().unwrap_or(0.0);
            shift += x * g.target.get(a).copied().unwrap_or(0.0) * factor;
            x / g.step.get(a).copied().unwrap_or(1.0)
                + real(g.shape.get(a).copied().unwrap_or(1) / 2)
        });
        let c = value(j) * phase(shift, sign);
        kernel::stencil(position, g.shape, g.radius, g.alpha, |i, w| {
            if let Some(to) = modes.get_mut(i) {
                *to = *to + c * Complex::new(T::from_f64(w), T::ZERO);
            }
        });
    }
}

/// Deconvolve integer modes, FFT the padded grid, then interpolate in execute.
fn type_two<T: Float, const D: usize>(
    modes: &[Complex<T>],
    grid: &mut [Complex<T>],
    line: &mut [Complex<T>],
    g: Geometry<D>,
    sign: Sign,
) {
    grid.fill(Complex::ZERO);
    for (i, &c) in modes.iter().enumerate() {
        let mut flat = i;
        let mut index = 0;
        let mut stride = 1;
        let mut scale = 1.0;
        for (&n, &fft) in g.shape.iter().zip(&g.fft).rev() {
            let j = flat % n;
            flat /= n;
            let k = real(j) - real(n / 2);
            let wrapped = if j < n / 2 {
                fft - (n / 2 - j)
            } else {
                j - n / 2
            };
            index += wrapped * stride;
            stride *= fft;
            scale /= response(core::f64::consts::TAU * k / real(fft), g.alpha);
        }
        if let Some(to) = grid.get_mut(index) {
            *to = c * Complex::new(T::from_f64(scale), T::ZERO);
        }
    }
    kernel::transform(grid, g.fft, line, sign);
}

/// Check all inputs before changing an output buffer.
fn validate<T: Float, const D: usize>(
    points: &[[T; D]],
    strengths: &[Complex<T>],
    targets: &[[T; D]],
    eps: T,
    out: usize,
    scratch: usize,
) -> Result<Geometry<D>, Error> {
    length(strengths.len(), points.len(), "strengths")?;
    length(out, targets.len(), "out")?;
    if !strengths
        .iter()
        .all(|c| c.re.is_finite() && c.im.is_finite())
    {
        return Err(invalid("strengths", "must be finite"));
    }
    let g = geometry(points, targets, eps)?;
    if scratch < g.needed {
        return Err(Error::Length {
            name: "scratch",
            expected: g.needed,
            found: scratch,
        });
    }
    Ok(g)
}

/// Adds up waves at scattered points and gives the result at any frequencies you choose. Use it
/// when neither the points nor the frequencies lie on a grid.
///
/// Sum `strengths[j] exp(sign i dot(points[j], targets[k]))` in 1, 2 or 3 dimensions.
///
/// Coordinates are not reduced modulo 2 pi. Large sums use a Gaussian type 1
/// spread followed by a type 2 transform. Small sums use direct evaluation.
/// Scratch needs [`nufft3_scratch_len`] elements.
///
/// # How it fits
///
/// Get `scratch` from [`nufft3_scratch_len`](crate::nufft3_scratch_len). For errors on the inputs
/// use [`nufft3_u`](crate::nufft3_u). If your targets are regular modes, [`nufft1`](crate::nufft1)
/// is the better choice. The method is a type 3 [non-uniform fast Fourier
/// transform](https://en.wikipedia.org/wiki/Non-uniform_fast_Fourier_transform).
///
/// The dot product of points and targets is a phase in radians.
/// Coordinates are not reduced; output follows target order, with no integer mode order.
/// The sign convention: `Sign::Plus` uses `exp(+i phase)`; `Sign::Minus` uses `exp(-i phase)`.
/// For f32, geometry and kernel coefficients are computed in f64 and rounded once at conversion.
/// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
/// No published coefficient table is used.
/// Validation errors leave output buffers unchanged.
///
/// # Errors
/// Errors name `points`, `strengths`, `targets`, `eps`, `out` or `scratch` for
/// invalid coordinates, lengths, tolerance or grid size. See the scratch
/// function for limits. On error, `out` is unchanged. No allocation is used.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, Sign, nufft3, nufft3_scratch_len};
/// let points = [[0.5_f64]];
/// let targets = [[0.0], [0.3]];
/// let mut work = vec![Complex::ZERO; nufft3_scratch_len(&points, &targets, 1e-9)?];
/// let mut out = [Complex::ZERO; 2];
/// nufft3(&points, &[Complex::new(2.0, 0.0)], &targets, Sign::Plus, 1e-9, &mut out, &mut work)?;
/// assert_eq!(out[0].re, 2.0);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// - Barnett, A. H., Magland, J., af Klinteberg, L. (2019), A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel: constants, not read.
/// - Dutt, A., Rokhlin, V. (1993), Fast Fourier Transforms for Nonequispaced Data: algorithm, not read.
/// - Greengard, L., Lee, J. Y. (2004), Accelerating the Nonuniform Fast Fourier Transform: algorithm, not read.
/// - Method: `docs/methods/targets.md#nufft3`.
/// <!-- bibliography:end -->
pub fn nufft3<T: Float, const D: usize>(
    points: &[[T; D]],
    strengths: &[Complex<T>],
    targets: &[[T; D]],
    sign: Sign,
    eps: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let g = validate(points, strengths, targets, eps, out.len(), scratch.len())?;
    execute(
        points,
        targets,
        |j| strengths.get(j).copied().unwrap_or(Complex::ZERO),
        sign,
        1.0,
        scratch,
        g,
        |k, v| {
            if let Some(to) = out.get_mut(k) {
                *to = v;
            }
        },
    );
    crate::line::finite_out(out, "nufft3")?;
    Ok(())
}

/// Broadcast a validated uncertainty slice.
fn deviation<S: Copy>(values: &[S], i: usize, zero: S) -> S {
    values
        .get(if values.len() == 1 { 0 } else { i })
        .copied()
        .unwrap_or(zero)
}

/// Reject malformed standard uncertainties before writing values.
fn deviations<T: Float, const D: usize>(
    std_dev: GridStdDev<'_, T, D>,
    count: usize,
) -> Result<(), Error> {
    for n in [std_dev.strengths.len(), std_dev.points.len()] {
        if n != 1 {
            length(n, count, "std_dev")?;
        }
    }
    let good = |v: T| v.is_finite() && v >= T::ZERO;
    if !std_dev.strengths.iter().all(|v| good(v.re) && good(v.im))
        || !std_dev.points.iter().flatten().copied().all(good)
    {
        return Err(invalid("std_dev", "must be finite and not negative"));
    }
    Ok(())
}

/// Propagate sample variances with a transform at twice the frequencies.
fn sample_variance<T: Float, const D: usize>(
    points: &[[T; D]],
    targets: &[[T; D]],
    std_dev: GridStdDev<'_, T, D>,
    sign: Sign,
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
    g: Geometry<D>,
) {
    let mut total = T::ZERO;
    for j in 0..points.len() {
        let s = deviation(std_dev.strengths, j, Complex::ZERO);
        total = total + s.re * s.re + s.im * s.im;
    }
    execute(
        points,
        targets,
        |j| {
            let s = deviation(std_dev.strengths, j, Complex::ZERO);
            Complex::new(s.re * s.re - s.im * s.im, T::ZERO)
        },
        sign,
        2.0,
        scratch,
        g,
        |k, q| {
            if let Some(to) = variance.get_mut(k) {
                let half = T::from_f64(0.5);
                *to = ComplexVariance {
                    re: half * (total + q.re),
                    im: half * (total - q.re),
                    covariance: half * q.im,
                };
            }
        },
    );
}

/// Add the first-derivative covariance of independent source position errors.
fn position_variance<T: Float, const D: usize>(
    points: &[[T; D]],
    strengths: &[Complex<T>],
    targets: &[[T; D]],
    std_dev: GridStdDev<'_, T, D>,
    sign: Sign,
    buffers: (&mut [ComplexVariance<T>], &mut [Complex<T>]),
    g: Geometry<D>,
) {
    let (variance, scratch) = buffers;
    for axis in 0..D {
        let mut total = T::ZERO;
        let value = |j| {
            let p = deviation(std_dev.points, j, [T::ZERO; D])
                .get(axis)
                .copied()
                .unwrap_or(T::ZERO);
            let c = strengths.get(j).copied().unwrap_or(Complex::ZERO);
            c * Complex::new(p, T::ZERO)
        };
        for j in 0..points.len() {
            let v = value(j);
            total = total + v.re * v.re + v.im * v.im;
        }
        execute(
            points,
            targets,
            |j| {
                let v = value(j);
                v * v
            },
            sign,
            2.0,
            scratch,
            g,
            |k, q| {
                if let (Some(to), Some(s)) = (variance.get_mut(k), targets.get(k)) {
                    let s = s.get(axis).copied().unwrap_or(T::ZERO);
                    let half = s * s * T::from_f64(0.5);
                    to.re = to.re + half * (total - q.re);
                    to.im = to.im + half * (total + q.re);
                    to.covariance = to.covariance - half * q.im;
                }
            },
        );
    }
}

/// [`nufft3`](crate::nufft3) plus the uncertainty of each output. Use it when the strengths or the
/// source positions are measured values with errors.
///
/// Type 3 sum with independent strength and source position uncertainties.
///
/// `std_dev` uses [`GridStdDev`]. Each list has one entry per source, or one
/// entry for all sources. Strength covariance uses the exact linear rule,
/// up to transform error. Position covariance uses the first derivative.
/// Targets are exact. All real and imaginary components, positions and samples
/// are independent. Variances and covariance are returned for each output.
/// Doubled-frequency transforms compute the Fourier kernel squares.
/// The values have the same bits as [`nufft3`]. Zero deviations give zero.
///
/// # How it fits
///
/// The plain form is [`nufft3`](crate::nufft3). Use [`polar`](crate::polar) for amplitude and
/// phase. The scratch size is the one from [`nufft3_scratch_len`](crate::nufft3_scratch_len).
///
/// The dot product of points and targets is a phase in radians.
/// Coordinates are not reduced; output follows target order, with no integer mode order.
/// The sign convention: `Sign::Plus` uses `exp(+i phase)`; `Sign::Minus` uses `exp(-i phase)`.
/// For f32, geometry and kernel coefficients are computed in f64 and rounded once at conversion.
/// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
/// No published coefficient table is used.
/// Validation errors leave output buffers unchanged.
///
/// # Errors
/// The same rules as [`nufft3`] apply. A malformed, negative or non-finite
/// uncertainty names `std_dev`. A wrong covariance length names `variance`.
/// On error both output buffers are unchanged. Scratch uses the same size.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, ComplexVariance, GridStdDev, Sign, nufft3_u, nufft3_scratch_len};
/// let points = [[0.5_f64]];
/// let targets = [[0.0]];
/// let mut work = vec![Complex::ZERO; nufft3_scratch_len(&points, &targets, 1e-9)?];
/// let mut out = [Complex::ZERO];
/// let mut variance = [ComplexVariance::ZERO];
/// let std_dev = GridStdDev { strengths: &[Complex::new(0.1, 0.2)], points: &[[0.0]] };
/// nufft3_u(&points, &[Complex::new(2.0, 0.0)], &targets, std_dev, Sign::Plus, 1e-9, (&mut out, &mut variance), &mut work)?;
/// assert!((variance[0].re - 0.01).abs() < 1e-9);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// Same method as [`nufft3`]; see its references.
/// <!-- bibliography:end -->
pub fn nufft3_u<T: Float, const D: usize>(
    points: &[[T; D]],
    strengths: &[Complex<T>],
    targets: &[[T; D]],
    std_dev: GridStdDev<'_, T, D>,
    sign: Sign,
    eps: T,
    buffers: (&mut [Complex<T>], &mut [ComplexVariance<T>]),
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let (out, variance) = buffers;
    let g = validate(points, strengths, targets, eps, out.len(), scratch.len())?;
    deviations(std_dev, points.len())?;
    length(variance.len(), targets.len(), "variance")?;
    execute(
        points,
        targets,
        |j| strengths.get(j).copied().unwrap_or(Complex::ZERO),
        sign,
        1.0,
        scratch,
        g,
        |k, v| {
            if let Some(to) = out.get_mut(k) {
                *to = v;
            }
        },
    );
    sample_variance(points, targets, std_dev, sign, variance, scratch, g);
    position_variance(
        points,
        strengths,
        targets,
        std_dev,
        sign,
        (variance, scratch),
        g,
    );
    crate::line::finite_out(out, "nufft3_u")?;
    crate::line::finite_variance(variance, "nufft3_u")?;
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/targets.rs"]
mod forms;
pub use forms::*;
