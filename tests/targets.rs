//! Tests for arbitrary target frequencies.
#[cfg(test)]
mod common;

use ricemath_nufft::{Complex, Float, Sign, nufft3, nufft3_scratch_len};

#[cfg(test)]
fn reals<T: Float>(text: &str) -> Vec<T> {
    common::list::<f64>(text)
        .into_iter()
        .map(T::from_f64)
        .collect()
}

#[cfg(test)]
fn coordinates<T: Float, const D: usize>(text: &str) -> Vec<[T; D]> {
    reals::<T>(text)
        .chunks_exact(D)
        .map(|p| core::array::from_fn(|a| p[a]))
        .collect()
}

#[cfg(test)]
fn replay<T: Float, const D: usize>(eps: T) {
    for row in common::rows(&format!("type3_{D}d")) {
        assert_eq!(row.error, "");
        let sign = if row.args[0] == "1" {
            Sign::Plus
        } else {
            Sign::Minus
        };
        let targets = coordinates::<T, D>(row.args[1]);
        let points = coordinates::<T, D>(row.args[2]);
        let strengths: Vec<_> = reals::<T>(row.args[3])
            .chunks_exact(2)
            .map(|p| Complex::new(p[0], p[1]))
            .collect();
        let mut out = vec![Complex::ZERO; targets.len()];
        let mut scratch = vec![Complex::ZERO; nufft3_scratch_len(&points, &targets, eps).unwrap()];
        nufft3(
            &points,
            &strengths,
            &targets,
            sign,
            eps,
            &mut out,
            &mut scratch,
        )
        .unwrap();
        let limit = 10.0 * eps.to_f64() * row.scale.parse::<f64>().unwrap();
        let expected = common::list::<f64>(row.value);
        assert_eq!(expected.len(), out.len() * 2);
        for (a, b) in out.iter().flat_map(|c| [c.re, c.im]).zip(expected) {
            assert!(
                (a.to_f64() - b).abs() <= limit,
                "D={D}, {} != {b}, limit={limit}",
                a.to_f64()
            );
        }
    }
}

#[test]
fn fixtures_1d() {
    replay::<f64, 1>(1e-12);
    replay::<f32, 1>(1e-5);
}
#[test]
fn fixtures_2d() {
    replay::<f64, 2>(1e-12);
    replay::<f32, 2>(1e-5);
}
#[test]
fn fixtures_3d() {
    replay::<f64, 3>(1e-12);
    replay::<f32, 3>(1e-5);
}
