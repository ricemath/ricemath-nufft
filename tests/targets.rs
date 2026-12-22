//! Tests for arbitrary target frequencies.
#[cfg(test)]
mod common;

use ricemath_nufft::{
    Complex, ComplexVariance, Error, Float, GridStdDev, Sign, nufft3, nufft3_scratch_len, nufft3_u,
};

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

#[cfg(test)]
fn reference_variance<T: Float, const D: usize>(
    points: &[[T; D]],
    strengths: &[Complex<T>],
    targets: &[[T; D]],
    std_dev: GridStdDev<'_, T, D>,
    sign: Sign,
) -> Vec<ComplexVariance<f64>> {
    targets
        .iter()
        .map(|s| {
            let mut v = ComplexVariance::ZERO;
            for (j, p) in points.iter().enumerate() {
                let angle: f64 = p
                    .iter()
                    .zip(s)
                    .map(|(&p, &s)| p.to_f64() * s.to_f64())
                    .sum();
                let (mut sn, cs) = angle.sin_cos();
                if sign == Sign::Minus {
                    sn = -sn;
                }
                let sigma = std_dev.strengths[if std_dev.strengths.len() == 1 { 0 } else { j }];
                let a = sigma.re.to_f64().powi(2);
                let b = sigma.im.to_f64().powi(2);
                v.re += cs * cs * a + sn * sn * b;
                v.im += sn * sn * a + cs * cs * b;
                v.covariance += cs * sn * (a - b);
                let c = strengths[j];
                let re = c.re.to_f64() * cs - c.im.to_f64() * sn;
                let im = c.re.to_f64() * sn + c.im.to_f64() * cs;
                for (&frequency, &sigma) in s
                    .iter()
                    .zip(&std_dev.points[if std_dev.points.len() == 1 { 0 } else { j }])
                {
                    let scale = (frequency.to_f64() * sigma.to_f64()).powi(2);
                    v.re += im * im * scale;
                    v.im += re * re * scale;
                    v.covariance -= re * im * scale;
                }
            }
            v
        })
        .collect()
}

#[cfg(test)]
fn uncertainty<T: Float, const D: usize>(eps: T, count: usize, target_count: usize) {
    let mut seed = 617;
    let points: Vec<[T; D]> = (0..count)
        .map(|_| core::array::from_fn(|_| T::from_f64(random(&mut seed) + 0.3)))
        .collect();
    let targets: Vec<[T; D]> = (0..target_count)
        .map(|_| core::array::from_fn(|_| T::from_f64(random(&mut seed) - 0.2)))
        .collect();
    let strengths: Vec<_> = (0..count)
        .map(|_| {
            Complex::new(
                T::from_f64(random(&mut seed)),
                T::from_f64(random(&mut seed)),
            )
        })
        .collect();
    let sigmas: Vec<_> = (0..count)
        .map(|_| {
            Complex::new(
                T::from_f64(0.1 * random(&mut seed).abs()),
                T::from_f64(0.2 * random(&mut seed).abs()),
            )
        })
        .collect();
    let positions: Vec<[T; D]> = (0..count)
        .map(|_| core::array::from_fn(|_| T::from_f64(0.01 * random(&mut seed).abs())))
        .collect();
    let mut scratch = vec![Complex::ZERO; nufft3_scratch_len(&points, &targets, eps).unwrap()];
    let mut out = vec![Complex::ZERO; target_count];
    let mut plain = out.clone();
    let mut variance = vec![ComplexVariance::ZERO; target_count];
    for sign in [Sign::Plus, Sign::Minus] {
        nufft3(
            &points,
            &strengths,
            &targets,
            sign,
            eps,
            &mut plain,
            &mut scratch,
        )
        .unwrap();
        let std_dev = GridStdDev {
            strengths: &sigmas,
            points: &positions,
        };
        nufft3_u(
            &points,
            &strengths,
            &targets,
            std_dev,
            sign,
            eps,
            (&mut out, &mut variance),
            &mut scratch,
        )
        .unwrap();
        for (a, b) in out.iter().zip(&plain) {
            assert_eq!(a.re.to_f64().to_bits(), b.re.to_f64().to_bits());
            assert_eq!(a.im.to_f64().to_bits(), b.im.to_f64().to_bits());
        }
        for (a, b) in variance.iter().zip(reference_variance(
            &points, &strengths, &targets, std_dev, sign,
        )) {
            for (a, b) in [(a.re, b.re), (a.im, b.im), (a.covariance, b.covariance)] {
                assert!(
                    (a.to_f64() - b).abs() < 10.0 * eps.to_f64() * b.abs().max(1.0),
                    "D={D} {} != {b}",
                    a.to_f64()
                );
            }
        }
    }
    for std_dev in [
        GridStdDev {
            strengths: &[Complex::ZERO],
            points: &[[T::ZERO; D]],
        },
        GridStdDev {
            strengths: &vec![Complex::ZERO; count],
            points: &vec![[T::ZERO; D]; count],
        },
    ] {
        nufft3_u(
            &points,
            &strengths,
            &targets,
            std_dev,
            Sign::Plus,
            eps,
            (&mut out, &mut variance),
            &mut scratch,
        )
        .unwrap();
        assert!(
            variance
                .iter()
                .all(|v| v.re == T::ZERO && v.im == T::ZERO && v.covariance == T::ZERO)
        );
    }
}

