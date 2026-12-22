//! Tests for the grid transforms.
#[cfg(test)]
mod common;

use ricemath_nufft::{
    Complex, ComplexVariance, Error, Float, GridStdDev, Sign, nufft_grid_scratch_len, nufft1_2d,
    nufft1_2d_u, nufft1_3d, nufft1_3d_u, nufft2_2d, nufft2_2d_u, nufft2_3d, nufft2_3d_u,
};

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

#[cfg(test)]
fn run1<T: Float, const D: usize>(
    points: &[[T; D]],
    values: &[Complex<T>],
    shape: [usize; D],
    sign: Sign,
    eps: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) {
    if D == 2 {
        let points: Vec<_> = points.iter().map(|p| [p[0], p[1]]).collect();
        nufft1_2d(
            &points,
            values,
            [shape[0], shape[1]],
            sign,
            eps,
            out,
            scratch,
        )
        .unwrap();
    } else {
        let points: Vec<_> = points.iter().map(|p| [p[0], p[1], p[2]]).collect();
        nufft1_3d(
            &points,
            values,
            [shape[0], shape[1], shape[2]],
            sign,
            eps,
            out,
            scratch,
        )
        .unwrap();
    }
}

#[cfg(test)]
fn run2<T: Float, const D: usize>(
    points: &[[T; D]],
    values: &[Complex<T>],
    shape: [usize; D],
    sign: Sign,
    eps: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) {
    if D == 2 {
        let points: Vec<_> = points.iter().map(|p| [p[0], p[1]]).collect();
        nufft2_2d(
            &points,
            values,
            [shape[0], shape[1]],
            sign,
            eps,
            out,
            scratch,
        )
        .unwrap();
    } else {
        let points: Vec<_> = points.iter().map(|p| [p[0], p[1], p[2]]).collect();
        nufft2_3d(
            &points,
            values,
            [shape[0], shape[1], shape[2]],
            sign,
            eps,
            out,
            scratch,
        )
        .unwrap();
    }
}

#[cfg(test)]
fn reals<T: Float>(text: &str) -> Vec<T> {
    common::list::<f64>(text)
        .into_iter()
        .map(T::from_f64)
        .collect()
}

#[cfg(test)]
fn complexes<T: Float>(text: &str) -> Vec<Complex<T>> {
    reals::<T>(text)
        .chunks_exact(2)
        .map(|p| Complex::new(p[0], p[1]))
        .collect()
}

#[cfg(test)]
fn replay<T: Float, const D: usize>(shape: [usize; D], eps: T) {
    for kind in [1, 2] {
        for row in common::rows(&format!("type{kind}_{D}d")) {
            assert_eq!(row.error, "");
            assert_eq!(common::list::<usize>(row.args[1]), shape);
            let sign = if row.args[0] == "1" {
                Sign::Plus
            } else {
                Sign::Minus
            };
            let flat = reals::<T>(row.args[2]);
            let points: Vec<[T; D]> = flat
                .chunks_exact(D)
                .map(|p| core::array::from_fn(|a| p[a]))
                .collect();
            let values = complexes(row.args[3]);
            let mut out = vec![
                Complex::ZERO;
                if kind == 1 {
                    shape.iter().product()
                } else {
                    points.len()
                }
            ];
            let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len(shape, eps).unwrap()];
            if kind == 1 {
                run1(&points, &values, shape, sign, eps, &mut out, &mut scratch);
            } else {
                run2(&points, &values, shape, sign, eps, &mut out, &mut scratch);
            }
            let expected = common::list::<f64>(row.value);
            assert_eq!(expected.len(), 2 * out.len());
            let limit = 10.0 * eps.to_f64() * row.scale.parse::<f64>().unwrap();
            for (a, b) in out.iter().flat_map(|v| [v.re, v.im]).zip(expected) {
                assert!(
                    (a.to_f64() - b).abs() <= limit,
                    "{kind} {D}: {} {b} limit {limit}",
                    a.to_f64()
                );
            }
        }
    }
}

#[test]
fn fixtures_f64_and_f32() {
    replay([3, 4], 1e-12_f64);
    replay([2, 3, 4], 1e-12_f64);
    replay([3, 4], 1e-5_f32);
    replay([2, 3, 4], 1e-5_f32);
}

#[cfg(test)]
fn random(seed: &mut u32) -> f64 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    f64::from(*seed) / f64::from(u32::MAX) * 2.0 - 1.0
}

#[cfg(test)]
fn frequencies<const D: usize>(mut i: usize, shape: [usize; D]) -> [f64; D] {
    let mut k = [0.0; D];
    for a in (0..D).rev() {
        k[a] = f64::from(u32::try_from(i % shape[a]).unwrap())
            - f64::from(u32::try_from(shape[a] / 2).unwrap());
        i /= shape[a];
    }
    k
}

#[cfg(test)]
fn unit<T: Float, const D: usize>(p: &[T; D], k: [f64; D], sign: Sign) -> Complex<T> {
    let phase: f64 = p
        .iter()
        .zip(k)
        .map(|(p, k)| (p.to_f64() % core::f64::consts::TAU) * k)
        .sum();
    let (s, c) = phase.sin_cos();
    Complex::new(
        T::from_f64(c),
        T::from_f64(if sign == Sign::Plus { s } else { -s }),
    )
}

