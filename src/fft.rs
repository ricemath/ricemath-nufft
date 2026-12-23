//! An in-place radix-two Fourier sum. Neither sign divides by the length.
use crate::{Complex, Float, Sign};

/// Transform a power-of-two slice. The caller checks its length.
pub(crate) fn transform<T: Float>(values: &mut [Complex<T>], sign: Sign) {
    let n = values.len();
    let mut reversed = 0;
    for i in 1..n {
        let mut bit = n / 2;
        while bit != 0 && reversed & bit != 0 {
            reversed ^= bit;
            bit /= 2;
        }
        reversed ^= bit;
        if i < reversed {
            values.swap(i, reversed);
        }
    }
    let direction = if sign == Sign::Plus { 1.0 } else { -1.0 };
    let mut width = 2;
    while width <= n {
        let half = width / 2;
        let denom = f64::from(u32::try_from(width).unwrap_or(u32::MAX));
        for j in 0..half {
            let angle = direction
                * core::f64::consts::TAU
                * f64::from(u32::try_from(j).unwrap_or(u32::MAX))
                / denom;
            let (sine, cosine) = libm::sincos(angle);
            let twiddle = Complex::new(T::from_f64(cosine), T::from_f64(sine));
            for block in values.chunks_exact_mut(width) {
                let (left, right) = block.split_at_mut(half);
                if let (Some(a), Some(b)) = (left.get_mut(j), right.get_mut(j)) {
                    let turned = *b * twiddle;
                    let first = *a;
                    *a = first + turned;
                    *b = first - turned;
                }
            }
        }
        if width == n {
            break;
        }
        width *= 2;
    }
}
