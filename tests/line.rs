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
    let limit = eps.to_f64() * row.scale.parse::<f64>().unwrap();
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
                // Reference arithmetic uses f64 on the represented inputs. A same-precision
                // direct sum adds f32 summation error to the fast transform error.
                let reference_points: Vec<_> = points.iter().map(|x| x.to_f64()).collect();
                let reference_strengths: Vec<_> = strengths
                    .iter()
                    .map(|x| Complex::new(x.re.to_f64(), x.im.to_f64()))
                    .collect();
                let reference_modes: Vec<_> = modes
                    .iter()
                    .map(|x| Complex::new(x.re.to_f64(), x.im.to_f64()))
                    .collect();
                let mut direct = vec![Complex::ZERO; n];
                let mut fast = vec![Complex::ZERO; n];
                nudft1_direct(&reference_points, &reference_strengths, sign, &mut direct).unwrap();
                nufft1(&points, &strengths, sign, eps, &mut fast, &mut scratch).unwrap();
                compare(&fast, &direct, &strengths, eps);
                direct.resize(points.len(), Complex::ZERO);
                fast.resize(points.len(), Complex::ZERO);
                nudft2_direct(&reference_points, &reference_modes, sign, &mut direct).unwrap();
                nufft2(&points, &modes, sign, eps, &mut fast, &mut scratch).unwrap();
                compare(&fast, &direct, &modes, eps);
            }
        }
    }
}

#[cfg(test)]
fn compare<T: ricemath_nufft::Float>(
    fast: &[Complex<T>],
    direct: &[Complex<f64>],
    values: &[Complex<T>],
    eps: T,
) {
    let scale: f64 = values
        .iter()
        .map(|c| c.re.to_f64().hypot(c.im.to_f64()))
        .sum();
    let limit = eps.to_f64() * scale.max(1.0);
    let mut error_squared = 0.0;
    let mut reference_squared = 0.0;
    for (a, b) in fast.iter().zip(direct) {
        let error = (a.re.to_f64() - b.re.to_f64()).hypot(a.im.to_f64() - b.im.to_f64());
        error_squared += error * error;
        reference_squared += b.re.to_f64().powi(2) + b.im.to_f64().powi(2);
        assert!(
            error <= limit,
            "error {error} limit {limit} eps {}",
            eps.to_f64()
        );
    }
    assert!(error_squared.sqrt() <= eps.to_f64() * reference_squared.sqrt().max(1e-12));
}

#[test]
fn random_sizes_and_every_tolerance() {
    properties::<f64>(12);
    properties::<f32>(5);
}

#[cfg(test)]
fn uncertainty_sums<T: ricemath_nufft::Float>(eps: T) {
    use ricemath_nufft::{ComplexVariance, InputStdDev, nudft1_direct_u, nufft1_u, nufft2_u};
    let mut seed = 81;
    for n in [1, 2, 9, 26] {
        let points: Vec<_> = (0..13)
            .map(|_| T::from_f64(3.0 * random(&mut seed)))
            .collect();
        let strengths: Vec<_> = points
            .iter()
            .map(|_| random_complex(&mut seed, 1.0, 1.0, false))
            .collect();
        let modes: Vec<_> = (0..n)
            .map(|_| random_complex(&mut seed, 1.0, 1.0, false))
            .collect();
        for sign in [Sign::Plus, Sign::Minus] {
            for broadcast in [false, true] {
                let ps = vec![T::from_f64(0.003); if broadcast { 1 } else { points.len() }];
                let s: Vec<_> = (0..if broadcast { 1 } else { points.len() })
                    .map(|_| random_complex(&mut seed, 0.1, 0.07, true))
                    .collect();
                let ms: Vec<_> = (0..if broadcast { 1 } else { n })
                    .map(|_| random_complex(&mut seed, 0.04, 0.09, true))
                    .collect();
                let mut scratch = vec![Complex::ZERO; nufft_scratch_len(2 * n + 1, eps).unwrap()];
                let (mut values, mut plain) = (vec![Complex::ZERO; n], vec![Complex::ZERO; n]);
                let (mut variance, mut exact) = (
                    vec![ComplexVariance::ZERO; n],
                    vec![ComplexVariance::ZERO; n],
                );
                let std_dev = InputStdDev {
                    strengths: &s,
                    points: &ps,
                };
                nufft1_u(
                    &points,
                    &strengths,
                    std_dev,
                    sign,
                    eps,
                    &mut values,
                    &mut variance,
                    &mut scratch,
                )
                .unwrap();
                nufft1(&points, &strengths, sign, eps, &mut plain, &mut scratch).unwrap();
                same_bits(&values, &plain);
                nudft1_direct_u(&points, &strengths, std_dev, sign, &mut plain, &mut exact)
                    .unwrap();
                variance_close(&variance, &exact, eps);
                values.resize(points.len(), Complex::ZERO);
                plain.resize(points.len(), Complex::ZERO);
                variance.resize(points.len(), ComplexVariance::ZERO);
                let std_dev = InputStdDev {
                    strengths: &ms,
                    points: &ps,
                };
                nufft2_u(
                    &points,
                    &modes,
                    std_dev,
                    sign,
                    eps,
                    &mut values,
                    &mut variance,
                    &mut scratch,
                )
                .unwrap();
                nufft2(&points, &modes, sign, eps, &mut plain, &mut scratch).unwrap();
                same_bits(&values, &plain);
                let expected = type2_variance(&points, &modes, &ms, &ps, sign);
                variance_close(&variance, &expected, eps);
            }
        }
    }
}