#[cfg(test)]
fn direct<T: Float, const D: usize>(
    points: &[[T; D]],
    values: &[Complex<T>],
    shape: [usize; D],
    sign: Sign,
    kind: usize,
) -> Vec<Complex<T>> {
    if kind == 1 {
        (0..shape.iter().product())
            .map(|i| {
                points.iter().zip(values).fold(Complex::ZERO, |s, (p, &v)| {
                    s + v * unit(p, frequencies(i, shape), sign)
                })
            })
            .collect()
    } else {
        points
            .iter()
            .map(|p| {
                values.iter().enumerate().fold(Complex::ZERO, |s, (i, &v)| {
                    s + v * unit(p, frequencies(i, shape), sign)
                })
            })
            .collect()
    }
}

#[cfg(test)]
fn compare<T: Float>(a: &[Complex<T>], b: &[Complex<T>], eps: T, values: &[Complex<T>]) {
    let scale: f64 = values
        .iter()
        .map(|v| v.re.to_f64().hypot(v.im.to_f64()))
        .sum();
    let error: f64 = a
        .iter()
        .zip(b)
        .map(|(a, b)| {
            (a.re.to_f64() - b.re.to_f64()).powi(2) + (a.im.to_f64() - b.im.to_f64()).powi(2)
        })
        .sum();
    let norm: f64 = b
        .iter()
        .map(|v| v.re.to_f64().powi(2) + v.im.to_f64().powi(2))
        .sum();
    assert!(error.sqrt() <= 10.0 * eps.to_f64() * norm.sqrt().max(1.0));
    for (a, b) in a.iter().zip(b) {
        assert!(
            (a.re.to_f64() - b.re.to_f64()).hypot(a.im.to_f64() - b.im.to_f64())
                <= 10.0 * eps.to_f64() * scale.max(1.0)
        );
    }
}

#[cfg(test)]
fn properties<T: Float, const D: usize>(shape: [usize; D], powers: core::ops::RangeInclusive<i32>) {
    let mut seed = 711;
    let points: Vec<[T; D]> = (0..7)
        .map(|_| core::array::from_fn(|_| T::from_f64(50.0 * random(&mut seed))))
        .collect();
    for power in powers {
        let eps = T::from_f64(10.0_f64.powi(-power));
        for sign in [Sign::Minus, Sign::Plus] {
            for kind in [1, 2] {
                let count = if kind == 1 {
                    points.len()
                } else {
                    shape.iter().product()
                };
                let values: Vec<_> = (0..count)
                    .map(|_| {
                        Complex::new(
                            T::from_f64(random(&mut seed)),
                            T::from_f64(random(&mut seed)),
                        )
                    })
                    .collect();
                let expected = direct(&points, &values, shape, sign, kind);
                let mut out = expected.clone();
                let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len(shape, eps).unwrap()];
                if kind == 1 {
                    run1(&points, &values, shape, sign, eps, &mut out, &mut scratch);
                } else {
                    run2(&points, &values, shape, sign, eps, &mut out, &mut scratch);
                }
                compare(&out, &expected, eps, &values);
            }
        }
    }
}

#[test]
fn random_shapes_all_eps_f64() {
    properties::<f64, 2>([5, 7], 1..=12);
    properties::<f64, 3>([1, 5, 2], 1..=12);
}
#[test]
fn random_shapes_all_eps_f32() {
    properties::<f32, 2>([7, 2], 1..=5);
    properties::<f32, 3>([3, 1, 5], 1..=5);
}

#[cfg(test)]
fn run1u<T: Float, const D: usize>(
    points: &[[T; D]],
    values: &[Complex<T>],
    shape: [usize; D],
    std_dev: GridStdDev<'_, T, D>,
    sign: Sign,
    eps: T,
    buffers: &mut (&mut [Complex<T>], &mut [ComplexVariance<T>]),
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    if D == 2 {
        let points: Vec<_> = points.iter().map(|p| [p[0], p[1]]).collect();
        let moved: Vec<_> = std_dev.points.iter().map(|p| [p[0], p[1]]).collect();
        nufft1_2d_u(
            &points,
            values,
            [shape[0], shape[1]],
            GridStdDev {
                strengths: std_dev.strengths,
                points: &moved,
            },
            sign,
            eps,
            buffers.0,
            buffers.1,
            scratch,
        )
    } else {
        let points: Vec<_> = points.iter().map(|p| [p[0], p[1], p[2]]).collect();
        let moved: Vec<_> = std_dev.points.iter().map(|p| [p[0], p[1], p[2]]).collect();
        nufft1_3d_u(
            &points,
            values,
            [shape[0], shape[1], shape[2]],
            GridStdDev {
                strengths: std_dev.strengths,
                points: &moved,
            },
            sign,
            eps,
            buffers.0,
            buffers.1,
            scratch,
        )
    }
}