#[test]
fn uncertainty_direct_all_dimensions() {
    uncertainty::<f64, 1>(1e-12, 13, 11);
    uncertainty::<f64, 2>(1e-12, 13, 11);
    uncertainty::<f64, 3>(1e-12, 13, 11);
    uncertainty::<f32, 1>(1e-5, 13, 11);
    uncertainty::<f32, 2>(1e-5, 13, 11);
    uncertainty::<f32, 3>(1e-5, 13, 11);
}
#[test]
fn uncertainty_fast_1d() {
    uncertainty::<f64, 1>(1e-12, 67, 65);
    uncertainty::<f32, 1>(1e-5, 67, 65);
}
#[test]
fn uncertainty_fast_2d() {
    uncertainty::<f64, 2>(1e-12, 67, 65);
    uncertainty::<f32, 2>(1e-5, 67, 65);
}

#[cfg(test)]
fn named(error: Error, name: &str) {
    match error {
        Error::InvalidInput { name: found, .. } | Error::Length { name: found, .. } => {
            assert_eq!(found, name)
        }
        _ => panic!("wrong error: {error}"),
    }
}

#[test]
fn input_errors_and_unchanged_buffers() {
    let points = [[0.5_f64]];
    let targets = [[0.3]];
    let strengths = [Complex::new(1.0, 2.0)];
    let mut scratch = vec![Complex::ZERO; nufft3_scratch_len(&points, &targets, 1e-9).unwrap()];
    let sentinel = Complex::new(23.0, 17.0);
    let mut out = [sentinel];
    named(
        nufft3(
            &points,
            &[],
            &targets,
            Sign::Plus,
            1e-9,
            &mut out,
            &mut scratch,
        )
        .unwrap_err(),
        "strengths",
    );
    named(
        nufft3(
            &points,
            &strengths,
            &targets,
            Sign::Plus,
            1e-9,
            &mut [],
            &mut scratch,
        )
        .unwrap_err(),
        "out",
    );
    named(
        nufft3(
            &points,
            &strengths,
            &targets,
            Sign::Plus,
            1e-9,
            &mut out,
            &mut [],
        )
        .unwrap_err(),
        "scratch",
    );
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        named(
            nufft3(
                &[[bad]],
                &strengths,
                &targets,
                Sign::Plus,
                1e-9,
                &mut out,
                &mut scratch,
            )
            .unwrap_err(),
            "points",
        );
        named(
            nufft3(
                &points,
                &[Complex::new(bad, 0.0)],
                &targets,
                Sign::Plus,
                1e-9,
                &mut out,
                &mut scratch,
            )
            .unwrap_err(),
            "strengths",
        );
        named(
            nufft3(
                &points,
                &strengths,
                &[[bad]],
                Sign::Plus,
                1e-9,
                &mut out,
                &mut scratch,
            )
            .unwrap_err(),
            "targets",
        );
    }
    for eps in [0.0, -1.0, 0.2, 1e-13, f64::NAN, f64::INFINITY] {
        named(
            nufft3(
                &points,
                &strengths,
                &targets,
                Sign::Plus,
                eps,
                &mut out,
                &mut scratch,
            )
            .unwrap_err(),
            "eps",
        );
    }
    named(
        nufft3_scratch_len(&[[0.0; 0]], &[[0.0; 0]], 1e-9).unwrap_err(),
        "points",
    );
    named(
        nufft3_scratch_len(&[[0.0; 4]], &[[0.0; 4]], 1e-9).unwrap_err(),
        "points",
    );
    named(
        nufft3_scratch_len(&[[-1e12], [1e12]], &[[-1e12], [1e12]], 1e-9).unwrap_err(),
        "targets",
    );
    named(
        nufft3_scratch_len(&[[-100.0; 3], [100.0; 3]], &[[-100.0; 3], [100.0; 3]], 1e-9)
            .unwrap_err(),
        "targets",
    );
    named(
        nufft3_scratch_len(&[[f64::MAX]], &[[f64::MAX]], 1e-9).unwrap_err(),
        "targets",
    );
    assert_eq!(out, [sentinel]);
}

