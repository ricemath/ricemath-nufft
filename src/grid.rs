//! Tensor Fourier grids. The last axis varies fastest.
use crate::{Complex, ComplexVariance, Error, Float, Sign};

/// Independent standard uncertainties for a tensor transform.
///
/// `strengths` has one real and imaginary uncertainty per sample, or one pair
/// for all samples. `points` has one array per point, or one array for all
/// points. Each array has one standard uncertainty per axis, in radians.
/// All components and all samples are independent. Position propagation uses
/// the first derivative. Strength propagation is exact up to transform error.
#[derive(Clone, Copy, Debug)]
pub struct GridStdDev<'a, T, const D: usize> {
    /// Standard uncertainties of the complex strengths or modes.
    pub strengths: &'a [Complex<T>],
    /// Standard uncertainties of each position axis.
    pub points: &'a [[T; D]],
}

/// A named input error.
fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Validate an exact slice length.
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

/// Checked product of the axis sizes.
fn count<const D: usize>(shape: [usize; D]) -> Result<usize, Error> {
    if !(2..=3).contains(&D) || shape.contains(&0) {
        return Err(invalid("shape", "needs two or three nonzero axes"));
    }
    shape.iter().try_fold(1_usize, |n, &v| {
        n.checked_mul(v)
            .filter(|&n| u32::try_from(n).is_ok())
            .ok_or(Error::Overflow {
                function: "nufft_grid_scratch_len",
            })
    })
}

/// Tensor work geometry, including doubled frequencies for uncertainty sums.
#[derive(Clone, Copy)]
struct Geometry<const D: usize> {
    lengths: [usize; D],
    width: usize,
    cells: usize,
    line: usize,
    nodes: kernel::Nodes,
}

/// Select a kernel width and oversampled tensor sizes.
fn geometry<T: Float, const D: usize>(shape: [usize; D], eps: T) -> Result<Geometry<D>, Error> {
    count(shape)?;
    let mut lengths = [0; D];
    for (to, n) in lengths.iter_mut().zip(shape) {
        let doubled = n
            .checked_mul(2)
            .and_then(|n| n.checked_add(1))
            .ok_or(Error::Overflow {
                function: "nufft_grid_scratch_len",
            })?;
        *to = crate::nufft_scratch_len(doubled, eps)?;
    }
    let cells = lengths
        .iter()
        .try_fold(1_usize, |n, &v| n.checked_mul(v))
        .ok_or(Error::Overflow {
            function: "nufft_grid_scratch_len",
        })?;
    let line = lengths.iter().copied().max().unwrap_or(0);
    let mut width = 7;
    let mut threshold = 0.1;
    while threshold > eps.to_f64() * 1.000_001 {
        threshold *= 0.1;
        width += 1;
    }
    Ok(Geometry {
        lengths,
        width,
        cells,
        line,
        nodes: kernel::Nodes::new(width),
    })
}

/// Tells you how many working cells to give to the two- and three-dimensional fast functions. Call
/// it before any grid function.
///
/// Number of complex scratch elements for a two- or three-dimensional shape.
///
/// All grid functions, including the uncertainty forms, use this size.
/// Extra scratch is accepted. The caller owns all storage.
///
/// # How it fits
///
/// It sizes the memory for [`nufft1_2d`](crate::nufft1_2d), [`nufft2_2d`](crate::nufft2_2d),
/// [`nufft1_3d`](crate::nufft1_3d), [`nufft2_3d`](crate::nufft2_3d) and their `_u` forms. For one
/// dimension use [`nufft_scratch_len`](crate::nufft_scratch_len).
///
/// The result counts complex buffer items, not bytes.
/// There is no mode order or sign argument; angles, where present, are in radians.
/// For f32 and f64, geometry is computed in f64; no transform sum is computed.
/// No output buffer is changed on error.
///
/// # Errors
/// Reject zero axes, dimensions other than two or three, and size overflow.
/// `eps` must be finite and in `[1e-12, 0.1]` for f64 or `[1e-5, 0.1]` for f32.
///
/// # Examples
/// ```
/// use ricemath_nufft::nufft_grid_scratch_len;
/// assert!(nufft_grid_scratch_len([3, 4], 1e-9_f64)? > 12);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
pub fn nufft_grid_scratch_len<T: Float, const D: usize>(
    shape: [usize; D],
    eps: T,
) -> Result<usize, Error> {
    let g = geometry(shape, eps)?;
    g.cells.checked_add(g.line).ok_or(Error::Overflow {
        function: "nufft_grid_scratch_len",
    })
}

/// All checks precede output writes.
fn validate<T: Float, const D: usize>(
    points: &[[T; D]],
    values: &[Complex<T>],
    shape: [usize; D],
    eps: T,
    out: usize,
    scratch: usize,
    type_one: bool,
) -> Result<Geometry<D>, Error> {
    let modes = count(shape)?;
    length(
        values.len(),
        if type_one { points.len() } else { modes },
        if type_one { "strengths" } else { "modes" },
    )?;
    length(out, if type_one { modes } else { points.len() }, "out")?;
    if !points.iter().flatten().all(|x| x.is_finite()) {
        return Err(invalid("points", "must be finite"));
    }
    if !values.iter().all(|c| c.re.is_finite() && c.im.is_finite()) {
        return Err(invalid(
            if type_one { "strengths" } else { "modes" },
            "must be finite",
        ));
    }
    let needed = nufft_grid_scratch_len(shape, eps)?;
    if scratch < needed {
        return Err(Error::Length {
            name: "scratch",
            expected: needed,
            found: scratch,
        });
    }
    geometry(shape, eps)
}