#[cfg(test)]
fn run2u<T: Float, const D: usize>(
    points: &[[T; D]],
    values: &[Complex<T>],
    shape: [usize; D],
    std_dev: GridStdDev<'_, T, D>,
    sign: Sign,
    eps: T,
    buffers: &mut (&mut [Complex<T>], &mut [ComplexVariance<T>]),
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    if D == 2 {
        let points: Vec<_> = points.iter().map(|p| [p[0], p[1]]).collect();
        let moved: Vec<_> = std_dev.points.iter().map(|p| [p[0], p[1]]).collect();
        nufft2_2d_u(
            &points,
            values,
            [shape[0], shape[1]],
            GridStdDev {
                strengths: std_dev.strengths,
                points: &moved,
            },
            sign,
            eps,
            buffers.0,
            buffers.1,
            scratch,
        )
    } else {
        let points: Vec<_> = points.iter().map(|p| [p[0], p[1], p[2]]).collect();
        let moved: Vec<_> = std_dev.points.iter().map(|p| [p[0], p[1], p[2]]).collect();
        nufft2_3d_u(
            &points,
            values,
            [shape[0], shape[1], shape[2]],
            GridStdDev {
                strengths: std_dev.strengths,
                points: &moved,
            },
            sign,
            eps,
            buffers.0,
            buffers.1,
            scratch,
        )
    }
}

#[cfg(test)]
fn covariance_add(v: &mut ComplexVariance<f64>, d: Complex<f64>) {
    v.re += d.re * d.re;
    v.im += d.im * d.im;
    v.covariance += d.re * d.im;
}

#[cfg(test)]
fn direct_variance<const D: usize>(
    points: &[[f64; D]],
    values: &[Complex<f64>],
    shape: [usize; D],
    std_dev: GridStdDev<'_, f64, D>,
    sign: Sign,
    kind: usize,
) -> Vec<ComplexVariance<f64>> {
    let broadcast = |j: usize| std_dev.strengths[if std_dev.strengths.len() == 1 { 0 } else { j }];
    let moved = |j: usize| std_dev.points[if std_dev.points.len() == 1 { 0 } else { j }];
    let mut result = vec![
        ComplexVariance::ZERO;
        if kind == 1 {
            shape.iter().product()
        } else {
            points.len()
        }
    ];
    for (i, v) in result.iter_mut().enumerate() {
        let samples = if kind == 1 {
            points.len()
        } else {
            values.len()
        };
        let mut derivative = [Complex::ZERO; D];
        for j in 0..samples {
            let (p, k) = if kind == 1 {
                (points[j], frequencies(i, shape))
            } else {
                (points[i], frequencies(j, shape))
            };
            let w = unit(&p, k, sign);
            let e = broadcast(j);
            covariance_add(v, w * Complex::new(e.re, 0.0));
            covariance_add(v, w * Complex::new(0.0, e.im));
            let term = values[j] * w;
            for a in 0..D {
                let d = Complex::new(-k[a] * term.im, k[a] * term.re);
                if kind == 1 {
                    covariance_add(v, d * Complex::new(moved(j)[a], 0.0));
                } else {
                    derivative[a] = derivative[a] + d;
                }
            }
        }
        if kind == 2 {
            for (&d, p) in derivative.iter().zip(moved(i)) {
                covariance_add(v, d * Complex::new(p, 0.0));
            }
        }
    }
    result
}

#[cfg(test)]
fn expected_variance<T: Float, const D: usize>(
    points: &[[T; D]],
    values: &[Complex<T>],
    shape: [usize; D],
    sd: GridStdDev<'_, T, D>,
    sign: Sign,
    kind: usize,
) -> Vec<ComplexVariance<f64>> {
    let p64: Vec<[f64; D]> = points
        .iter()
        .map(|p| core::array::from_fn(|a| p[a].to_f64()))
        .collect();
    let v64: Vec<_> = values
        .iter()
        .map(|v| Complex::new(v.re.to_f64(), v.im.to_f64()))
        .collect();
    let e64: Vec<_> = sd
        .strengths
        .iter()
        .map(|v| Complex::new(v.re.to_f64(), v.im.to_f64()))
        .collect();
    let m64: Vec<[f64; D]> = sd
        .points
        .iter()
        .map(|p| core::array::from_fn(|a| p[a].to_f64()))
        .collect();
    direct_variance(
        &p64,
        &v64,
        shape,
        GridStdDev {
            strengths: &e64,
            points: &m64,
        },
        sign,
        kind,
    )
}

#[cfg(test)]
fn check_uncertainty<T: Float, const D: usize>(
    points: &[[T; D]],
    values: &[Complex<T>],
    shape: [usize; D],
    sd: GridStdDev<'_, T, D>,
    eps: T,
    kind: usize,
) {
    let n = if kind == 1 {
        shape.iter().product()
    } else {
        points.len()
    };
    let mut plain = vec![Complex::ZERO; n];
    let mut out = plain.clone();
    let mut variance = vec![ComplexVariance::ZERO; n];
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len(shape, eps).unwrap()];
    let transform = if kind == 1 {
        run1::<T, D>
    } else {
        run2::<T, D>
    };
    let uncertain = if kind == 1 {
        run1u::<T, D>
    } else {
        run2u::<T, D>
    };
    for sign in [Sign::Minus, Sign::Plus] {
        transform(points, values, shape, sign, eps, &mut plain, &mut scratch);
        uncertain(
            points,
            values,
            shape,
            sd,
            sign,
            eps,
            &mut (&mut out, &mut variance),
            &mut scratch,
        )
        .unwrap();
        for (a, b) in plain.iter().zip(&out) {
            assert_eq!(a.re.to_f64().to_bits(), b.re.to_f64().to_bits());
            assert_eq!(a.im.to_f64().to_bits(), b.im.to_f64().to_bits());
        }
        let expected = expected_variance(points, values, shape, sd, sign, kind);
        for (a, b) in variance.iter().zip(expected) {
            for (a, b) in [a.re, a.im, a.covariance]
                .into_iter()
                .zip([b.re, b.im, b.covariance])
            {
                assert!(
                    (a.to_f64() - b).abs() < 10.0 * eps.to_f64() * b.abs().max(1.0),
                    "{} {b}",
                    a.to_f64()
                );
            }
        }
    }
    let zero_c = [Complex::ZERO];
    let zero_p = [[T::ZERO; D]];
    let zero = GridStdDev {
        strengths: &zero_c,
        points: &zero_p,
    };
    uncertain(
        points,
        values,
        shape,
        zero,
        Sign::Plus,
        eps,
        &mut (&mut out, &mut variance),
        &mut scratch,
    )
    .unwrap();
    for v in &variance {
        assert_eq!(v.re.to_f64().to_bits(), 0);
        assert_eq!(v.im.to_f64().to_bits(), 0);
        assert!(v.covariance.to_f64().abs() < f64::EPSILON);
    }
}