#[cfg(test)]
fn same_bits<T: ricemath_nufft::Float>(a: &[Complex<T>], b: &[Complex<T>]) {
    for (x, y) in a.iter().zip(b) {
        assert_eq!(x.re.to_f64().to_bits(), y.re.to_f64().to_bits());
        assert_eq!(x.im.to_f64().to_bits(), y.im.to_f64().to_bits());
    }
}

#[cfg(test)]
fn variance_close<T: ricemath_nufft::Float>(
    a: &[ricemath_nufft::ComplexVariance<T>],
    b: &[ricemath_nufft::ComplexVariance<T>],
    eps: T,
) {
    for (x, y) in a.iter().zip(b) {
        for (got, expected) in [(x.re, y.re), (x.im, y.im), (x.covariance, y.covariance)] {
            let limit = eps.to_f64() * (y.re.to_f64() + y.im.to_f64()).max(1e-9);
            assert!(
                (got.to_f64() - expected.to_f64()).abs() <= limit,
                "{got} {expected} {limit}"
            );
        }
    }
}

/// Independent direct propagation for type 2, including the shared position derivative.
#[cfg(test)]
fn type2_variance<T: ricemath_nufft::Float>(
    points: &[T],
    modes: &[Complex<T>],
    uncertainties: &[Complex<T>],
    positions: &[T],
    sign: Sign,
) -> Vec<ricemath_nufft::ComplexVariance<T>> {
    use ricemath_nufft::ComplexVariance;
    let direction = if sign == Sign::Plus { 1.0 } else { -1.0 };
    points
        .iter()
        .enumerate()
        .map(|(j, x)| {
            let mut v = [0.0; 3];
            let (mut dr, mut di) = (0.0, 0.0);
            for (i, c) in modes.iter().enumerate() {
                let k = f64::from(u32::try_from(i).unwrap())
                    - f64::from(u32::try_from(modes.len() / 2).unwrap());
                let (s, co) = (direction * k * x.to_f64()).sin_cos();
                let u = uncertainties[if uncertainties.len() == 1 { 0 } else { i }];
                let (a, b) = (u.re.to_f64().powi(2), u.im.to_f64().powi(2));
                v[0] += a * co * co + b * s * s;
                v[1] += a * s * s + b * co * co;
                v[2] += (a - b) * co * s;
                dr -= direction * k * (c.re.to_f64() * s + c.im.to_f64() * co);
                di += direction * k * (c.re.to_f64() * co - c.im.to_f64() * s);
            }
            let p = positions[if positions.len() == 1 { 0 } else { j }].to_f64();
            ComplexVariance {
                re: T::from_f64(v[0] + p * p * dr * dr),
                im: T::from_f64(v[1] + p * p * di * di),
                covariance: T::from_f64(v[2] + p * p * dr * di),
            }
        })
        .collect()
}

#[test]
fn uncertainties_match_squares_and_values_match_bits() {
    uncertainty_sums(1e-12_f64);
    uncertainty_sums(1e-5_f32);
}

