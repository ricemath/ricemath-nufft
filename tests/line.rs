//! Tests for the one-dimensional fast transforms.
#[cfg(test)]
mod common;

use ricemath_nufft::{Complex, Sign, nudft1_direct, nufft_scratch_len, nufft1, nufft2};

#[test]
fn fast_transforms_match_direct_sums() {
    let points = [0.1_f64, -0.7, 1.9];
    let strengths = [Complex::new(0.3, -0.2); 3];
    let mut out = [Complex::ZERO; 19];
    let mut direct = out;
    let mut scratch = vec![Complex::ZERO; nufft_scratch_len(19, 1e-10).unwrap()];
    nudft1_direct(&points, &strengths, Sign::Plus, &mut direct).unwrap();
    nufft1(
        &points,
        &strengths,
        Sign::Plus,
        1e-10,
        &mut out,
        &mut scratch,
    )
    .unwrap();
    for (a, b) in out.iter().zip(direct) {
        assert!((a.re - b.re).abs() < 1e-9);
        assert!((a.im - b.im).abs() < 1e-9);
    }
    let mut values = [Complex::ZERO; 3];
    nufft2(&points, &out, Sign::Minus, 1e-10, &mut values, &mut scratch).unwrap();
}
