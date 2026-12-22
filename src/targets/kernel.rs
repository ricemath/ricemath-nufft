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
    if let (Some((axis, tail)), Some((&n, rest))) = (weights.split_first(), shape.split_first()) {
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