#[test]
fn zero_uncertainties_are_exact_zero() {
    use ricemath_nufft::{ComplexVariance, InputStdDev, nufft1_u, nufft2_u};
    let mut scratch = [Complex::ZERO; 128];
    let mut out = [Complex::ZERO; 3];
    let mut variance = [ComplexVariance::ZERO; 3];
    let std_dev = InputStdDev {
        strengths: &[Complex::ZERO],
        points: &[0.0],
    };
    let points = [-1.4, 0.0, 2.7];
    let values = [Complex::new(0.3, -1.1); 3];
    for sign in [Sign::Minus, Sign::Plus] {
        nufft1_u(
            &points,
            &values,
            std_dev,
            sign,
            1e-12,
            &mut out,
            &mut variance,
            &mut scratch,
        )
        .unwrap();
        assert_eq!(variance, [ComplexVariance::ZERO; 3]);
        nufft2_u(
            &points,
            &values,
            std_dev,
            sign,
            1e-12,
            &mut out,
            &mut variance,
            &mut scratch,
        )
        .unwrap();
        assert_eq!(variance, [ComplexVariance::ZERO; 3]);
    }
}

#[cfg(test)]
fn named(result: Result<(), ricemath_nufft::Error>, name: &str) {
    assert!(result.unwrap_err().to_string().contains(name));
}

#[test]
fn invalid_arguments_name_the_input_and_preserve_outputs() {
    let point = [0.3];
    let value = [Complex::new(2.0, 1.0)];
    let mut out = [Complex::new(7.0, 8.0)];
    let mut scratch = [Complex::ZERO; 128];
    for eps in [0.0, -1.0, 1.1e-13, 0.11, f64::NAN, f64::INFINITY] {
        named(
            nufft1(&point, &value, Sign::Plus, eps, &mut out, &mut scratch),
            "eps",
        );
        named(
            nufft2(&point, &value, Sign::Plus, eps, &mut out, &mut scratch),
            "eps",
        );
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        named(
            nufft1(&[bad], &value, Sign::Plus, 1e-6, &mut out, &mut scratch),
            "points",
        );
        named(
            nufft2(&[bad], &value, Sign::Plus, 1e-6, &mut out, &mut scratch),
            "points",
        );
        for c in [Complex::new(bad, 0.0), Complex::new(0.0, bad)] {
            named(
                nufft1(&point, &[c], Sign::Plus, 1e-6, &mut out, &mut scratch),
                "strengths",
            );
            named(
                nufft2(&point, &[c], Sign::Plus, 1e-6, &mut out, &mut scratch),
                "modes",
            );
        }
    }
    assert_eq!(out, [Complex::new(7.0, 8.0)]);
}

#[test]
fn invalid_shapes_and_short_buffers() {
    use ricemath_nufft::nudft2_direct;
    let point = [0.3];
    let value = [Complex::new(2.0, 1.0)];
    let mut out = [Complex::new(7.0, 8.0)];
    let mut scratch = [Complex::ZERO; 128];
    named(
        nufft1(&point, &[], Sign::Plus, 1e-6, &mut out, &mut scratch),
        "strengths",
    );
    named(
        nufft1(&point, &value, Sign::Plus, 1e-6, &mut [], &mut scratch),
        "out",
    );
    named(
        nufft2(&point, &value, Sign::Plus, 1e-6, &mut [], &mut scratch),
        "out",
    );
    named(
        nufft2(&point, &[], Sign::Plus, 1e-6, &mut out, &mut scratch),
        "modes",
    );
    named(nudft2_direct(&point, &[], Sign::Plus, &mut out), "modes");
    named(nudft2_direct(&point, &value, Sign::Plus, &mut []), "out");
    named(
        nudft2_direct(&[f64::NAN], &value, Sign::Plus, &mut out),
        "points",
    );
    named(
        nudft2_direct(
            &point,
            &[Complex::new(f64::INFINITY, 0.0)],
            Sign::Plus,
            &mut out,
        ),
        "modes",
    );
    assert!(matches!(
        nufft_scratch_len(usize::MAX, 1e-6),
        Err(ricemath_nufft::Error::Overflow {
            function: "nufft_scratch_len"
        })
    ));
    assert!(matches!(
        nufft_scratch_len(0, 1e-6),
        Err(ricemath_nufft::Error::InvalidInput { name: "modes", .. })
    ));
    // f32 extreme: 1e-6 is below the f32 precision limit.
    assert!(matches!(
        nufft_scratch_len(1, 1e-6_f32),
        Err(ricemath_nufft::Error::InvalidInput { name: "eps", .. })
    ));
    let needed = nufft_scratch_len(1, 1e-6).unwrap();
    for len in [0, 1, needed - 1] {
        named(
            nufft1(
                &point,
                &value,
                Sign::Plus,
                1e-6,
                &mut out,
                &mut scratch[..len],
            ),
            "scratch",
        );
        named(
            nufft2(
                &point,
                &value,
                Sign::Plus,
                1e-6,
                &mut out,
                &mut scratch[..len],
            ),
            "scratch",
        );
    }
    assert_eq!(out, [Complex::new(7.0, 8.0)]);
}