#[cfg(test)]
fn uncertainty<T: Float, const D: usize>(shape: [usize; D], eps: T) {
    let points: Vec<[T; D]> = (0..3)
        .map(|j| {
            core::array::from_fn(|a| {
                T::from_f64(f64::from(j) * 0.3 + f64::from(u32::try_from(a).unwrap()) * 0.4)
            })
        })
        .collect();
    for kind in [1, 2] {
        let samples = if kind == 1 {
            points.len()
        } else {
            shape.iter().product()
        };
        let values: Vec<_> = (0..samples)
            .map(|j| {
                Complex::new(
                    T::from_f64(0.2 + f64::from(u32::try_from(j).unwrap()) * 0.1),
                    T::from_f64(-0.3),
                )
            })
            .collect();
        let errors: Vec<_> = (0..samples)
            .map(|j| {
                Complex::new(
                    T::from_f64(0.1 + f64::from(u32::try_from(j).unwrap()) * 0.01),
                    T::from_f64(0.2),
                )
            })
            .collect();
        let moved: Vec<[T; D]> = (0..points.len())
            .map(|j| {
                core::array::from_fn(|a| {
                    T::from_f64(0.001 * f64::from(u32::try_from(j + a + 1).unwrap()))
                })
            })
            .collect();
        check_uncertainty(
            &points,
            &values,
            shape,
            GridStdDev {
                strengths: &errors,
                points: &moved,
            },
            eps,
            kind,
        );
    }
}

#[test]
fn uncertainty_matches_squares_and_value_bits() {
    uncertainty([3, 2], 1e-12_f64);
    uncertainty([2, 1, 3], 1e-12_f64);
    uncertainty([3, 2], 1e-5_f32);
    uncertainty([2, 1, 3], 1e-5_f32);
}

#[cfg(test)]
fn monte_carlo<const D: usize>(shape: [usize; D], kind: usize) {
    let points: Vec<[f64; D]> = (0..2)
        .map(|j| {
            core::array::from_fn(|a| {
                f64::from(j) * 0.7 + f64::from(u32::try_from(a).unwrap()) * 0.2
            })
        })
        .collect();
    let values = vec![Complex::new(0.7, -0.4); if kind == 1 { 2 } else { shape.iter().product() }];
    let moved = [core::array::from_fn(|a| {
        0.0001 * f64::from(u32::try_from(a + 1).unwrap())
    })];
    let std_dev = GridStdDev {
        strengths: &[Complex::ZERO],
        points: &moved,
    };
    let baseline = direct(&points, &values, shape, Sign::Plus, kind);
    let mut out = baseline.clone();
    let mut variance = vec![ComplexVariance::ZERO; out.len()];
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len(shape, 1e-12).unwrap()];
    if kind == 1 {
        run1u(
            &points,
            &values,
            shape,
            std_dev,
            Sign::Plus,
            1e-12,
            &mut (&mut out, &mut variance),
            &mut scratch,
        )
        .unwrap();
    } else {
        run2u(
            &points,
            &values,
            shape,
            std_dev,
            Sign::Plus,
            1e-12,
            &mut (&mut out, &mut variance),
            &mut scratch,
        )
        .unwrap();
    }
    let mut empirical = vec![ComplexVariance::ZERO; out.len()];
    let mut seed = 891;
    let trials = 12_000;
    for _ in 0..trials {
        let perturbed: Vec<[f64; D]> = points
            .iter()
            .map(|p| {
                core::array::from_fn(|a| p[a] + 3.0_f64.sqrt() * random(&mut seed) * moved[0][a])
            })
            .collect();
        for ((v, b), sum) in direct(&perturbed, &values, shape, Sign::Plus, kind)
            .into_iter()
            .zip(&baseline)
            .zip(&mut empirical)
        {
            covariance_add(sum, v - *b);
        }
    }
    for (got, want) in empirical.iter().zip(&variance) {
        let scale = (want.re + want.im).max(1e-20);
        for (a, b) in
            [got.re, got.im, got.covariance]
                .into_iter()
                .zip([want.re, want.im, want.covariance])
        {
            assert!((a / f64::from(trials) - b).abs() < 0.06 * scale);
        }
    }
}

#[test]
fn position_derivatives_match_fixed_seed_monte_carlo() {
    monte_carlo([3, 2], 1);
    monte_carlo([3, 2], 2);
    monte_carlo([2, 1, 3], 1);
    monte_carlo([2, 1, 3], 2);
}

