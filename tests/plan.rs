//! Tests for plans, batches and the order of the modes.
#[cfg(test)]
mod common;

use ricemath_nufft::{
    BatchSetup, Complex, ComplexVariance, Error, Float, InputStdDev, Memory, ModeOrder, Plan1,
    Sign, nudft1_direct, nudft1_direct_u, nufft_scratch_len, nufft1_batch, nufft1_batch_u,
    nufft1_u, nufft2_batch, nufft2_batch_u,
};

#[cfg(test)]
fn real<T: Float>(text: &str) -> Vec<T> {
    common::list::<f64>(text)
        .into_iter()
        .map(T::from_f64)
        .collect()
}

#[cfg(test)]
fn complex<T: Float>(text: &str) -> Vec<Complex<T>> {
    real::<T>(text)
        .chunks_exact(2)
        .map(|p| Complex::new(p[0], p[1]))
        .collect()
}

/// A fixed pseudo-random number in [-1, 1).
#[cfg(test)]
fn next(state: &mut u64) -> f64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    f64::from(u32::try_from(*state >> 33).unwrap()) / 1_073_741_824.0 - 1.0
}

#[cfg(test)]
fn fft_of<T: Float>(rising: &[Complex<T>]) -> Vec<Complex<T>> {
    let n = rising.len();
    (0..n).map(|i| rising[(i + n / 2) % n]).collect()
}

#[cfg(test)]
fn replay<T: Float>(eps: T) {
    for r in common::rows("type1_1d") {
        let sign = if r.args[0] == "1" {
            Sign::Plus
        } else {
            Sign::Minus
        };
        let n: usize = r.args[1].parse().unwrap();
        let points = real::<T>(r.args[2]);
        let values = complex::<T>(r.args[3]);
        let expected = common::list::<f64>(r.value);
        let limit = 10.0 * eps.to_f64() * r.scale.parse::<f64>().unwrap();
        let mut rising = vec![Complex::ZERO; n];
        for mode_order in [ModeOrder::Rising, ModeOrder::Fft] {
            let mut order = vec![0; points.len()];
            let mut scratch = vec![Complex::ZERO; nufft_scratch_len(n, eps).unwrap()];
            let mut plan = Plan1::new(n, eps, sign, mode_order, &mut order, &mut scratch).unwrap();
            plan.set_points(&points).unwrap();
            let mut out = vec![Complex::ZERO; n];
            plan.execute1(&values, &mut out).unwrap();
            if mode_order == ModeOrder::Rising {
                rising.clone_from(&out);
            } else {
                assert_eq!(out, fft_of(&rising));
            }
            let got: Vec<f64> = out
                .iter()
                .flat_map(|v| [v.re.to_f64(), v.im.to_f64()])
                .collect();
            let got = if mode_order == ModeOrder::Fft {
                let c: Vec<f64> = got
                    .chunks(2)
                    .map(<[f64]>::to_vec)
                    .collect::<Vec<_>>()
                    .concat();
                let m = n / 2;
                let mut rot = c.clone();
                rot.rotate_right(2 * m);
                rot
            } else {
                got
            };
            assert_eq!(got.len(), expected.len());
            for (a, b) in got.iter().zip(&expected) {
                assert!((a - b).abs() <= limit, "{a} {b} limit {limit}");
            }
        }
    }
}

#[test]
fn fixtures_f64_and_f32() {
    replay(1e-12_f64);
    replay(1e-5_f32);
}