/// A flat rising mode as a vector of signed frequencies.
fn frequency<const D: usize>(mut flat: usize, shape: [usize; D]) -> [f64; D] {
    let mut k = [0.0; D];
    for (to, &n) in k.iter_mut().zip(shape.iter()).rev() {
        *to = kernel::real(flat % n) - kernel::real(n / 2);
        flat /= n;
    }
    k
}

/// Wrapped tensor index and deconvolution factor for one mode.
fn coefficient<const D: usize>(k: [f64; D], g: Geometry<D>, factor: f64) -> (usize, f64) {
    let mut index = 0;
    let mut response = 1.0;
    for (&v, &n) in k.iter().zip(g.lengths.iter()) {
        let v = v * factor;
        // Frequencies fit in 32 bits. Find the exact integer without a float cast.
        let absolute = kernel::float_index(v.abs());
        let wrapped = if v < 0.0 { n - absolute } else { absolute };
        index = index * n + wrapped;
        response *= kernel::response(v, n, &g.nodes);
    }
    (index, 1.0 / response)
}

/// Visit the tensor product of cached one-dimensional compact stencils.
fn stencil<T: Float, const D: usize>(
    point: &[T; D],
    g: Geometry<D>,
    factor: f64,
    mut visit: impl FnMut(usize, T),
) {
    // The smallest accepted epsilon gives width 18, hence at most 19 cells.
    let mut weights = [[(0, T::ZERO); 19]; D];
    for ((axis, &x), &n) in weights.iter_mut().zip(point).zip(&g.lengths) {
        let mut next = 0;
        kernel::stencil(
            T::from_f64(kernel::angle(x) * factor),
            n,
            g.width,
            |j, w| {
                if let Some(to) = axis.get_mut(next) {
                    *to = (j, w);
                }
                next += 1;
            },
        );
    }
    stencil_axes(&weights, &g.lengths, g.width + 1, 0, T::ONE, &mut visit);
}

/// Walk cached tensor weights. Geometry bounds all index products.
fn stencil_axes<T: Float>(
    weights: &[[(usize, T); 19]],
    lengths: &[usize],
    used: usize,
    index: usize,
    weight: T,
    visit: &mut impl FnMut(usize, T),
) {
    if let (Some((axis, tail)), Some((&n, rest))) = (weights.split_first(), lengths.split_first()) {
        for &(j, w) in axis.iter().take(used) {
            stencil_axes(tail, rest, used, index * n + j, weight * w, visit);
        }
    } else {
        visit(index, weight);
    }
}

/// Spread strengths, then take each axis Fourier sum.
fn spread<T: Float, const D: usize>(
    points: &[[T; D]],
    value: impl Fn(usize) -> Complex<T>,
    sign: Sign,
    g: Geometry<D>,
    grid: &mut [Complex<T>],
    line: &mut [Complex<T>],
) {
    grid.fill(Complex::ZERO);
    for (j, p) in points.iter().enumerate() {
        let c = value(j);
        stencil(p, g, 1.0, |i, w| {
            if let Some(to) = grid.get_mut(i) {
                *to = *to + c * Complex::new(w, T::ZERO);
            }
        });
    }
    kernel::transform(grid, g.lengths, line, sign);
}

/// Read one Fourier coefficient after spreading.
fn read<T: Float, const D: usize>(
    grid: &[Complex<T>],
    k: [f64; D],
    g: Geometry<D>,
    factor: f64,
) -> Complex<T> {
    let (i, scale) = coefficient(k, g, factor);
    grid.get(i).copied().unwrap_or(Complex::ZERO) * Complex::new(T::from_f64(scale), T::ZERO)
}

/// Fill deconvolved modes, then take each axis Fourier sum.
fn modes<T: Float, const D: usize>(
    shape: [usize; D],
    value: impl Fn(usize) -> Complex<T>,
    sign: Sign,
    g: Geometry<D>,
    grid: &mut [Complex<T>],
    line: &mut [Complex<T>],
) {
    grid.fill(Complex::ZERO);
    for i in 0..count(shape).unwrap_or(0) {
        let (j, scale) = coefficient(frequency(i, shape), g, 1.0);
        if let Some(to) = grid.get_mut(j) {
            *to = value(i) * Complex::new(T::from_f64(scale), T::ZERO);
        }
    }
    kernel::transform(grid, g.lengths, line, sign);
}

/// Interpolate a point from a periodic tensor grid.
fn interpolate<T: Float, const D: usize>(
    point: &[T; D],
    grid: &[Complex<T>],
    g: Geometry<D>,
    factor: f64,
) -> Complex<T> {
    let mut sum = Complex::ZERO;
    stencil(point, g, factor, |j, w| {
        sum = sum + grid.get(j).copied().unwrap_or(Complex::ZERO) * Complex::new(w, T::ZERO);
    });
    sum
}

