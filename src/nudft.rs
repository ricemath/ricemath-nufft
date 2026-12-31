//! The non-uniform transform of type 1 in one dimension by its defining sum.

use crate::{Complex, ComplexVariance, Error, Float};

/// The sign of the exponent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    /// The kernel is `e^(-i k x)`.
    Minus,
    /// The kernel is `e^(i k x)`.
    Plus,
}

/// An index as a float. The callers check that a length fits in 32 bits.
fn real<T: Float>(i: usize) -> T {
    T::from_f64(f64::from(u32::try_from(i).unwrap_or(u32::MAX)))
}

/// `e^(-+i k x)`.
fn unit<T: Float>(k: T, x: T, exponent: Sign) -> Complex<T> {
    let (sin, cos) = (k * x).sin_cos();
    match exponent {
        Sign::Minus => Complex::new(cos, -sin),
        Sign::Plus => Complex::new(cos, sin),
    }
}

/// Adds up waves at your scattered points the slow, exact way. Use it to check a fast result, or
/// when you have few points.
///
/// The type 1 transform (from points to modes) by the defining sum:
/// `out[i] = sum over j of strengths[j] e^(-+i k points[j])` with `k = i - out.len() / 2`.
///
/// `points` are angles in radians with period `2 pi`. The modes `k` rise. The work is
/// `points.len() * out.len()`: the function is the reference of the fast ones. With no points
/// the result is 0.
///
/// # How it fits
///
/// The fast version is [`nufft1`](crate::nufft1). With uncertainties use
/// [`nudft1_direct_u`](crate::nudft1_direct_u). The type 2 direct sum is
/// [`nudft2_direct`](crate::nudft2_direct). The sum is the type 1 case of the [non-uniform discrete
/// Fourier transform](https://en.wikipedia.org/wiki/Non-uniform_discrete_Fourier_transform).
///
/// Points and position uncertainties are in radians, with point period `2 pi`.
/// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
/// Each mode axis rises from `-floor(n/2)`; the last grid axis varies fastest.
/// The general algorithm uses the caller's type, f32 or f64.
/// No published coefficient table is used.
/// Validation errors leave `out` unchanged.
/// After arithmetic `Error::Overflow`, `out` is not defined.
///
/// # Errors
/// [`Error::Length`] when `strengths` does not have the length of `points`, or when `out` is empty
/// or has more than `2^32 - 1` items; [`Error::InvalidInput`] when an input is not finite;
/// [`Error::Overflow`] when an output is not finite. After `Overflow`, `out` is not defined.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, Sign, nudft1_direct};
/// let mut out = [Complex::ZERO; 3];
/// nudft1_direct(&[0.0, 0.5], &[Complex::new(1.0, 0.0); 2], Sign::Plus, &mut out)?;
/// assert_eq!(out[1].re, 2.0);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// - no named author (2026), Non-uniform discrete Fourier transform: see-also, not read.
/// - Method: `docs/methods/nudft.md#nudft1_direct`.
/// <!-- bibliography:end -->
pub fn nudft1_direct<T: Float>(
    points: &[T],
    strengths: &[Complex<T>],
    sign: Sign,
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    if strengths.len() != points.len() {
        return Err(Error::Length {
            name: "strengths",
            expected: points.len(),
            found: strengths.len(),
        });
    }
    if out.is_empty() || u32::try_from(out.len()).is_err() {
        return Err(Error::Length {
            name: "out",
            expected: 1,
            found: out.len(),
        });
    }
    if !points.iter().all(|v| v.is_finite()) {
        return Err(Error::InvalidInput {
            name: "points",
            reason: "must be finite",
        });
    }
    if !strengths
        .iter()
        .all(|v| v.re.is_finite() && v.im.is_finite())
    {
        return Err(Error::InvalidInput {
            name: "strengths",
            reason: "must be finite",
        });
    }
    let middle = real::<T>(out.len() / 2);
    for (i, to) in out.iter_mut().enumerate() {
        let k = real::<T>(i) - middle;
        let terms = points.iter().zip(strengths);
        *to = terms.fold(Complex::ZERO, |sum, (&x, &c)| sum + c * unit(k, x, sign));
    }
    crate::line::finite_out(out, "nudft1_direct")
}

/// The standard uncertainties of the inputs of [`nudft1_direct_u`]. Each list has one item for
/// each point, or one item for all points. All errors are independent.
#[derive(Debug, Clone, Copy)]
pub struct InputStdDev<'a, T> {
    /// Of the real part and of the imaginary part of each strength.
    pub strengths: &'a [Complex<T>],
    /// Of each position, in radians. Give `&[0]` for exact positions.
    pub points: &'a [T],
}

