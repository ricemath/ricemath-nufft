//! Tensor kernel operations and strided Fourier sums.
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

/// Fourier integral of the kernel. The sine substitution removes the endpoint root.
pub(super) fn response(k: f64, len: usize, width: usize) -> f64 {
    let half = real(width) / 2.0;
    let step = core::f64::consts::FRAC_PI_2 / 256.0;
    let mut sum = 0.0;
    for j in 0..=256 {
        let theta = real(j) * step;
        let (s, c) = libm::sincos(theta);
        let weight = if j == 0 || j == 256 { 0.5 } else { 1.0 };
        sum += weight
            * libm::exp(2.3 * real(width) * (c - 1.0))
            * c
            * libm::cos(core::f64::consts::TAU * k * half * s / real(len));
    }
    2.0 * half * step * sum
}

/// Visit the compact support around one periodic point.
pub(super) fn stencil<T: Float>(x: T, len: usize, width: usize, mut visit: impl FnMut(usize, T)) {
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