/// Common value transform. Geometry has been validated.
fn execute<T: Float, const D: usize>(
    points: &[[T; D]],
    values: &[Complex<T>],
    shape: [usize; D],
    sign: Sign,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
    g: Geometry<D>,
    type_one: bool,
) {
    let (grid, line) = scratch.split_at_mut(g.cells);
    if type_one {
        spread(
            points,
            |j| values.get(j).copied().unwrap_or(Complex::ZERO),
            sign,
            g,
            grid,
            line,
        );
        for (i, to) in out.iter_mut().enumerate() {
            *to = read(grid, frequency(i, shape), g, 1.0);
        }
    } else {
        modes(
            shape,
            |j| values.get(j).copied().unwrap_or(Complex::ZERO),
            sign,
            g,
            grid,
            line,
        );
        for (p, to) in points.iter().zip(out) {
            *to = interpolate(p, grid, g, 1.0);
        }
    }
}

/// Broadcast a validated uncertainty list.
fn deviation<S: Copy>(values: &[S], i: usize, zero: S) -> S {
    values
        .get(if values.len() == 1 { 0 } else { i })
        .copied()
        .unwrap_or(zero)
}

/// Validate both uncertainty lists with the shared argument name.
fn deviations<T: Float, const D: usize>(
    std_dev: GridStdDev<'_, T, D>,
    samples: usize,
    points: usize,
) -> Result<(), Error> {
    for (found, expected) in [
        (std_dev.strengths.len(), samples),
        (std_dev.points.len(), points),
    ] {
        if found != 1 {
            length(found, expected, "std_dev")?;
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

/// Add a rank-one derivative covariance.
fn add<T: Float>(to: &mut ComplexVariance<T>, derivative: Complex<T>) {
    to.re = to.re + derivative.re * derivative.re;
    to.im = to.im + derivative.im * derivative.im;
    to.covariance = to.covariance + derivative.re * derivative.im;
}

/// Propagate independent sample errors through a doubled Fourier transform.
fn sample_variance<T: Float, const D: usize>(
    points: &[[T; D]],
    std_dev: GridStdDev<'_, T, D>,
    shape: [usize; D],
    sign: Sign,
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
    g: Geometry<D>,
    type_one: bool,
) {
    let (grid, line) = scratch.split_at_mut(g.cells);
    let samples = if type_one {
        points.len()
    } else {
        count(shape).unwrap_or(0)
    };
    let mut total = T::ZERO;
    for j in 0..samples {
        let s = deviation(std_dev.strengths, j, Complex::ZERO);
        total = total + s.re * s.re + s.im * s.im;
    }
    let value = |j| {
        let s = deviation(std_dev.strengths, j, Complex::ZERO);
        Complex::new(s.re * s.re - s.im * s.im, T::ZERO)
    };
    if type_one {
        spread(points, value, sign, g, grid, line);
    } else {
        modes(shape, value, sign, g, grid, line);
    }
    let half = T::from_f64(0.5);
    for (i, to) in variance.iter_mut().enumerate() {
        let q = if type_one {
            read(grid, frequency(i, shape), g, 2.0)
        } else {
            points
                .get(i)
                .map_or(Complex::ZERO, |p| interpolate(p, grid, g, 2.0))
        };
        *to = ComplexVariance {
            re: half * (total + q.re),
            im: half * (total - q.re),
            covariance: half * q.im,
        };
    }
}

/// Type 1 position covariance uses two doubled-frequency sums per axis.
fn positions_one<T: Float, const D: usize>(
    points: &[[T; D]],
    values: &[Complex<T>],
    std_dev: GridStdDev<'_, T, D>,
    shape: [usize; D],
    sign: Sign,
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
    g: Geometry<D>,
) {
    let (grid, line) = scratch.split_at_mut(g.cells);
    for axis in 0..D {
        let mut total = T::ZERO;
        spread(
            points,
            |j| {
                let c = values.get(j).copied().unwrap_or(Complex::ZERO);
                let p = deviation(std_dev.points, j, [T::ZERO; D])
                    .get(axis)
                    .copied()
                    .unwrap_or(T::ZERO);
                Complex::new(
                    (c.im * c.im - c.re * c.re) * p * p,
                    -T::from_f64(2.0) * c.re * c.im * p * p,
                )
            },
            sign,
            g,
            grid,
            line,
        );
        for (j, c) in values.iter().enumerate() {
            let p = deviation(std_dev.points, j, [T::ZERO; D])
                .get(axis)
                .copied()
                .unwrap_or(T::ZERO);
            total = total + (c.re * c.re + c.im * c.im) * p * p;
        }
        for (i, to) in variance.iter_mut().enumerate() {
            let k = frequency(i, shape);
            let q = read(grid, k, g, 2.0);
            let v = T::from_f64(k.get(axis).copied().unwrap_or(0.0));
            let scale = v * v * T::from_f64(0.5);
            to.re = to.re + scale * (total + q.re);
            to.im = to.im + scale * (total - q.re);
            to.covariance = to.covariance + scale * q.im;
        }
    }
}

/// Type 2 position covariance transforms one derivative per axis.
fn positions_two<T: Float, const D: usize>(
    points: &[[T; D]],
    values: &[Complex<T>],
    std_dev: GridStdDev<'_, T, D>,
    shape: [usize; D],
    sign: Sign,
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
    g: Geometry<D>,
) {
    let (grid, line) = scratch.split_at_mut(g.cells);
    for axis in 0..D {
        modes(
            shape,
            |j| {
                let c = values.get(j).copied().unwrap_or(Complex::ZERO);
                let k = T::from_f64(frequency(j, shape).get(axis).copied().unwrap_or(0.0));
                Complex::new(-k * c.im, k * c.re)
            },
            sign,
            g,
            grid,
            line,
        );
        for (j, (point, to)) in points.iter().zip(variance.iter_mut()).enumerate() {
            let p = deviation(std_dev.points, j, [T::ZERO; D])
                .get(axis)
                .copied()
                .unwrap_or(T::ZERO);
            add(
                to,
                interpolate(point, grid, g, 1.0) * Complex::new(p, T::ZERO),
            );
        }
    }
}

/// Type 1 transform for points in plane: it turns values at scattered points `(x, y)` into a
/// two-dimensional block of Fourier modes.
///
/// Type 1 Fourier sum in 2 dimensions.
///
/// Each axis rises from `-shape[axis]/2`. The last axis varies fastest.
/// Points are angles in radians, reduced modulo `2 pi`. The tensor kernel
/// uses an oversampled grid and a Fourier sum along each axis.
/// Scratch needs [`nufft_grid_scratch_len`] elements.
///
/// # How it fits
///
/// Its partner is [`nufft2_2d`](crate::nufft2_2d). With uncertainties use
/// [`nufft1_2d_u`](crate::nufft1_2d_u). The same idea with three axes is
/// [`nufft1_3d`](crate::nufft1_3d). Get `scratch` from
/// [`nufft_grid_scratch_len`](crate::nufft_grid_scratch_len).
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
/// Reject non-finite points or strengths, zero shape axes, size overflow,
/// incorrect input or output lengths, and short scratch. `eps` must be finite
/// and in `[1e-12, 0.1]` for f64 or `[1e-5, 0.1]` for f32.
/// On error, output buffers are unchanged.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, Sign, nufft_grid_scratch_len, nufft1_2d};
/// let mut out = [Complex::ZERO; 1];
/// let mut scratch = [Complex::ZERO; 1056];
/// nufft1_2d(&[[0.0_f64; 2]], &[Complex::new(2.0, 0.0)], [1, 1], Sign::Plus, 1e-6, &mut out, &mut scratch)?;
/// assert!((out[0].re - 2.0).abs() < 1e-5);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// - Barnett, A. H., Magland, J., af Klinteberg, L. (2019), A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel: constants, not read.
/// - Dutt, A., Rokhlin, V. (1993), Fast Fourier Transforms for Nonequispaced Data: algorithm, not read.
/// - Greengard, L., Lee, J. Y. (2004), Accelerating the Nonuniform Fast Fourier Transform: algorithm, not read.
/// - Method: `docs/methods/grid.md#nufft1_2d`.
/// <!-- bibliography:end -->
pub fn nufft1_2d<T: Float>(
    points: &[[T; 2]],
    strengths: &[Complex<T>],
    shape: [usize; 2],
    sign: Sign,
    eps: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let g = validate(
        points,
        strengths,
        shape,
        eps,
        out.len(),
        scratch.len(),
        true,
    )?;
    execute(points, strengths, shape, sign, out, scratch, g, true);
    crate::line::finite_out(out, "nufft1_2d")?;
    Ok(())
}

/// [`nufft1_2d`](crate::nufft1_2d) plus the uncertainty of each mode. Use it when the strengths or
/// the positions are measured values with errors.
///
/// Type 1 Fourier sum in 2 dimensions, with independent input uncertainties.
///
/// Each axis rises from `-shape[axis]/2`. The last axis varies fastest.
/// Points are angles in radians, reduced modulo `2 pi`. The tensor kernel
/// uses an oversampled grid and a Fourier sum along each axis.
/// Strength variances use the exact linear rule through doubled frequencies.
/// Position variances use the first derivative. Errors of all components,
/// samples, and position axes are independent. Values have the same bits as
/// the value-only function. Zero uncertainties give zero covariance.
/// Scratch needs [`nufft_grid_scratch_len`] elements.
///
/// # How it fits
///
/// The plain form is [`nufft1_2d`](crate::nufft1_2d). The type 2 partner is
/// [`nufft2_2d_u`](crate::nufft2_2d_u). Use [`polar`](crate::polar) for amplitude and phase.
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
/// Reject non-finite points or strengths, zero shape axes, size overflow,
/// incorrect input or output lengths, and short scratch. `eps` must be finite
/// and in `[1e-12, 0.1]` for f64 or `[1e-5, 0.1]` for f32.
/// `std_dev` lists must have one item or one per sample or point, respectively.
/// Each component must be finite and not negative. Errors name `std_dev`.
/// `buffers` pairs the value output `out` with its `variance` output.
/// `variance` must have the output length.
/// On error, output buffers are unchanged.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, Sign, nufft_grid_scratch_len, nufft1_2d_u, GridStdDev, ComplexVariance};
/// let mut out = [Complex::ZERO; 1];
/// let mut scratch = [Complex::ZERO; 1056];
/// let std_dev = GridStdDev { strengths: &[Complex::new(0.1, 0.2)], points: &[[0.0; 2]] };
/// let mut variance = [ComplexVariance::ZERO; 1];
/// nufft1_2d_u(&[[0.0_f64; 2]], &[Complex::new(2.0, 0.0)], [1, 1], std_dev, Sign::Plus, 1e-6, (&mut out, &mut variance), &mut scratch)?;
/// assert!((out[0].re - 2.0).abs() < 1e-5);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// Same method as [`nufft1_2d`]; see its references.
/// <!-- bibliography:end -->
pub fn nufft1_2d_u<T: Float>(
    points: &[[T; 2]],
    strengths: &[Complex<T>],
    shape: [usize; 2],
    std_dev: GridStdDev<'_, T, 2>,
    sign: Sign,
    eps: T,
    buffers: (&mut [Complex<T>], &mut [ComplexVariance<T>]),
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let (out, variance) = buffers;
    let g = validate(
        points,
        strengths,
        shape,
        eps,
        out.len(),
        scratch.len(),
        true,
    )?;
    deviations(std_dev, strengths.len(), points.len())?;
    length(variance.len(), out.len(), "variance")?;
    execute(points, strengths, shape, sign, out, scratch, g, true);
    sample_variance(points, std_dev, shape, sign, variance, scratch, g, true);
    positions_one(
        points, strengths, std_dev, shape, sign, variance, scratch, g,
    );
    crate::line::finite_out(out, "nufft1_2d_u")?;
    crate::line::finite_variance(variance, "nufft1_2d_u")?;
    Ok(())
}

/// Type 2 transform for points in plane: it finds the wave sum at scattered points `(x, y)` from a
/// two-dimensional block of modes.
///
/// Type 2 Fourier sum in 2 dimensions.
///
/// Each axis rises from `-shape[axis]/2`. The last axis varies fastest.
/// Points are angles in radians, reduced modulo `2 pi`. The tensor kernel
/// uses an oversampled grid and a Fourier sum along each axis.
/// Scratch needs [`nufft_grid_scratch_len`] elements.
///
/// # How it fits
///
/// Its partner is [`nufft1_2d`](crate::nufft1_2d). With uncertainties use
/// [`nufft2_2d_u`](crate::nufft2_2d_u). The same idea with three axes is
/// [`nufft2_3d`](crate::nufft2_3d). Get `scratch` from
/// [`nufft_grid_scratch_len`](crate::nufft_grid_scratch_len).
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
/// Reject non-finite points or modes, zero shape axes, size overflow,
/// incorrect input or output lengths, and short scratch. `eps` must be finite
/// and in `[1e-12, 0.1]` for f64 or `[1e-5, 0.1]` for f32.
/// On error, output buffers are unchanged.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, Sign, nufft_grid_scratch_len, nufft2_2d};
/// let mut out = [Complex::ZERO; 1];
/// let mut scratch = [Complex::ZERO; 1056];
/// nufft2_2d(&[[0.0_f64; 2]], &[Complex::new(2.0, 0.0)], [1, 1], Sign::Plus, 1e-6, &mut out, &mut scratch)?;
/// assert!((out[0].re - 2.0).abs() < 1e-5);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// - Barnett, A. H., Magland, J., af Klinteberg, L. (2019), A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel: constants, not read.
/// - Dutt, A., Rokhlin, V. (1993), Fast Fourier Transforms for Nonequispaced Data: algorithm, not read.
/// - Greengard, L., Lee, J. Y. (2004), Accelerating the Nonuniform Fast Fourier Transform: algorithm, not read.
/// - Method: `docs/methods/grid.md#nufft2_2d`.
/// <!-- bibliography:end -->
pub fn nufft2_2d<T: Float>(
    points: &[[T; 2]],
    modes: &[Complex<T>],
    shape: [usize; 2],
    sign: Sign,
    eps: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let g = validate(points, modes, shape, eps, out.len(), scratch.len(), false)?;
    execute(points, modes, shape, sign, out, scratch, g, false);
    crate::line::finite_out(out, "nufft2_2d")?;
    Ok(())
}

/// [`nufft2_2d`](crate::nufft2_2d) plus the uncertainty of each output value. Use it when the modes
/// or the positions are measured values with errors.
///
/// Type 2 Fourier sum in 2 dimensions, with independent input uncertainties.
///
/// Each axis rises from `-shape[axis]/2`. The last axis varies fastest.
/// Points are angles in radians, reduced modulo `2 pi`. The tensor kernel
/// uses an oversampled grid and a Fourier sum along each axis.
/// Strength variances use the exact linear rule through doubled frequencies.
/// Position variances use the first derivative. Errors of all components,
/// samples, and position axes are independent. Values have the same bits as
/// the value-only function. Zero uncertainties give zero covariance.
/// Scratch needs [`nufft_grid_scratch_len`] elements.
///
/// # How it fits
///
/// The plain form is [`nufft2_2d`](crate::nufft2_2d). The type 1 partner is
/// [`nufft1_2d_u`](crate::nufft1_2d_u). Use [`polar`](crate::polar) for amplitude and phase.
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
/// Reject non-finite points or modes, zero shape axes, size overflow,
/// incorrect input or output lengths, and short scratch. `eps` must be finite
/// and in `[1e-12, 0.1]` for f64 or `[1e-5, 0.1]` for f32.
/// `std_dev` lists must have one item or one per sample or point, respectively.
/// Each component must be finite and not negative. Errors name `std_dev`.
/// `buffers` pairs the value output `out` with its `variance` output.
/// `variance` must have the output length.
/// On error, output buffers are unchanged.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, Sign, nufft_grid_scratch_len, nufft2_2d_u, GridStdDev, ComplexVariance};
/// let mut out = [Complex::ZERO; 1];
/// let mut scratch = [Complex::ZERO; 1056];
/// let std_dev = GridStdDev { strengths: &[Complex::new(0.1, 0.2)], points: &[[0.0; 2]] };
/// let mut variance = [ComplexVariance::ZERO; 1];
/// nufft2_2d_u(&[[0.0_f64; 2]], &[Complex::new(2.0, 0.0)], [1, 1], std_dev, Sign::Plus, 1e-6, (&mut out, &mut variance), &mut scratch)?;
/// assert!((out[0].re - 2.0).abs() < 1e-5);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// Same method as [`nufft2_2d`]; see its references.
/// <!-- bibliography:end -->
pub fn nufft2_2d_u<T: Float>(
    points: &[[T; 2]],
    modes: &[Complex<T>],
    shape: [usize; 2],
    std_dev: GridStdDev<'_, T, 2>,
    sign: Sign,
    eps: T,
    buffers: (&mut [Complex<T>], &mut [ComplexVariance<T>]),
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let (out, variance) = buffers;
    let g = validate(points, modes, shape, eps, out.len(), scratch.len(), false)?;
    deviations(std_dev, modes.len(), points.len())?;
    length(variance.len(), out.len(), "variance")?;
    execute(points, modes, shape, sign, out, scratch, g, false);
    sample_variance(points, std_dev, shape, sign, variance, scratch, g, false);
    positions_two(points, modes, std_dev, shape, sign, variance, scratch, g);
    crate::line::finite_out(out, "nufft2_2d_u")?;
    crate::line::finite_variance(variance, "nufft2_2d_u")?;
    Ok(())
}

/// Type 1 transform for points in space: it turns values at scattered points `(x, y, z)` into a
/// three-dimensional block of Fourier modes.
///
/// Type 1 Fourier sum in 3 dimensions.
///
/// Each axis rises from `-shape[axis]/2`. The last axis varies fastest.
/// Points are angles in radians, reduced modulo `2 pi`. The tensor kernel
/// uses an oversampled grid and a Fourier sum along each axis.
/// Scratch needs [`nufft_grid_scratch_len`] elements.
///
/// # How it fits
///
/// Its partner is [`nufft2_3d`](crate::nufft2_3d). With uncertainties use
/// [`nufft1_3d_u`](crate::nufft1_3d_u). The same idea with two axes is
/// [`nufft1_2d`](crate::nufft1_2d). Get `scratch` from
/// [`nufft_grid_scratch_len`](crate::nufft_grid_scratch_len).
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
/// Reject non-finite points or strengths, zero shape axes, size overflow,
/// incorrect input or output lengths, and short scratch. `eps` must be finite
/// and in `[1e-12, 0.1]` for f64 or `[1e-5, 0.1]` for f32.
/// On error, output buffers are unchanged.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, Sign, nufft_grid_scratch_len, nufft1_3d};
/// let mut out = [Complex::ZERO; 1];
/// let mut scratch = [Complex::ZERO; 32800];
/// nufft1_3d(&[[0.0_f64; 3]], &[Complex::new(2.0, 0.0)], [1, 1, 1], Sign::Plus, 1e-6, &mut out, &mut scratch)?;
/// assert!((out[0].re - 2.0).abs() < 1e-5);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// - Barnett, A. H., Magland, J., af Klinteberg, L. (2019), A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel: constants, not read.
/// - Dutt, A., Rokhlin, V. (1993), Fast Fourier Transforms for Nonequispaced Data: algorithm, not read.
/// - Greengard, L., Lee, J. Y. (2004), Accelerating the Nonuniform Fast Fourier Transform: algorithm, not read.
/// - Method: `docs/methods/grid.md#nufft1_3d`.
/// <!-- bibliography:end -->
pub fn nufft1_3d<T: Float>(
    points: &[[T; 3]],
    strengths: &[Complex<T>],
    shape: [usize; 3],
    sign: Sign,
    eps: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let g = validate(
        points,
        strengths,
        shape,
        eps,
        out.len(),
        scratch.len(),
        true,
    )?;
    execute(points, strengths, shape, sign, out, scratch, g, true);
    crate::line::finite_out(out, "nufft1_3d")?;
    Ok(())
}

/// [`nufft1_3d`](crate::nufft1_3d) plus the uncertainty of each mode. Use it when the strengths or
/// the positions are measured values with errors.
///
/// Type 1 Fourier sum in 3 dimensions, with independent input uncertainties.
///
/// Each axis rises from `-shape[axis]/2`. The last axis varies fastest.
/// Points are angles in radians, reduced modulo `2 pi`. The tensor kernel
/// uses an oversampled grid and a Fourier sum along each axis.
/// Strength variances use the exact linear rule through doubled frequencies.
/// Position variances use the first derivative. Errors of all components,
/// samples, and position axes are independent. Values have the same bits as
/// the value-only function. Zero uncertainties give zero covariance.
/// Scratch needs [`nufft_grid_scratch_len`] elements.
///
/// # How it fits
///
/// The plain form is [`nufft1_3d`](crate::nufft1_3d). The type 2 partner is
/// [`nufft2_3d_u`](crate::nufft2_3d_u). Use [`polar`](crate::polar) for amplitude and phase.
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
/// Reject non-finite points or strengths, zero shape axes, size overflow,
/// incorrect input or output lengths, and short scratch. `eps` must be finite
/// and in `[1e-12, 0.1]` for f64 or `[1e-5, 0.1]` for f32.
/// `std_dev` lists must have one item or one per sample or point, respectively.
/// Each component must be finite and not negative. Errors name `std_dev`.
/// `buffers` pairs the value output `out` with its `variance` output.
/// `variance` must have the output length.
/// On error, output buffers are unchanged.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, Sign, nufft_grid_scratch_len, nufft1_3d_u, GridStdDev, ComplexVariance};
/// let mut out = [Complex::ZERO; 1];
/// let mut scratch = [Complex::ZERO; 32800];
/// let std_dev = GridStdDev { strengths: &[Complex::new(0.1, 0.2)], points: &[[0.0; 3]] };
/// let mut variance = [ComplexVariance::ZERO; 1];
/// nufft1_3d_u(&[[0.0_f64; 3]], &[Complex::new(2.0, 0.0)], [1, 1, 1], std_dev, Sign::Plus, 1e-6, (&mut out, &mut variance), &mut scratch)?;
/// assert!((out[0].re - 2.0).abs() < 1e-5);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// Same method as [`nufft1_3d`]; see its references.
/// <!-- bibliography:end -->
pub fn nufft1_3d_u<T: Float>(
    points: &[[T; 3]],
    strengths: &[Complex<T>],
    shape: [usize; 3],
    std_dev: GridStdDev<'_, T, 3>,
    sign: Sign,
    eps: T,
    buffers: (&mut [Complex<T>], &mut [ComplexVariance<T>]),
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let (out, variance) = buffers;
    let g = validate(
        points,
        strengths,
        shape,
        eps,
        out.len(),
        scratch.len(),
        true,
    )?;
    deviations(std_dev, strengths.len(), points.len())?;
    length(variance.len(), out.len(), "variance")?;
    execute(points, strengths, shape, sign, out, scratch, g, true);
    sample_variance(points, std_dev, shape, sign, variance, scratch, g, true);
    positions_one(
        points, strengths, std_dev, shape, sign, variance, scratch, g,
    );
    crate::line::finite_out(out, "nufft1_3d_u")?;
    crate::line::finite_variance(variance, "nufft1_3d_u")?;
    Ok(())
}

/// Type 2 transform for points in space: it finds the wave sum at scattered points `(x, y, z)` from
/// a three-dimensional block of modes.
///
/// Type 2 Fourier sum in 3 dimensions.
///
/// Each axis rises from `-shape[axis]/2`. The last axis varies fastest.
/// Points are angles in radians, reduced modulo `2 pi`. The tensor kernel
/// uses an oversampled grid and a Fourier sum along each axis.
/// Scratch needs [`nufft_grid_scratch_len`] elements.
///
/// # How it fits
///
/// Its partner is [`nufft1_3d`](crate::nufft1_3d). With uncertainties use
/// [`nufft2_3d_u`](crate::nufft2_3d_u). The same idea with two axes is
/// [`nufft2_2d`](crate::nufft2_2d). Get `scratch` from
/// [`nufft_grid_scratch_len`](crate::nufft_grid_scratch_len).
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
/// Reject non-finite points or modes, zero shape axes, size overflow,
/// incorrect input or output lengths, and short scratch. `eps` must be finite
/// and in `[1e-12, 0.1]` for f64 or `[1e-5, 0.1]` for f32.
/// On error, output buffers are unchanged.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, Sign, nufft_grid_scratch_len, nufft2_3d};
/// let mut out = [Complex::ZERO; 1];
/// let mut scratch = [Complex::ZERO; 32800];
/// nufft2_3d(&[[0.0_f64; 3]], &[Complex::new(2.0, 0.0)], [1, 1, 1], Sign::Plus, 1e-6, &mut out, &mut scratch)?;
/// assert!((out[0].re - 2.0).abs() < 1e-5);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// - Barnett, A. H., Magland, J., af Klinteberg, L. (2019), A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel: constants, not read.
/// - Dutt, A., Rokhlin, V. (1993), Fast Fourier Transforms for Nonequispaced Data: algorithm, not read.
/// - Greengard, L., Lee, J. Y. (2004), Accelerating the Nonuniform Fast Fourier Transform: algorithm, not read.
/// - Method: `docs/methods/grid.md#nufft2_3d`.
/// <!-- bibliography:end -->
pub fn nufft2_3d<T: Float>(
    points: &[[T; 3]],
    modes: &[Complex<T>],
    shape: [usize; 3],
    sign: Sign,
    eps: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let g = validate(points, modes, shape, eps, out.len(), scratch.len(), false)?;
    execute(points, modes, shape, sign, out, scratch, g, false);
    crate::line::finite_out(out, "nufft2_3d")?;
    Ok(())
}

/// [`nufft2_3d`](crate::nufft2_3d) plus the uncertainty of each output value. Use it when the modes
/// or the positions are measured values with errors.
///
/// Type 2 Fourier sum in 3 dimensions, with independent input uncertainties.
///
/// Each axis rises from `-shape[axis]/2`. The last axis varies fastest.
/// Points are angles in radians, reduced modulo `2 pi`. The tensor kernel
/// uses an oversampled grid and a Fourier sum along each axis.
/// Strength variances use the exact linear rule through doubled frequencies.
/// Position variances use the first derivative. Errors of all components,
/// samples, and position axes are independent. Values have the same bits as
/// the value-only function. Zero uncertainties give zero covariance.
/// Scratch needs [`nufft_grid_scratch_len`] elements.
///
/// # How it fits
///
/// The plain form is [`nufft2_3d`](crate::nufft2_3d). The type 1 partner is
/// [`nufft1_3d_u`](crate::nufft1_3d_u). Use [`polar`](crate::polar) for amplitude and phase.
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
/// Reject non-finite points or modes, zero shape axes, size overflow,
/// incorrect input or output lengths, and short scratch. `eps` must be finite
/// and in `[1e-12, 0.1]` for f64 or `[1e-5, 0.1]` for f32.
/// `std_dev` lists must have one item or one per sample or point, respectively.
/// Each component must be finite and not negative. Errors name `std_dev`.
/// `buffers` pairs the value output `out` with its `variance` output.
/// `variance` must have the output length.
/// On error, output buffers are unchanged.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, Sign, nufft_grid_scratch_len, nufft2_3d_u, GridStdDev, ComplexVariance};
/// let mut out = [Complex::ZERO; 1];
/// let mut scratch = [Complex::ZERO; 32800];
/// let std_dev = GridStdDev { strengths: &[Complex::new(0.1, 0.2)], points: &[[0.0; 3]] };
/// let mut variance = [ComplexVariance::ZERO; 1];
/// nufft2_3d_u(&[[0.0_f64; 3]], &[Complex::new(2.0, 0.0)], [1, 1, 1], std_dev, Sign::Plus, 1e-6, (&mut out, &mut variance), &mut scratch)?;
/// assert!((out[0].re - 2.0).abs() < 1e-5);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// Same method as [`nufft2_3d`]; see its references.
/// <!-- bibliography:end -->
pub fn nufft2_3d_u<T: Float>(
    points: &[[T; 3]],
    modes: &[Complex<T>],
    shape: [usize; 3],
    std_dev: GridStdDev<'_, T, 3>,
    sign: Sign,
    eps: T,
    buffers: (&mut [Complex<T>], &mut [ComplexVariance<T>]),
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let (out, variance) = buffers;
    let g = validate(points, modes, shape, eps, out.len(), scratch.len(), false)?;
    deviations(std_dev, modes.len(), points.len())?;
    length(variance.len(), out.len(), "variance")?;
    execute(points, modes, shape, sign, out, scratch, g, false);
    sample_variance(points, std_dev, shape, sign, variance, scratch, g, false);
    positions_two(points, modes, std_dev, shape, sign, variance, scratch, g);
    crate::line::finite_out(out, "nufft2_3d_u")?;
    crate::line::finite_variance(variance, "nufft2_3d_u")?;
    Ok(())
}

/// Tensor kernel operations and strided Fourier sums.
mod kernel {
    /// The quadrature nodes of the Fourier integral, shared with the one-dimensional code.
    pub(super) use crate::line::{Nodes, response};
    use crate::{Complex, Float, Sign, fft};
    /// An index as a real number. Length validation bounds all indices to 32 bits.
    pub(super) fn real(i: usize) -> f64 {
        f64::from(u32::try_from(i).unwrap_or(u32::MAX))
    }

    /// Reduce the position before multiplication by a frequency or grid length.
    pub(super) fn angle<T: Float>(x: T) -> f64 {
        x.to_f64() % core::f64::consts::TAU
    }

    /// The exponential-of-semicircle kernel at a grid distance.
    fn kernel(distance: f64, width: usize) -> f64 {
        let t = distance * 2.0 / real(width);
        if t.abs() >= 1.0 {
            return 0.0;
        }
        libm::exp(2.3 * real(width) * (libm::sqrt(1.0 - t * t) - 1.0))
    }

    pub(super) fn stencil<T: Float>(
        x: T,
        len: usize,
        width: usize,
        mut visit: impl FnMut(usize, T),
    ) {
        let mut position = angle(x) * real(len) / core::f64::consts::TAU;
        if position < 0.0 {
            position += real(len);
        }
        // The reduced position lies within a validated 32-bit grid.
        let center = libm::floor(position);
        for offset in 0..=width {
            let cell = center + real(offset) - real(width / 2);
            let wrapped = (cell + real(len)) % real(len);
            let index = float_index(wrapped);
            visit(index, T::from_f64(kernel(cell - position, width)));
        }
    }

    /// Convert a bounded, non-negative grid coordinate to an index.
    pub(super) fn float_index(value: f64) -> usize {
        // Use bit decomposition to avoid a narrowing float cast.
        let bits = value.to_bits();
        let exponent = i32::try_from((bits >> 52) & 0x7ff).unwrap_or(0) - 1023;
        if exponent < 0 {
            return 0;
        }
        let mantissa = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
        usize::try_from(mantissa >> u32::try_from(52 - exponent).unwrap_or(52)).unwrap_or(0)
    }

    /// Fourier sum along each axis. The line buffer has the largest axis length.
    pub(super) fn transform<T: Float, const D: usize>(
        grid: &mut [Complex<T>],
        lengths: [usize; D],
        line: &mut [Complex<T>],
        sign: Sign,
    ) {
        let mut stride = 1;
        for &length in lengths.iter().rev() {
            for block in grid.chunks_exact_mut(length * stride) {
                for offset in 0..stride {
                    for (j, to) in line.iter_mut().take(length).enumerate() {
                        *to = block
                            .get(offset + j * stride)
                            .copied()
                            .unwrap_or(Complex::ZERO);
                    }
                    if let Some(work) = line.get_mut(..length) {
                        fft::transform(work, sign);
                    }
                    for (j, &value) in line.iter().take(length).enumerate() {
                        if let Some(to) = block.get_mut(offset + j * stride) {
                            *to = value;
                        }
                    }
                }
            }
            stride *= length;
        }
    }
}

#[rustfmt::skip]
#[path = "generated/grid.rs"]
mod forms;
pub use forms::*;