#[cfg(test)]
fn error_named(result: Result<(), Error>, name: &str) {
    match result {
        Err(Error::Length { name: got, .. } | Error::InvalidInput { name: got, .. }) => {
            assert_eq!(got, name);
        }
        other => panic!("expected {name}, got {other:?}"),
    }
}

#[test]
fn nufft1_2d_rejects_invalid_inputs() {
    let shape = [1; 2];
    let points = [[0.1_f64; 2]];
    let values = [Complex::new(0.2, 0.3)];
    let mut out = [Complex::new(17.0, 18.0)];
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len(shape, 1e-6).unwrap()];
    macro_rules! call {
        ($p:expr,$v:expr,$sh:expr,$eps:expr,$out:expr,$scratch:expr) => {
            nufft1_2d($p, $v, $sh, Sign::Plus, $eps, $out, $scratch)
        };
    }
    error_named(
        call!(
            &[[f64::NAN; 2]],
            &values,
            shape,
            1e-6,
            &mut out,
            &mut scratch
        ),
        "points",
    );
    error_named(
        call!(&points, &[], shape, 1e-6, &mut out, &mut scratch),
        "strengths",
    );
    error_named(
        call!(&points, &values, [0; 2], 1e-6, &mut out, &mut scratch),
        "shape",
    );
    error_named(
        call!(&points, &values, shape, f64::NAN, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-15, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut [], &mut scratch),
        "out",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut out, &mut []),
        "scratch",
    );
    assert_eq!(out, [Complex::new(17.0, 18.0)]);
}

#[test]
fn nufft1_2d_u_rejects_invalid_inputs() {
    let shape = [1; 2];
    let points = [[0.1_f64; 2]];
    let values = [Complex::new(0.2, 0.3)];
    let mut out = [Complex::new(17.0, 18.0)];
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len(shape, 1e-6).unwrap()];
    let mut variance = [ComplexVariance {
        re: 19.0,
        im: 20.0,
        covariance: 21.0,
    }];
    let errors = [Complex::new(0.1, 0.2)];
    let moved = [[0.01; 2]];
    let std_dev = GridStdDev {
        strengths: &errors,
        points: &moved,
    };
    macro_rules! call {
        ($p:expr,$v:expr,$sh:expr,$eps:expr,$out:expr,$scratch:expr) => {
            nufft1_2d_u(
                $p,
                $v,
                $sh,
                std_dev,
                Sign::Plus,
                $eps,
                $out,
                &mut variance,
                $scratch,
            )
        };
    }
    error_named(
        call!(
            &[[f64::NAN; 2]],
            &values,
            shape,
            1e-6,
            &mut out,
            &mut scratch
        ),
        "points",
    );
    error_named(
        call!(&points, &[], shape, 1e-6, &mut out, &mut scratch),
        "strengths",
    );
    error_named(
        call!(&points, &values, [0; 2], 1e-6, &mut out, &mut scratch),
        "shape",
    );
    error_named(
        call!(&points, &values, shape, f64::NAN, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-15, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut [], &mut scratch),
        "out",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut out, &mut []),
        "scratch",
    );
    assert_eq!(out, [Complex::new(17.0, 18.0)]);
    assert_eq!(variance[0].re.to_bits(), 19.0_f64.to_bits());
}

#[test]
fn nufft2_2d_rejects_invalid_inputs() {
    let shape = [1; 2];
    let points = [[0.1_f64; 2]];
    let values = [Complex::new(0.2, 0.3)];
    let mut out = [Complex::new(17.0, 18.0)];
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len(shape, 1e-6).unwrap()];
    macro_rules! call {
        ($p:expr,$v:expr,$sh:expr,$eps:expr,$out:expr,$scratch:expr) => {
            nufft2_2d($p, $v, $sh, Sign::Plus, $eps, $out, $scratch)
        };
    }
    error_named(
        call!(
            &[[f64::NAN; 2]],
            &values,
            shape,
            1e-6,
            &mut out,
            &mut scratch
        ),
        "points",
    );
    error_named(
        call!(&points, &[], shape, 1e-6, &mut out, &mut scratch),
        "modes",
    );
    error_named(
        call!(&points, &values, [0; 2], 1e-6, &mut out, &mut scratch),
        "shape",
    );
    error_named(
        call!(&points, &values, shape, f64::NAN, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-15, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut [], &mut scratch),
        "out",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut out, &mut []),
        "scratch",
    );
    assert_eq!(out, [Complex::new(17.0, 18.0)]);
}

#[test]
fn nufft2_2d_u_rejects_invalid_inputs() {
    let shape = [1; 2];
    let points = [[0.1_f64; 2]];
    let values = [Complex::new(0.2, 0.3)];
    let mut out = [Complex::new(17.0, 18.0)];
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len(shape, 1e-6).unwrap()];
    let mut variance = [ComplexVariance {
        re: 19.0,
        im: 20.0,
        covariance: 21.0,
    }];
    let errors = [Complex::new(0.1, 0.2)];
    let moved = [[0.01; 2]];
    let std_dev = GridStdDev {
        strengths: &errors,
        points: &moved,
    };
    macro_rules! call {
        ($p:expr,$v:expr,$sh:expr,$eps:expr,$out:expr,$scratch:expr) => {
            nufft2_2d_u(
                $p,
                $v,
                $sh,
                std_dev,
                Sign::Plus,
                $eps,
                $out,
                &mut variance,
                $scratch,
            )
        };
    }
    error_named(
        call!(
            &[[f64::NAN; 2]],
            &values,
            shape,
            1e-6,
            &mut out,
            &mut scratch
        ),
        "points",
    );
    error_named(
        call!(&points, &[], shape, 1e-6, &mut out, &mut scratch),
        "modes",
    );
    error_named(
        call!(&points, &values, [0; 2], 1e-6, &mut out, &mut scratch),
        "shape",
    );
    error_named(
        call!(&points, &values, shape, f64::NAN, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-15, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut [], &mut scratch),
        "out",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut out, &mut []),
        "scratch",
    );
    assert_eq!(out, [Complex::new(17.0, 18.0)]);
    assert_eq!(variance[0].re.to_bits(), 19.0_f64.to_bits());
}

