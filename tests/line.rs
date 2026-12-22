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

#[cfg(test)]
fn real<T: ricemath_nufft::Float>(text: &str) -> Vec<T> {
    common::list::<f64>(text)
        .into_iter()
        .map(T::from_f64)
        .collect()
}

#[cfg(test)]
fn complex<T: ricemath_nufft::Float>(text: &str) -> Vec<Complex<T>> {
    real::<T>(text)
        .chunks_exact(2)
        .map(|p| Complex::new(p[0], p[1]))
        .collect()
}

#[cfg(test)]
fn close<T: ricemath_nufft::Float>(got: &[T], row: &common::Row, eps: T) {
    let limit = 10.0 * eps.to_f64() * row.scale.parse::<f64>().unwrap();
    let expected = common::list::<f64>(row.value);
    assert_eq!(got.len(), expected.len());
    for (a, b) in got.iter().zip(expected) {
        assert!(
            (a.to_f64() - b).abs() <= limit,
            "{} {b} limit {limit}",
            a.to_f64()
        );
    }
}

#[cfg(test)]
fn replay<T: ricemath_nufft::Float>(eps: T) {
    use ricemath_nufft::{ComplexVariance, InputStdDev, nudft2_direct, nufft1_u};
    for name in ["type1_1d", "type2_1d"] {
        for r in common::rows(name) {
            let sign = if r.args[0] == "1" {
                Sign::Plus
            } else {
                Sign::Minus
            };
            let n = r.args[1].parse().unwrap();
            let points = real(r.args[2]);
            let values = complex(r.args[3]);
            let mut out = vec![Complex::ZERO; if name == "type1_1d" { n } else { points.len() }];
            let mut scratch = vec![Complex::ZERO; nufft_scratch_len(n, eps).unwrap()];
            if name == "type1_1d" {
                nufft1(&points, &values, sign, eps, &mut out, &mut scratch).unwrap();
            } else {
                nufft2(&points, &values, sign, eps, &mut out, &mut scratch).unwrap();
                let mut direct = out.clone();
                nudft2_direct(&points, &values, sign, &mut direct).unwrap();
                close(
                    &direct.iter().flat_map(|v| [v.re, v.im]).collect::<Vec<_>>(),
                    &r,
                    eps,
                );
            }
            close(
                &out.iter().flat_map(|v| [v.re, v.im]).collect::<Vec<_>>(),
                &r,
                eps,
            );
        }
    }
    for r in common::rows("type1_1d_u") {
        let n = r.args[0].parse().unwrap();
        let points = real(r.args[1]);
        let strengths = complex(r.args[2]);
        let s = complex(r.args[3]);
        let p = real(r.args[4]);
        let std_dev = InputStdDev {
            strengths: &s,
            points: &p,
        };
        let mut out = vec![Complex::ZERO; n];
        let mut variance = vec![ComplexVariance::ZERO; n];
        let mut scratch = vec![Complex::ZERO; nufft_scratch_len(2 * n + 1, eps).unwrap()];
        nufft1_u(
            &points,
            &strengths,
            std_dev,
            Sign::Plus,
            eps,
            &mut out,
            &mut variance,
            &mut scratch,
        )
        .unwrap();
        close(
            &variance
                .iter()
                .flat_map(|v| [v.re, v.im, v.covariance])
                .collect::<Vec<_>>(),
            &r,
            eps,
        );
    }
}

#[test]
fn fixtures_f64_and_f32() {
    replay(1e-12_f64);
    replay(1e-5_f32);
}

/// A fixed generator for points and values outside the fixture sizes.
#[cfg(test)]
fn random(seed: &mut u32) -> f64 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    f64::from(*seed) / f64::from(u32::MAX) * 2.0 - 1.0
}

#[cfg(test)]
fn properties<T: ricemath_nufft::Float>(minimum_power: i32) {
    use ricemath_nufft::nudft2_direct;
    let mut seed = 991;
    for n in [2, 3, 7, 19, 33, 65, 130] {
        let points: Vec<_> = (0..31)
            .map(|_| T::from_f64(30.0 * random(&mut seed)))
            .collect();
        for sign in [Sign::Minus, Sign::Plus] {
            for power in 1..=minimum_power {
                let eps = T::from_f64(10.0_f64.powi(-power));
                let mut scratch = vec![Complex::ZERO; nufft_scratch_len(n, eps).unwrap()];
                let strengths: Vec<_> = points
                    .iter()
                    .map(|_| {
                        Complex::new(
                            T::from_f64(random(&mut seed)),
                            T::from_f64(random(&mut seed)),
                        )
                    })
                    .collect();
                let modes: Vec<_> = (0..n)
                    .map(|_| {
                        Complex::new(
                            T::from_f64(random(&mut seed)),
                            T::from_f64(random(&mut seed)),
                        )
                    })
                    .collect();
                let mut direct = vec![Complex::ZERO; n];
                let mut fast = direct.clone();
                nudft1_direct(&points, &strengths, sign, &mut direct).unwrap();
                nufft1(&points, &strengths, sign, eps, &mut fast, &mut scratch).unwrap();
                compare(&fast, &direct, &strengths, eps);
                direct.resize(points.len(), Complex::ZERO);
                fast.resize(points.len(), Complex::ZERO);
                nudft2_direct(&points, &modes, sign, &mut direct).unwrap();
                nufft2(&points, &modes, sign, eps, &mut fast, &mut scratch).unwrap();
                compare(&fast, &direct, &modes, eps);
            }
        }
    }
}

#[cfg(test)]
fn compare<T: ricemath_nufft::Float>(
    fast: &[Complex<T>],
    direct: &[Complex<T>],
    values: &[Complex<T>],
    eps: T,
) {
    let scale: f64 = values
        .iter()
        .map(|c| c.re.to_f64().hypot(c.im.to_f64()))
        .sum();
    let limit = 10.0 * eps.to_f64() * scale.max(1.0);
    for (a, b) in fast.iter().zip(direct) {
        let error = (a.re.to_f64() - b.re.to_f64()).hypot(a.im.to_f64() - b.im.to_f64());
        assert!(
            error <= limit,
            "error {error} limit {limit} eps {}",
            eps.to_f64()
        );
    }
}

#[test]
fn random_sizes_and_every_tolerance() {
    properties::<f64>(12);
    properties::<f32>(5);
}