#[test]
fn std_dev_errors_leave_both_outputs_unchanged() {
    let points = [[0.3_f64]];
    let strengths = [Complex::new(1.0, 2.0)];
    let mut scratch = vec![Complex::ZERO; nufft3_scratch_len(&points, &points, 1e-9).unwrap()];
    let mut out = [Complex::new(3.0, 4.0)];
    let mut variance = [ComplexVariance {
        re: 5.0,
        im: 6.0,
        covariance: 7.0,
    }];
    let original = variance;
    for bad in [-0.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for std_dev in [
            GridStdDev {
                strengths: &[Complex::new(bad, 0.0)],
                points: &[[0.0]],
            },
            GridStdDev {
                strengths: &[Complex::new(0.0, bad)],
                points: &[[0.0]],
            },
            GridStdDev {
                strengths: &[Complex::ZERO],
                points: &[[bad]],
            },
        ] {
            named(
                nufft3_u(
                    &points,
                    &strengths,
                    &points,
                    std_dev,
                    Sign::Plus,
                    1e-9,
                    (&mut out, &mut variance),
                    &mut scratch,
                )
                .unwrap_err(),
                "std_dev",
            );
        }
    }
    for std_dev in [
        GridStdDev {
            strengths: &[],
            points: &[[0.0]],
        },
        GridStdDev {
            strengths: &[Complex::ZERO; 2],
            points: &[[0.0]],
        },
        GridStdDev {
            strengths: &[Complex::ZERO],
            points: &[],
        },
        GridStdDev {
            strengths: &[Complex::ZERO],
            points: &[[0.0]; 2],
        },
    ] {
        named(
            nufft3_u(
                &points,
                &strengths,
                &points,
                std_dev,
                Sign::Plus,
                1e-9,
                (&mut out, &mut variance),
                &mut scratch,
            )
            .unwrap_err(),
            "std_dev",
        );
    }
    let std_dev = GridStdDev {
        strengths: &[Complex::ZERO],
        points: &[[0.0]],
    };
    named(
        nufft3_u(
            &points,
            &strengths,
            &points,
            std_dev,
            Sign::Plus,
            1e-9,
            (&mut out, &mut []),
            &mut scratch,
        )
        .unwrap_err(),
        "variance",
    );
    assert_eq!(out, [Complex::new(3.0, 4.0)]);
    assert_eq!(variance, original);
}

#[test]
fn empty_repeated_and_degenerate_ranges() {
    for (points, targets) in [
        (vec![], vec![[0.0]]),
        (vec![[0.0]], vec![]),
        (vec![], vec![]),
        (vec![[7.0]; 67], vec![[3.0]; 65]),
        (vec![[1e-200]; 67], vec![[1e-200]; 65]),
    ] {
        let strengths = vec![Complex::new(0.2_f64, -0.1); points.len()];
        let mut out = vec![Complex::ZERO; targets.len()];
        let mut scratch =
            vec![Complex::ZERO; nufft3_scratch_len(&points, &targets, 1e-12).unwrap()];
        nufft3(
            &points,
            &strengths,
            &targets,
            Sign::Plus,
            1e-12,
            &mut out,
            &mut scratch,
        )
        .unwrap();
        for (a, b) in out
            .iter()
            .zip(direct(&points, &strengths, &targets, Sign::Plus))
        {
            assert!((a.re - b.re).hypot(a.im - b.im) < 1e-10);
        }
    }
    let small = nufft3_scratch_len(&[[-0.1], [0.1]], &[[-0.1], [0.1]], 1e-9).unwrap();
    let large = nufft3_scratch_len(&[[-10.0], [10.0]], &[[-10.0], [10.0]], 1e-9).unwrap();
    assert!(large > small);
}

#[test]
fn position_uncertainty_monte_carlo_fixed_seed() {
    let points = [[0.3, -0.4], [-0.8, 0.1]];
    let targets = [[0.7, -1.2]];
    let strengths = [Complex::new(0.8, -0.2), Complex::new(-0.3, 0.6)];
    let std_dev = GridStdDev {
        strengths: &[Complex::ZERO],
        points: &[[0.0001, 0.0002]],
    };
    let mut scratch = vec![Complex::ZERO; nufft3_scratch_len(&points, &targets, 1e-12).unwrap()];
    let mut out = [Complex::ZERO];
    let mut variance = [ComplexVariance::ZERO];
    nufft3_u(
        &points,
        &strengths,
        &targets,
        std_dev,
        Sign::Minus,
        1e-12,
        (&mut out, &mut variance),
        &mut scratch,
    )
    .unwrap();
    let mut seed = 881;
    let mut mean = Complex::ZERO;
    let mut observed: ComplexVariance<f64> = ComplexVariance::ZERO;
    let samples = 40_000;
    for _ in 0..samples {
        // Uniform perturbations have unit variance after scaling by sqrt(3).
        let moved: Vec<[f64; 2]> = points
            .iter()
            .map(|p| {
                core::array::from_fn(|a| {
                    p[a] + 3.0_f64.sqrt() * random(&mut seed) * std_dev.points[0][a]
                })
            })
            .collect();
        let delta = direct(&moved, &strengths, &targets, Sign::Minus)[0] - out[0];
        mean = mean + delta;
        observed.re += delta.re * delta.re;
        observed.im += delta.im * delta.im;
        observed.covariance += delta.re * delta.im;
    }
    let n = f64::from(samples);
    observed.re = observed.re / n - (mean.re / n).powi(2);
    observed.im = observed.im / n - (mean.im / n).powi(2);
    observed.covariance = observed.covariance / n - mean.re * mean.im / (n * n);
    for (a, b) in [
        (observed.re, variance[0].re),
        (observed.im, variance[0].im),
        (observed.covariance, variance[0].covariance),
    ] {
        assert!((a - b).abs() <= 0.04 * b.abs());
    }
}
