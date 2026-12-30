//! probe
use ricemath_nufft::*;
#[test]
fn p() {
    println!("{:?}", nufft3_scratch_len(&[[0.5, 0.1, 0.3]], &[[0.2, 0.7, 0.4]], 0.1_f64));
    let mut out = [Complex::ZERO];
    println!("{:?}", nufft3(&[[0.5, 0.1, 0.3]], &[Complex::new(0.7, -0.2)], &[[0.2, 0.7, 0.4]], Sign::Plus, 0.1, &mut out, &mut vec![Complex::ZERO; 200000]));
}