#[cfg(test)]
fn uncertainty_error(
    std_dev: ricemath_nufft::InputStdDev<'_, f64>,
    variance_len: usize,
    scratch_len: usize,
    name: &str,
) {
    use ricemath_nufft::{ComplexVariance, nufft1_u, nufft2_u};
    let initial = ComplexVariance {
        re: 7.0,
        im: 8.0,
        covariance: 9.0,
    };
    let mut variance = vec![initial; variance_len];
    let mut scratch = vec![Complex::ZERO; scratch_len];
    let mut out = [Complex::new(7.0, 8.0)];
    let point = [0.3];
    let value = [Complex::new(2.0, 1.0)];
    named(
        nufft1_u(
            &point,
            &value,
            std_dev,
            Sign::Plus,
            1e-6,
            &mut out,
            &mut variance,
            &mut scratch,
        ),
        name,
    );
    assert_eq!(out, [Complex::new(7.0, 8.0)]);
    assert!(variance.iter().all(|v| *v == initial));
    named(
        nufft2_u(
            &point,
            &value,
            std_dev,
            Sign::Plus,
            1e-6,
            &mut out,
            &mut variance,
            &mut scratch,
        ),
        name,
    );
    assert_eq!(out, [Complex::new(7.0, 8.0)]);
    assert!(variance.iter().all(|v| *v == initial));
}

#[test]
fn invalid_uncertainties_name_std_dev() {
    use ricemath_nufft::InputStdDev;
    for bad in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        uncertainty_error(
            InputStdDev {
                strengths: &[Complex::new(bad, 0.0)],
                points: &[0.0],
            },
            1,
            128,
            "std_dev",
        );
        uncertainty_error(
            InputStdDev {
                strengths: &[Complex::new(0.0, bad)],
                points: &[0.0],
            },
            1,
            128,
            "std_dev",
        );
        uncertainty_error(
            InputStdDev {
                strengths: &[Complex::ZERO],
                points: &[bad],
            },
            1,
            128,
            "std_dev",
        );
    }
    for strengths in [&[][..], &[Complex::ZERO; 2][..]] {
        uncertainty_error(
            InputStdDev {
                strengths,
                points: &[0.0],
            },
            1,
            128,
            "std_dev",
        );
    }
    for points in [&[][..], &[0.0; 2][..]] {
        uncertainty_error(
            InputStdDev {
                strengths: &[Complex::ZERO],
                points,
            },
            1,
            128,
            "std_dev",
        );
    }
    let valid = InputStdDev {
        strengths: &[Complex::ZERO],
        points: &[0.0],
    };
    uncertainty_error(valid, 0, 128, "variance");
    uncertainty_error(valid, 1, 0, "scratch");
}

/// A Gaussian draw from two fixed-generator uniforms.
#[cfg(test)]
fn normal(seed: &mut u32) -> f64 {
    let radius = (-2.0 * random(seed).abs().max(f64::EPSILON).ln()).sqrt();
    radius * (core::f64::consts::TAU * random(seed)).cos()
}

