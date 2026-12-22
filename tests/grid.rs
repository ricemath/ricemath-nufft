//! Tests for the grid transforms.
#[cfg(test)]
mod common;

use ricemath_nufft::{Complex, Sign, nufft_grid_scratch_len, nufft1_2d};

#[test]
fn grid_center_is_strength_sum() {
    let mut out = [Complex::ZERO; 12];
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len([3, 4], 1e-9).unwrap()];
    nufft1_2d(
        &[[0.1, -0.4]],
        &[Complex::new(2.0, -1.0)],
        [3, 4],
        Sign::Plus,
        1e-9,
        &mut out,
        &mut scratch,
    )
    .unwrap();
    assert!((out[6].re - 2.0_f64).abs() < 1e-8);
}