#[test]
fn property_sizes_batches_and_type2() {
    let mut state = 7_u64;
    for n in [1_usize, 2, 3, 7, 8, 15, 16, 33] {
        for m in [0_usize, 1, 5, 40] {
            let points: Vec<f64> = (0..m).map(|_| next(&mut state) * 9.0).collect();
            let count = 3;
            let strengths: Vec<Complex<f64>> = (0..m * count)
                .map(|_| Complex::new(next(&mut state), next(&mut state)))
                .collect();
            for mode_order in [ModeOrder::Rising, ModeOrder::Fft] {
                let mut out = vec![Complex::ZERO; n * count];
                nufft1_batch(
                    &points,
                    &strengths,
                    BatchSetup {
                        count: count,
                        sign: Sign::Minus,
                        eps: 1e-10,
                        mode_order: mode_order,
                    },
                    &mut out,
                    Memory {
                        order: &mut vec![0; m],
                        scratch: &mut vec![Complex::ZERO; nufft_scratch_len(n, 1e-10).unwrap()],
                    },
                )
                .unwrap();
                for k in 0..count {
                    let mut single = vec![Complex::ZERO; n];
                    nufft1_batch(
                        &points,
                        &strengths[k * m..(k + 1) * m],
                        BatchSetup {
                            count: 1,
                            sign: Sign::Minus,
                            eps: 1e-10,
                            mode_order: mode_order,
                        },
                        &mut single,
                        Memory {
                            order: &mut vec![0; m],
                            scratch: &mut vec![Complex::ZERO; nufft_scratch_len(n, 1e-10).unwrap()],
                        },
                    )
                    .unwrap();
                    assert_eq!(&out[k * n..(k + 1) * n], &single[..]);
                    let mut direct = vec![Complex::ZERO; n];
                    nudft1_direct(
                        &points,
                        &strengths[k * m..(k + 1) * m],
                        Sign::Minus,
                        &mut direct,
                    )
                    .unwrap();
                    let direct = if mode_order == ModeOrder::Fft {
                        fft_of(&direct)
                    } else {
                        direct
                    };
                    for (a, b) in single.iter().zip(&direct) {
                        assert!((a.re - b.re).abs() < 1e-8 && (a.im - b.im).abs() < 1e-8);
                    }
                }
                // Type 2 is the adjoint: compare with the direct sum over modes.
                let modes: Vec<Complex<f64>> = (0..n * count)
                    .map(|_| Complex::new(next(&mut state), next(&mut state)))
                    .collect();
                let mut got = vec![Complex::ZERO; m * count];
                nufft2_batch(
                    &points,
                    &modes,
                    BatchSetup {
                        count: count,
                        sign: Sign::Plus,
                        eps: 1e-10,
                        mode_order: mode_order,
                    },
                    &mut got,
                    Memory {
                        order: &mut vec![0; m],
                        scratch: &mut vec![Complex::ZERO; nufft_scratch_len(n, 1e-10).unwrap()],
                    },
                )
                .unwrap();
                for k in 0..count {
                    for (j, x) in points.iter().enumerate() {
                        let mut sum = Complex::ZERO;
                        for i in 0..n {
                            let kk = if mode_order == ModeOrder::Rising {
                                i as f64 - (n / 2) as f64
                            } else if i < n - n / 2 {
                                i as f64
                            } else {
                                i as f64 - n as f64
                            };
                            let c = modes[k * n + i];
                            let (s, co) = (kk * x).sin_cos();
                            sum = sum + c * Complex::new(co, s);
                        }
                        let g = got[k * m + j];
                        assert!(
                            (g.re - sum.re).abs() < 1e-8 && (g.im - sum.im).abs() < 1e-8,
                            "n {n} m {m} {mode_order:?} {g:?} {sum:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn errors_name_the_argument() {
    let name = |e: Error| match e {
        Error::InvalidInput { name, .. } | Error::Length { name, .. } => name,
        _ => "other",
    };
    let mut order = [0_usize; 2];
    let mut scratch = [Complex::ZERO; 64];
    let ok = [Complex::new(1.0_f64, 0.0); 2];
    assert_eq!(
        name(
            Plan1::new(
                0,
                1e-6,
                Sign::Plus,
                ModeOrder::Rising,
                &mut order,
                &mut scratch
            )
            .unwrap_err()
        ),
        "modes"
    );
    assert_eq!(
        name(
            Plan1::new(
                4,
                2.0,
                Sign::Plus,
                ModeOrder::Rising,
                &mut order,
                &mut scratch
            )
            .unwrap_err()
        ),
        "eps"
    );
    assert_eq!(
        name(
            Plan1::new(
                4,
                1e-6,
                Sign::Plus,
                ModeOrder::Rising,
                &mut order,
                &mut [Complex::ZERO; 2]
            )
            .unwrap_err()
        ),
        "scratch"
    );
    let mut short = [0_usize; 1];
    let mut plan = Plan1::new(
        4,
        1e-6,
        Sign::Plus,
        ModeOrder::Rising,
        &mut short,
        &mut scratch,
    )
    .unwrap();
    assert_eq!(name(plan.set_points(&[0.0, 1.0]).unwrap_err()), "order");
    assert_eq!(name(plan.set_points(&[f64::NAN]).unwrap_err()), "points");
    plan.set_points(&[0.5]).unwrap();
    let mut out = [Complex::ZERO; 4];
    assert_eq!(name(plan.execute1(&ok, &mut out).unwrap_err()), "strengths");
    assert_eq!(
        name(plan.execute1(&ok[..1], &mut out[..3]).unwrap_err()),
        "out"
    );
    assert_eq!(name(plan.execute2(&ok, &mut out).unwrap_err()), "modes");
    assert_eq!(
        name(
            plan.execute1(&[Complex::new(f64::INFINITY, 0.0)], &mut out)
                .unwrap_err()
        ),
        "strengths"
    );
    assert_eq!(out, [Complex::ZERO; 4]);
    let mut o = [Complex::ZERO; 4];
    let e = nufft1_batch(
        &[0.0],
        &ok[..1],
        BatchSetup {
            count: 0,
            sign: Sign::Plus,
            eps: 1e-6,
            mode_order: ModeOrder::Rising,
        },
        &mut o,
        Memory {
            order: &mut [0],
            scratch: &mut scratch,
        },
    );
    assert_eq!(name(e.unwrap_err()), "count");
    let e = nufft2_batch(
        &[0.0],
        &ok,
        BatchSetup {
            count: 2,
            sign: Sign::Plus,
            eps: 1e-6,
            mode_order: ModeOrder::Rising,
        },
        &mut o,
        Memory {
            order: &mut [0],
            scratch: &mut scratch,
        },
    );
    assert_eq!(name(e.unwrap_err()), "out");
}

#[test]
fn std_dev_errors_name_std_dev() {
    let points = [0.1_f64, 0.7, 1.3];
    let c = [Complex::new(1.0, 0.5); 3];
    let mut scratch = vec![Complex::ZERO; nufft_scratch_len(9, 1e-8).unwrap()];
    for bad in [
        InputStdDev {
            strengths: &[Complex::new(-1.0, 0.0)],
            points: &[0.0],
        },
        InputStdDev {
            strengths: &[Complex::new(f64::NAN, 0.0)],
            points: &[0.0],
        },
        InputStdDev {
            strengths: &[Complex::new(1.0, 0.0); 2],
            points: &[0.0],
        },
        InputStdDev {
            strengths: &[Complex::new(1.0, 0.0)],
            points: &[0.0, 0.0],
        },
        InputStdDev {
            strengths: &[Complex::new(1.0, 0.0)],
            points: &[0.5],
        },
    ] {
        let mut out = [Complex::ZERO; 4];
        let mut v = [ComplexVariance::ZERO; 4];
        let e = nufft1_batch_u(
            &points,
            &c,
            bad,
            BatchSetup {
                count: 1,
                sign: Sign::Plus,
                eps: 1e-8,
                mode_order: ModeOrder::Rising,
            },
            &mut out,
            &mut v,
            Memory {
                order: &mut [0; 3],
                scratch: &mut scratch,
            },
        )
        .unwrap_err();
        assert!(
            matches!(
                e,
                Error::InvalidInput {
                    name: "std_dev",
                    ..
                } | Error::Length {
                    name: "std_dev",
                    ..
                }
            ),
            "{e:?}"
        );
        let mut o2 = [Complex::ZERO; 3];
        let mut v2 = [ComplexVariance::ZERO; 3];
        let e = nufft2_batch_u(
            &points,
            &c[..3],
            bad,
            BatchSetup {
                count: 1,
                sign: Sign::Plus,
                eps: 1e-8,
                mode_order: ModeOrder::Rising,
            },
            &mut o2,
            &mut v2,
            Memory {
                order: &mut [0; 3],
                scratch: &mut scratch,
            },
        );
        if bad.points.len() != 2 {
            assert!(matches!(
                e.unwrap_err(),
                Error::InvalidInput {
                    name: "std_dev",
                    ..
                } | Error::Length {
                    name: "std_dev",
                    ..
                }
            ));
        }
    }
}

#[test]
fn uncertainty_agrees_with_direct_sum_and_has_same_bits() {
    let mut state = 11_u64;
    let (n, m, count) = (9_usize, 6_usize, 3_usize);
    let points: Vec<f64> = (0..m).map(|_| next(&mut state) * 3.0).collect();
    let strengths: Vec<Complex<f64>> = (0..m * count)
        .map(|_| Complex::new(next(&mut state), next(&mut state)))
        .collect();
    let s: Vec<Complex<f64>> = (0..m)
        .map(|_| Complex::new(next(&mut state).abs(), next(&mut state).abs()))
        .collect();
    let std_dev = InputStdDev {
        strengths: &s,
        points: &[0.0],
    };
    for mode_order in [ModeOrder::Rising, ModeOrder::Fft] {
        let mut out = vec![Complex::ZERO; n * count];
        let mut plain = out.clone();
        let mut variance = vec![ComplexVariance::ZERO; n];
        let mut scratch = vec![Complex::ZERO; nufft_scratch_len(2 * n + 1, 1e-12).unwrap()];
        nufft1_batch_u(
            &points,
            &strengths,
            std_dev,
            BatchSetup {
                count: count,
                sign: Sign::Plus,
                eps: 1e-12,
                mode_order: mode_order,
            },
            &mut out,
            &mut variance,
            Memory {
                order: &mut vec![0; m],
                scratch: &mut scratch,
            },
        )
        .unwrap();
        nufft1_batch(
            &points,
            &strengths,
            BatchSetup {
                count: count,
                sign: Sign::Plus,
                eps: 1e-12,
                mode_order: mode_order,
            },
            &mut plain,
            Memory {
                order: &mut vec![0; m],
                scratch: &mut scratch,
            },
        )
        .unwrap();
        assert_eq!(out, plain);
        let mut direct = vec![Complex::ZERO; n];
        let mut dv = vec![ComplexVariance::ZERO; n];
        nudft1_direct_u(
            &points,
            &strengths[..m],
            std_dev,
            Sign::Plus,
            &mut direct,
            &mut dv,
        )
        .unwrap();
        if mode_order == ModeOrder::Fft {
            dv = (0..n).map(|i| dv[(i + n / 2) % n]).collect();
        }
        for (a, b) in variance.iter().zip(&dv) {
            assert!(
                (a.re - b.re).abs() < 1e-9
                    && (a.im - b.im).abs() < 1e-9
                    && (a.covariance - b.covariance).abs() < 1e-9
            );
        }
    }
    // Type 2: the bits of the values and the variance against the line function.
    let modes = &strengths[..n.min(strengths.len())];
    let mut out = vec![Complex::ZERO; m];
    let mut var = vec![ComplexVariance::ZERO; m];
    let sm: Vec<Complex<f64>> = (0..n).map(|_| Complex::new(0.1, 0.2)).collect();
    let sd = InputStdDev {
        strengths: &sm,
        points: &[0.0],
    };
    let mut scratch = vec![Complex::ZERO; 256];
    nufft2_batch_u(
        &points,
        modes,
        sd,
        BatchSetup {
            count: 1,
            sign: Sign::Plus,
            eps: 1e-12,
            mode_order: ModeOrder::Rising,
        },
        &mut out,
        &mut var,
        Memory {
            order: &mut vec![0; m],
            scratch: &mut scratch,
        },
    )
    .unwrap();
    let mut plain = vec![Complex::ZERO; m];
    nufft2_batch(
        &points,
        modes,
        BatchSetup {
            count: 1,
            sign: Sign::Plus,
            eps: 1e-12,
            mode_order: ModeOrder::Rising,
        },
        &mut plain,
        Memory {
            order: &mut vec![0; m],
            scratch: &mut scratch,
        },
    )
    .unwrap();
    assert_eq!(out, plain);
    for (j, x) in points.iter().enumerate() {
        let (mut re, mut im, mut cov) = (0.0, 0.0, 0.0);
        for i in 0..n {
            let k = i as f64 - (n / 2) as f64;
            let (si, co) = (k * x).sin_cos();
            re += (co * 0.1).powi(2) + (si * 0.2).powi(2);
            im += (si * 0.1).powi(2) + (co * 0.2).powi(2);
            cov += co * si * (0.01 - 0.04);
        }
        assert!(
            (var[j].re - re).abs() < 1e-9
                && (var[j].im - im).abs() < 1e-9
                && (var[j].covariance - cov).abs() < 1e-9
        );
    }
}

#[test]
fn position_variance_matches_monte_carlo() {
    let points = [0.3_f64, -1.1, 2.0];
    let c = [
        Complex::new(1.0, 0.5),
        Complex::new(-0.4, 0.9),
        Complex::new(0.7, -0.2),
    ];
    let p = [0.01_f64, 0.02, 0.015];
    let n = 5;
    let std_dev = InputStdDev {
        strengths: &[Complex::ZERO],
        points: &p,
    };
    let mut order = [0_usize; 3];
    let mut scratch = vec![Complex::ZERO; nufft_scratch_len(2 * n + 1, 1e-10).unwrap()];
    let mut plan = Plan1::new(
        n,
        1e-10,
        Sign::Plus,
        ModeOrder::Fft,
        &mut order,
        &mut scratch,
    )
    .unwrap();
    plan.set_points(&points).unwrap();
    let (mut out, mut var) = (vec![Complex::ZERO; n], vec![ComplexVariance::ZERO; n]);
    plan.execute1_u(&c, std_dev, &mut out, &mut var).unwrap();
    let mut state = 99_u64;
    let trials = 20_000;
    let mut sum = vec![0.0; n];
    for _ in 0..trials {
        let moved: Vec<f64> = (0..3)
            .map(|j| {
                points[j]
                    + p[j]
                        * (0..12)
                            .map(|_| next(&mut state) * 3.0_f64.sqrt())
                            .sum::<f64>()
                        / 12.0_f64.sqrt()
            })
            .collect();
        let mut d = vec![Complex::ZERO; n];
        nudft1_direct(&moved, &c, Sign::Plus, &mut d).unwrap();
        for (i, v) in fft_of(&d).iter().enumerate() {
            let mean = out[i];
            sum[i] += (v.re - mean.re).powi(2) + (v.im - mean.im).powi(2);
        }
    }
    for i in 0..n {
        let expected = var[i].re + var[i].im;
        let got = sum[i] / f64::from(trials);
        assert!(
            (got - expected).abs() <= 0.1 * expected + 1e-9,
            "{i}: {got} vs {expected}"
        );
    }
    let _ = nufft1_u::<f64>;
}