#[test]
fn position_derivatives_match_fixed_seed_monte_carlo() {
    use ricemath_nufft::{ComplexVariance, InputStdDev, nudft2_direct, nufft1_u, nufft2_u};
    let points = [-1.3, -0.4, 0.8, 2.1];
    let modes = [
        Complex::new(0.8, -0.3),
        Complex::new(-0.6, 0.9),
        Complex::new(0.2, 0.4),
        Complex::new(0.7, -0.8),
        Complex::new(-0.2, 0.5),
    ];
    let position_std = [0.0002];
    let std_dev = InputStdDev {
        strengths: &[Complex::ZERO],
        points: &position_std,
    };
    let mut seed = 718;
    for type1 in [true, false] {
        let n = if type1 { modes.len() } else { points.len() };
        let mut base = vec![Complex::ZERO; n];
        let mut variance = vec![ComplexVariance::ZERO; n];
        let mut scratch = [Complex::ZERO; 128];
        if type1 {
            nufft1_u(
                &points,
                &modes[..4],
                std_dev,
                Sign::Minus,
                1e-12,
                &mut base,
                &mut variance,
                &mut scratch,
            )
            .unwrap();
        } else {
            nufft2_u(
                &points,
                &modes,
                std_dev,
                Sign::Minus,
                1e-12,
                &mut base,
                &mut variance,
                &mut scratch,
            )
            .unwrap();
        }
        let mut moments = vec![[0.0; 5]; n];
        let mut measured = vec![Complex::ZERO; n];
        let repetitions = 30_000;
        for _ in 0..repetitions {
            let moved = points.map(|x| x + position_std[0] * normal(&mut seed));
            if type1 {
                nudft1_direct(&moved, &modes[..4], Sign::Minus, &mut measured).unwrap();
            } else {
                nudft2_direct(&moved, &modes, Sign::Minus, &mut measured).unwrap();
            }
            for ((value, reference), sum) in measured.iter().zip(&base).zip(&mut moments) {
                let (a, b) = (value.re - reference.re, value.im - reference.im);
                for (to, term) in sum.iter_mut().zip([a, b, a * a, b * b, a * b]) {
                    *to += term;
                }
            }
        }
        monte_carlo_close(&moments, &variance, repetitions);
    }
}

#[test]
fn empty_inputs_periodic_points_and_extreme_finite_points() {
    use ricemath_nufft::{ComplexVariance, InputStdDev, nudft2_direct, nufft1_u, nufft2_u};
    let mut scratch = [Complex::ZERO; 128];
    let mut out = [Complex::new(1.0, 1.0); 3];
    nufft1(&[], &[], Sign::Plus, 1e-12, &mut out, &mut scratch).unwrap();
    assert_eq!(out, [Complex::ZERO; 3]);
    nufft2(&[], &out, Sign::Plus, 1e-12, &mut [], &mut scratch).unwrap();
    let mut variance = [ComplexVariance::ZERO; 3];
    nufft1_u(
        &[],
        &[],
        InputStdDev {
            strengths: &[],
            points: &[],
        },
        Sign::Plus,
        1e-12,
        &mut out,
        &mut variance,
        &mut scratch,
    )
    .unwrap();
    assert_eq!(variance, [ComplexVariance::ZERO; 3]);
    nufft2_u(
        &[],
        &out,
        InputStdDev {
            strengths: &[Complex::ZERO],
            points: &[],
        },
        Sign::Minus,
        1e-12,
        &mut [],
        &mut [],
        &mut scratch,
    )
    .unwrap();
    let values = [Complex::new(0.1, -0.2); 3];
    let points = [-f64::MAX, f64::MAX, -0.0];
    // Exact reduction: through the sine and cosine, not `2 pi` rounded.
    let reduced = points.map(|x| libm::atan2(libm::sin(x), libm::cos(x)));
    let mut other = out;
    nufft1(&points, &values, Sign::Plus, 1e-12, &mut out, &mut scratch).unwrap();
    nufft1(
        &reduced,
        &values,
        Sign::Plus,
        1e-12,
        &mut other,
        &mut scratch,
    )
    .unwrap();
    same_bits(&out, &other);
    nufft2(&points, &values, Sign::Plus, 1e-12, &mut out, &mut scratch).unwrap();
    nudft2_direct(&points, &values, Sign::Plus, &mut other).unwrap();
    compare(&out, &other, &values, 1e-12);
    for sign in [Sign::Minus, Sign::Plus] {
        nufft1(
            &[0.2, -2.1],
            &values[..2],
            sign,
            1e-12,
            &mut out,
            &mut scratch,
        )
        .unwrap();
        nufft1(
            &[
                0.2 + core::f64::consts::TAU * 4.0,
                -2.1 - core::f64::consts::TAU * 3.0,
            ],
            &values[..2],
            sign,
            1e-12,
            &mut other,
            &mut scratch,
        )
        .unwrap();
        compare(&out, &other, &values, 1e-12);
    }
}

#[cfg(test)]
fn random_complex<T: ricemath_nufft::Float>(
    seed: &mut u32,
    a: f64,
    b: f64,
    positive: bool,
) -> Complex<T> {
    let (x, y) = (random(seed), random(seed));
    let (x, y) = if positive { (x.abs(), y.abs()) } else { (x, y) };
    Complex::new(T::from_f64(a * x), T::from_f64(b * y))
}