#[test]
fn nufft1_2d_u_rejects_invalid_uncertainties() {
    let mut out = [Complex::new(17.0, 18.0)];
    let mut variance = [ComplexVariance::ZERO];
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len([1; 2], 1e-6).unwrap()];
    macro_rules! call {
        ($s:expr,$p:expr,$var:expr) => {
            nufft1_2d_u(
                &[[0.1; 2]],
                &[Complex::new(0.2, 0.3)],
                [1; 2],
                GridStdDev {
                    strengths: $s,
                    points: $p,
                },
                Sign::Plus,
                1e-6,
                &mut out,
                $var,
                &mut scratch,
            )
        };
    }
    error_named(call!(&[], &[[0.0; 2]], &mut variance), "std_dev");
    error_named(call!(&[Complex::ZERO], &[], &mut variance), "std_dev");
    error_named(
        call!(&[Complex::ZERO; 2], &[[0.0; 2]], &mut variance),
        "std_dev",
    );
    error_named(
        call!(&[Complex::ZERO], &[[0.0; 2]; 2], &mut variance),
        "std_dev",
    );
    error_named(call!(&[Complex::ZERO], &[[0.0; 2]], &mut []), "variance");
    for bad in [-0.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        error_named(
            call!(&[Complex::new(bad, 0.0)], &[[0.0; 2]], &mut variance),
            "std_dev",
        );
        error_named(
            call!(&[Complex::new(0.0, bad)], &[[0.0; 2]], &mut variance),
            "std_dev",
        );
        for axis in 0..2 {
            let mut moved = [[0.0; 2]];
            moved[0][axis] = bad;
            error_named(call!(&[Complex::ZERO], &moved, &mut variance), "std_dev");
        }
    }
    assert_eq!(out, [Complex::new(17.0, 18.0)]);
}

#[test]
fn nufft2_2d_u_rejects_invalid_uncertainties() {
    let mut out = [Complex::new(17.0, 18.0)];
    let mut variance = [ComplexVariance::ZERO];
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len([1; 2], 1e-6).unwrap()];
    macro_rules! call {
        ($s:expr,$p:expr,$var:expr) => {
            nufft2_2d_u(
                &[[0.1; 2]],
                &[Complex::new(0.2, 0.3)],
                [1; 2],
                GridStdDev {
                    strengths: $s,
                    points: $p,
                },
                Sign::Plus,
                1e-6,
                &mut out,
                $var,
                &mut scratch,
            )
        };
    }
    error_named(call!(&[], &[[0.0; 2]], &mut variance), "std_dev");
    error_named(call!(&[Complex::ZERO], &[], &mut variance), "std_dev");
    error_named(
        call!(&[Complex::ZERO; 2], &[[0.0; 2]], &mut variance),
        "std_dev",
    );
    error_named(
        call!(&[Complex::ZERO], &[[0.0; 2]; 2], &mut variance),
        "std_dev",
    );
    error_named(call!(&[Complex::ZERO], &[[0.0; 2]], &mut []), "variance");
    for bad in [-0.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        error_named(
            call!(&[Complex::new(bad, 0.0)], &[[0.0; 2]], &mut variance),
            "std_dev",
        );
        error_named(
            call!(&[Complex::new(0.0, bad)], &[[0.0; 2]], &mut variance),
            "std_dev",
        );
        for axis in 0..2 {
            let mut moved = [[0.0; 2]];
            moved[0][axis] = bad;
            error_named(call!(&[Complex::ZERO], &moved, &mut variance), "std_dev");
        }
    }
    assert_eq!(out, [Complex::new(17.0, 18.0)]);
}

#[test]
fn nufft1_3d_rejects_invalid_inputs() {
    let shape = [1; 3];
    let points = [[0.1_f64; 3]];
    let values = [Complex::new(0.2, 0.3)];
    let mut out = [Complex::new(17.0, 18.0)];
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len(shape, 1e-6).unwrap()];
    macro_rules! call {
        ($p:expr,$v:expr,$sh:expr,$eps:expr,$out:expr,$scratch:expr) => {
            nufft1_3d($p, $v, $sh, Sign::Plus, $eps, $out, $scratch)
        };
    }
    error_named(
        call!(
            &[[f64::NAN; 3]],
            &values,
            shape,
            1e-6,
            &mut out,
            &mut scratch
        ),
        "points",
    );
    error_named(
        call!(&points, &[], shape, 1e-6, &mut out, &mut scratch),
        "strengths",
    );
    error_named(
        call!(&points, &values, [0; 3], 1e-6, &mut out, &mut scratch),
        "shape",
    );
    error_named(
        call!(&points, &values, shape, f64::NAN, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-15, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut [], &mut scratch),
        "out",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut out, &mut []),
        "scratch",
    );
    assert_eq!(out, [Complex::new(17.0, 18.0)]);
}