/// The same slow, exact sum as [`nudft1_direct`](crate::nudft1_direct), plus the uncertainty of
/// each output. Use it when you want to know how sure each mode is.
///
/// [`nudft1_direct`] with the standard uncertainty of each strength and of each position.
///
/// The transform is linear in the strengths, so their part of `variance` is exact. The part of the
/// positions is the first derivative: it is correct when `k` times the uncertainty is small
/// against 1. `out` has the same bits as the result of [`nudft1_direct`].
///
/// # How it fits
///
/// The fast version is [`nufft1_u`](crate::nufft1_u). Use [`polar`](crate::polar) to turn a result
/// and its variance into amplitude and phase. The first-derivative rule for the positions is
/// [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// Points and position uncertainties are in radians, with point period `2 pi`.
/// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
/// Each mode axis rises from `-floor(n/2)`; the last grid axis varies fastest.
/// The general algorithm uses the caller's type, f32 or f64.
/// No published coefficient table is used.
/// Validation errors leave `out` unchanged.
/// After arithmetic `Error::Overflow`, `out` is not defined.
/// If the value transform overflows, `variance` has not yet been written.
///
/// # Errors
/// The errors of [`nudft1_direct`], and an error that names `std_dev`, `point_std_dev` or
/// `variance` when a length is wrong or a value is negative or not finite. The outputs are then
/// unchanged on validation errors.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, ComplexVariance, InputStdDev, Sign, nudft1_direct_u};
/// let one = [Complex::new(1.0, 0.0); 2];
/// let std_dev = InputStdDev { strengths: &[Complex::new(0.5, 0.0)], points: &[0.0] };
/// let mut out = [Complex::ZERO; 3];
/// let mut variance = [ComplexVariance::ZERO; 3];
/// nudft1_direct_u(&[0.0, 0.5], &one, std_dev, Sign::Plus, &mut out, &mut variance)?;
/// assert_eq!(variance[1].re, 0.5);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// - no named author (2026), Propagation of uncertainty: see-also, not read.
/// - Method: `docs/methods/nudft.md#nudft1_direct_u`.
/// <!-- bibliography:end -->
pub fn nudft1_direct_u<T: Float>(
    points: &[T],
    strengths: &[Complex<T>],
    std_dev: InputStdDev<'_, T>,
    sign: Sign,
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
) -> Result<(), Error> {
    let n = points.len();
    check_std_dev("std_dev", std_dev.strengths, n, |s| [s.re, s.im])?;
    check_std_dev("point_std_dev", std_dev.points, n, |s| [s, s])?;
    if variance.len() != out.len() {
        return Err(Error::Length {
            name: "variance",
            expected: out.len(),
            found: variance.len(),
        });
    }
    nudft1_direct(points, strengths, sign, out)?;
    let middle = real::<T>(out.len() / 2);
    for (i, to) in variance.iter_mut().enumerate() {
        let k = real::<T>(i) - middle;
        let mut sum = ComplexVariance::<T>::ZERO;
        let uncertain = std_dev.strengths.iter().cycle();
        let moved = std_dev.points.iter().cycle();
        let inputs = points.iter().zip(strengths).zip(uncertain.zip(moved));
        for ((&x, &c), (s, &p)) in inputs {
            let w = unit(k, x, sign);
            let (a, b) = (s.re * s.re, s.im * s.im);
            // The derivative with the position is i k times the term; the sign has no effect.
            let term = c * w;
            let (d, e) = (-(k * p * term.im), k * p * term.re);
            sum.re = sum.re + a * (w.re * w.re) + b * (w.im * w.im) + d * d;
            sum.im = sum.im + a * (w.im * w.im) + b * (w.re * w.re) + e * e;
            sum.covariance = sum.covariance + (a - b) * (w.re * w.im) + d * e;
        }
        *to = sum;
    }
    crate::line::finite_out(out, "nudft1_direct_u")?;
    crate::line::finite_variance(variance, "nudft1_direct_u")?;
    Ok(())
}

/// Checks a list of standard uncertainties: `n` values or one value for all.
fn check_std_dev<S: Copy, T: Float>(
    name: &'static str,
    values: &[S],
    n: usize,
    parts: impl Fn(S) -> [T; 2],
) -> Result<(), Error> {
    if values.len() != n && values.len() != 1 {
        return Err(Error::Length {
            name,
            expected: n,
            found: values.len(),
        });
    }
    let good = |v: &T| v.is_finite() && *v >= T::ZERO;
    if values.iter().all(|&s| parts(s).iter().all(good)) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and not negative",
        })
    }
}

#[rustfmt::skip]
#[path = "generated/nudft.rs"]
mod forms;
pub use forms::*;
