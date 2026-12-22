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
            assert!(row.error.is_empty());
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
fn properties<T: Float, const D: usize>(shape: [usize; D], powers: i32) {
    let mut seed = 711;
    let points: Vec<[T; D]> = (0..7)
        .map(|_| core::array::from_fn(|_| T::from_f64(50.0 * random(&mut seed))))
        .collect();
    for power in 1..=powers {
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
    properties::<f64, 2>([5, 7], 12);
    properties::<f64, 3>([1, 5, 2], 12);
}
#[test]
fn random_shapes_all_eps_f32() {
    properties::<f32, 2>([7, 2], 5);
    properties::<f32, 3>([3, 1, 5], 5);
}