#[test]
fn nufft1_3d_u_rejects_invalid_inputs() {
    let shape = [1; 3];
    let points = [[0.1_f64; 3]];
    let values = [Complex::new(0.2, 0.3)];
    let mut out = [Complex::new(17.0, 18.0)];
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len(shape, 1e-6).unwrap()];
    let mut variance = [ComplexVariance {
        re: 19.0,
        im: 20.0,
        covariance: 21.0,
    }];
    let errors = [Complex::new(0.1, 0.2)];
    let moved = [[0.01; 3]];
    let std_dev = GridStdDev {
        strengths: &errors,
        points: &moved,
    };
    macro_rules! call {
        ($p:expr,$v:expr,$sh:expr,$eps:expr,$out:expr,$scratch:expr) => {
            nufft1_3d_u(
                $p,
                $v,
                $sh,
                std_dev,
                Sign::Plus,
                $eps,
                $out,
                &mut variance,
                $scratch,
            )
        };
    }
    error_named(
        call!(
            &[[f64::NAN; 3]],
            &values,
            shape,
            1e-6,
            &mut out,
            &mut scratch
        ),
        "points",
    );
    error_named(
        call!(&points, &[], shape, 1e-6, &mut out, &mut scratch),
        "strengths",
    );
    error_named(
        call!(&points, &values, [0; 3], 1e-6, &mut out, &mut scratch),
        "shape",
    );
    error_named(
        call!(&points, &values, shape, f64::NAN, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-15, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut [], &mut scratch),
        "out",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut out, &mut []),
        "scratch",
    );
    assert_eq!(out, [Complex::new(17.0, 18.0)]);
    assert_eq!(variance[0].re.to_bits(), 19.0_f64.to_bits());
}

#[test]
fn nufft2_3d_rejects_invalid_inputs() {
    let shape = [1; 3];
    let points = [[0.1_f64; 3]];
    let values = [Complex::new(0.2, 0.3)];
    let mut out = [Complex::new(17.0, 18.0)];
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len(shape, 1e-6).unwrap()];
    macro_rules! call {
        ($p:expr,$v:expr,$sh:expr,$eps:expr,$out:expr,$scratch:expr) => {
            nufft2_3d($p, $v, $sh, Sign::Plus, $eps, $out, $scratch)
        };
    }
    error_named(
        call!(
            &[[f64::NAN; 3]],
            &values,
            shape,
            1e-6,
            &mut out,
            &mut scratch
        ),
        "points",
    );
    error_named(
        call!(&points, &[], shape, 1e-6, &mut out, &mut scratch),
        "modes",
    );
    error_named(
        call!(&points, &values, [0; 3], 1e-6, &mut out, &mut scratch),
        "shape",
    );
    error_named(
        call!(&points, &values, shape, f64::NAN, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-15, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut [], &mut scratch),
        "out",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut out, &mut []),
        "scratch",
    );
    assert_eq!(out, [Complex::new(17.0, 18.0)]);
}

#[test]
fn nufft2_3d_u_rejects_invalid_inputs() {
    let shape = [1; 3];
    let points = [[0.1_f64; 3]];
    let values = [Complex::new(0.2, 0.3)];
    let mut out = [Complex::new(17.0, 18.0)];
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len(shape, 1e-6).unwrap()];
    let mut variance = [ComplexVariance {
        re: 19.0,
        im: 20.0,
        covariance: 21.0,
    }];
    let errors = [Complex::new(0.1, 0.2)];
    let moved = [[0.01; 3]];
    let std_dev = GridStdDev {
        strengths: &errors,
        points: &moved,
    };
    macro_rules! call {
        ($p:expr,$v:expr,$sh:expr,$eps:expr,$out:expr,$scratch:expr) => {
            nufft2_3d_u(
                $p,
                $v,
                $sh,
                std_dev,
                Sign::Plus,
                $eps,
                $out,
                &mut variance,
                $scratch,
            )
        };
    }
    error_named(
        call!(
            &[[f64::NAN; 3]],
            &values,
            shape,
            1e-6,
            &mut out,
            &mut scratch
        ),
        "points",
    );
    error_named(
        call!(&points, &[], shape, 1e-6, &mut out, &mut scratch),
        "modes",
    );
    error_named(
        call!(&points, &values, [0; 3], 1e-6, &mut out, &mut scratch),
        "shape",
    );
    error_named(
        call!(&points, &values, shape, f64::NAN, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-15, &mut out, &mut scratch),
        "eps",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut [], &mut scratch),
        "out",
    );
    error_named(
        call!(&points, &values, shape, 1e-6, &mut out, &mut []),
        "scratch",
    );
    assert_eq!(out, [Complex::new(17.0, 18.0)]);
    assert_eq!(variance[0].re.to_bits(), 19.0_f64.to_bits());
}