#[cfg(test)]
fn monte_carlo_close(
    moments: &[[f64; 5]],
    variance: &[ricemath_nufft::ComplexVariance<f64>],
    repetitions: i32,
) {
    for (sum, expected) in moments.iter().zip(variance) {
        let count = f64::from(repetitions);
        let observed = [
            sum[2] / count - (sum[0] / count).powi(2),
            sum[3] / count - (sum[1] / count).powi(2),
            sum[4] / count - sum[0] * sum[1] / count.powi(2),
        ];
        let sigma = [
            (2.0 / count).sqrt() * expected.re,
            (2.0 / count).sqrt() * expected.im,
            ((expected.re * expected.im + expected.covariance.powi(2)) / count).sqrt(),
        ];
        for ((got, target), error) in observed
            .into_iter()
            .zip([expected.re, expected.im, expected.covariance])
            .zip(sigma)
        {
            assert!(
                (got - target).abs() < 6.0 * error + 1e-18,
                "{got} {target} sampling error {error}"
            );
        }
    }
}

/// A one-dimensional measurement run explicitly by the gate in release mode.
#[test]
#[ignore = "run explicitly in release mode by tools/gate.sh"]
fn measure_million_points_type1() {
    let mut seed = 601;
    let points: Vec<_> = (0..1_000_000).map(|_| 3.0 * random(&mut seed)).collect();
    let strengths: Vec<_> = points
        .iter()
        .map(|_| random_complex::<f64>(&mut seed, 1.0, 1.0, false))
        .collect();
    let n = 1_000_000;
    let mut out = vec![Complex::ZERO; n];
    let mut scratch = vec![Complex::ZERO; nufft_scratch_len(n, 1e-6).unwrap()];
    let start = std::time::Instant::now();
    nufft1(
        &points,
        &strengths,
        Sign::Plus,
        1e-6,
        &mut out,
        &mut scratch,
    )
    .unwrap();
    println!(
        "type1: points={} modes={n} eps=1e-6 seconds={:.6}",
        points.len(),
        start.elapsed().as_secs_f64()
    );
    let scale: f64 = strengths.iter().map(|c| c.re.hypot(c.im)).sum();
    let mut max_error = 0.0_f64;
    for i in [0, 1, n / 4, n / 2, n - 1] {
        let k = f64::from(u32::try_from(i).unwrap()) - f64::from(u32::try_from(n / 2).unwrap());
        let mut direct = Complex::ZERO;
        for (&x, &c) in points.iter().zip(&strengths) {
            let (s, co) = (k * x).sin_cos();
            direct = direct + c * Complex::new(co, s);
        }
        max_error = max_error.max((out[i].re - direct.re).hypot(out[i].im - direct.im) / scale);
    }
    println!("type1: five-mode maximum absolute error / L1 strength scale={max_error:.9e}");
}

/// A type 2 measurement run by the gate, with direct checks at five output points.
#[test]
#[ignore = "run explicitly in release mode by tools/gate.sh"]
fn measure_million_points_type2() {
    use ricemath_nufft::nudft2_direct;
    let mut seed = 601;
    let points: Vec<_> = (0..1_000_000).map(|_| 3.0 * random(&mut seed)).collect();
    let modes: Vec<_> = points
        .iter()
        .map(|_| random_complex::<f64>(&mut seed, 1.0, 1.0, false))
        .collect();
    let mut out = vec![Complex::ZERO; points.len()];
    let mut scratch = vec![Complex::ZERO; nufft_scratch_len(modes.len(), 1e-6).unwrap()];
    let start = std::time::Instant::now();
    nufft2(&points, &modes, Sign::Plus, 1e-6, &mut out, &mut scratch).unwrap();
    println!(
        "type2: points={} modes={} eps=1e-6 seconds={:.6}",
        points.len(),
        modes.len(),
        start.elapsed().as_secs_f64()
    );
    let scale: f64 = modes.iter().map(|c| c.re.hypot(c.im)).sum();
    let mut max_error = 0.0_f64;
    for i in [0, 1, points.len() / 4, points.len() / 2, points.len() - 1] {
        let mut direct = [Complex::ZERO];
        nudft2_direct(&points[i..=i], &modes, Sign::Plus, &mut direct).unwrap();
        max_error =
            max_error.max((out[i].re - direct[0].re).hypot(out[i].im - direct[0].im) / scale);
    }
    println!("type2: five-point maximum absolute error / L1 mode scale={max_error:.9e}");
}
