//! The scratch length that type 3 asks for in three dimensions is enough for the call.

use ricemath_nufft::*;

#[test]
fn the_scratch_length_of_type_3_in_3d_is_enough() {
    let (points, targets) = ([[0.5, 0.1, 0.3]], [[0.2, 0.7, 0.4]]);
    let len = nufft3_scratch_len(&points, &targets, 0.1_f64).unwrap();
    let mut out = [Complex::ZERO];
    let strengths = [Complex::new(0.7, -0.2)];
    let scratch = &mut vec![Complex::ZERO; len];
    nufft3(
        &points,
        &strengths,
        &targets,
        Sign::Plus,
        0.1,
        &mut out,
        scratch,
    )
    .unwrap();
}