#[test]
fn nufft1_3d_u_rejects_invalid_uncertainties() {
    let mut out = [Complex::new(17.0, 18.0)];
    let mut variance = [ComplexVariance::ZERO];
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len([1; 3], 1e-6).unwrap()];
    macro_rules! call {
        ($s:expr,$p:expr,$var:expr) => {
            nufft1_3d_u(
                &[[0.1; 3]],
                &[Complex::new(0.2, 0.3)],
                [1; 3],
                GridStdDev {
                    strengths: $s,
                    points: $p,
                },
                Sign::Plus,
                1e-6,
                &mut out,
                $var,
                &mut scratch,
            )
        };
    }
    error_named(call!(&[], &[[0.0; 3]], &mut variance), "std_dev");
    error_named(call!(&[Complex::ZERO], &[], &mut variance), "std_dev");
    error_named(
        call!(&[Complex::ZERO; 2], &[[0.0; 3]], &mut variance),
        "std_dev",
    );
    error_named(
        call!(&[Complex::ZERO], &[[0.0; 3]; 2], &mut variance),
        "std_dev",
    );
    error_named(call!(&[Complex::ZERO], &[[0.0; 3]], &mut []), "variance");
    for bad in [-0.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        error_named(
            call!(&[Complex::new(bad, 0.0)], &[[0.0; 3]], &mut variance),
            "std_dev",
        );
        error_named(
            call!(&[Complex::new(0.0, bad)], &[[0.0; 3]], &mut variance),
            "std_dev",
        );
        for axis in 0..3 {
            let mut moved = [[0.0; 3]];
            moved[0][axis] = bad;
            error_named(call!(&[Complex::ZERO], &moved, &mut variance), "std_dev");
        }
    }
    assert_eq!(out, [Complex::new(17.0, 18.0)]);
}

#[test]
fn nufft2_3d_u_rejects_invalid_uncertainties() {
    let mut out = [Complex::new(17.0, 18.0)];
    let mut variance = [ComplexVariance::ZERO];
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len([1; 3], 1e-6).unwrap()];
    macro_rules! call {
        ($s:expr,$p:expr,$var:expr) => {
            nufft2_3d_u(
                &[[0.1; 3]],
                &[Complex::new(0.2, 0.3)],
                [1; 3],
                GridStdDev {
                    strengths: $s,
                    points: $p,
                },
                Sign::Plus,
                1e-6,
                &mut out,
                $var,
                &mut scratch,
            )
        };
    }
    error_named(call!(&[], &[[0.0; 3]], &mut variance), "std_dev");
    error_named(call!(&[Complex::ZERO], &[], &mut variance), "std_dev");
    error_named(
        call!(&[Complex::ZERO; 2], &[[0.0; 3]], &mut variance),
        "std_dev",
    );
    error_named(
        call!(&[Complex::ZERO], &[[0.0; 3]; 2], &mut variance),
        "std_dev",
    );
    error_named(call!(&[Complex::ZERO], &[[0.0; 3]], &mut []), "variance");
    for bad in [-0.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        error_named(
            call!(&[Complex::new(bad, 0.0)], &[[0.0; 3]], &mut variance),
            "std_dev",
        );
        error_named(
            call!(&[Complex::new(0.0, bad)], &[[0.0; 3]], &mut variance),
            "std_dev",
        );
        for axis in 0..3 {
            let mut moved = [[0.0; 3]];
            moved[0][axis] = bad;
            error_named(call!(&[Complex::ZERO], &moved, &mut variance), "std_dev");
        }
    }
    assert_eq!(out, [Complex::new(17.0, 18.0)]);
}

#[test]
fn empty_points_and_large_finite_positions() {
    let mut scratch = vec![Complex::ZERO; nufft_grid_scratch_len([1, 1, 1], 1e-9).unwrap()];
    let mut out = [Complex::new(5.0_f64, 6.0)];
    let mut variance = [ComplexVariance::ZERO];
    nufft1_3d_u(
        &[],
        &[],
        [1, 1, 1],
        GridStdDev {
            strengths: &[],
            points: &[],
        },
        Sign::Minus,
        1e-9,
        &mut out,
        &mut variance,
        &mut scratch,
    )
    .unwrap();
    assert_eq!(out, [Complex::ZERO]);
    assert_eq!(variance, [ComplexVariance::ZERO]);
    nufft2_3d_u(
        &[],
        &[Complex::ZERO],
        [1, 1, 1],
        GridStdDev {
            strengths: &[Complex::ZERO],
            points: &[],
        },
        Sign::Plus,
        1e-9,
        &mut [],
        &mut [],
        &mut scratch,
    )
    .unwrap();
    nufft1_3d(
        &[[f64::MAX, -f64::MAX, 0.0]],
        &[Complex::new(2.0, 0.0)],
        [1, 1, 1],
        Sign::Plus,
        1e-9,
        &mut out,
        &mut scratch,
    )
    .unwrap();
    assert!((out[0].re - 2.0).abs() < 1e-8);
    assert!(matches!(
        nufft_grid_scratch_len([usize::MAX; 3], 1e-6_f64),
        Err(Error::Overflow { .. })
    ));
    assert!(matches!(
        nufft_grid_scratch_len([usize::MAX; 2], 1e-6_f64),
        Err(Error::Overflow { .. })
    ));
    assert!(nufft_grid_scratch_len([1], 1e-6_f64).is_err());
}

#[test]
fn larger_shapes_match_direct_sums() {
    properties::<f64, 2>([19, 23], 12..=12);
    properties::<f64, 3>([7, 9, 11], 12..=12);
    properties::<f32, 2>([19, 23], 5..=5);
    properties::<f32, 3>([7, 9, 11], 5..=5);
}
