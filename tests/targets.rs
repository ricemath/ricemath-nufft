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

#[cfg(test)]
fn random(seed: &mut u32) -> f64 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    f64::from(*seed) / f64::from(u32::MAX) * 2.0 - 1.0
}

#[cfg(test)]
fn direct<T: Float, const D: usize>(
    points: &[[T; D]],
    strengths: &[Complex<T>],
    targets: &[[T; D]],
    sign: Sign,
) -> Vec<Complex<T>> {
    targets
        .iter()
        .map(|s| {
            points
                .iter()
                .zip(strengths)
                .fold(Complex::ZERO, |sum, (p, &c)| {
                    let phase: f64 = p
                        .iter()
                        .zip(s)
                        .map(|(&p, &s)| p.to_f64() * s.to_f64())
                        .sum();
                    let (sn, cs) = phase.sin_cos();
                    sum + c * Complex::new(
                        T::from_f64(cs),
                        T::from_f64(if sign == Sign::Plus { sn } else { -sn }),
                    )
                })
        })
        .collect()
}

#[cfg(test)]
fn property<T: Float, const D: usize>(eps: T, count: usize, target_count: usize, offset: f64) {
    let mut seed = 183;
    let points: Vec<[T; D]> = (0..count)
        .map(|_| core::array::from_fn(|_| T::from_f64(0.3 * random(&mut seed) + offset)))
        .collect();
    let targets: Vec<[T; D]> = (0..target_count)
        .map(|_| core::array::from_fn(|_| T::from_f64(0.7 * random(&mut seed) - offset)))
        .collect();
    let strengths: Vec<_> = (0..count)
        .map(|_| {
            Complex::new(
                T::from_f64(random(&mut seed)),
                T::from_f64(random(&mut seed)),
            )
        })
        .collect();
    let mut scratch = vec![Complex::ZERO; nufft3_scratch_len(&points, &targets, eps).unwrap()];
    let mut out = vec![Complex::ZERO; targets.len()];
    for sign in [Sign::Plus, Sign::Minus] {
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
        let expected = direct(&points, &strengths, &targets, sign);
        let error: f64 = out
            .iter()
            .zip(&expected)
            .map(|(a, b)| {
                (a.re.to_f64() - b.re.to_f64()).powi(2) + (a.im.to_f64() - b.im.to_f64()).powi(2)
            })
            .sum();
        let norm: f64 = expected
            .iter()
            .map(|v| v.re.to_f64().powi(2) + v.im.to_f64().powi(2))
            .sum();
        assert!(
            error.sqrt() <= 10.0 * eps.to_f64() * norm.sqrt(),
            "D={D} eps={} relative={}",
            eps.to_f64(),
            (error / norm).sqrt()
        );
    }
}

#[test]
fn random_fast_1d() {
    for eps in [0.1, 1e-6, 1e-12] {
        property::<f64, 1>(eps, 67, 65, 10.0);
    }
    property::<f32, 1>(1e-5, 67, 65, 10.0);
}
#[test]
fn random_fast_2d() {
    for eps in [0.1, 1e-6, 1e-12] {
        property::<f64, 2>(eps, 67, 65, 1.0);
    }
    property::<f32, 2>(1e-5, 67, 65, 1.0);
}
#[test]
fn random_fast_3d() {
    property::<f64, 3>(1e-12, 67, 65, 1.0);
    property::<f32, 3>(1e-5, 67, 65, 1.0);
}
