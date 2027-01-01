//! SVERIF-2 checks: fresh oracle points and the edge cases of docs/sverif/dod.md.
#[cfg(test)]
mod common;

use ricemath_nufft::{
    BatchSetup, Complex, ComplexVariance, Error, Float, GridStdDev, InputStdDev, Memory, ModeOrder,
    Plan1, Sign, nudft1_direct, nudft1_direct_u, nudft2_direct, nufft_grid_scratch_len,
    nufft_scratch_len, nufft1, nufft1_2d, nufft1_2d_u, nufft1_3d, nufft1_3d_u, nufft1_batch,
    nufft1_batch_u, nufft1_u, nufft2, nufft2_2d, nufft2_2d_u, nufft2_3d, nufft2_3d_u, nufft2_batch,
    nufft2_batch_u, nufft2_u, nufft3, nufft3_scratch_len, nufft3_u, polar,
};

/// One row of the fresh points: function, sign, shape, points, data, targets, value, scale.
#[cfg(test)]
struct Fresh {
    name: &'static str,
    sign: Sign,
    shape: Vec<usize>,
    points: Vec<f64>,
    data: Vec<f64>,
    targets: Vec<f64>,
    value: Vec<f64>,
    scale: f64,
}

#[cfg(test)]
fn fresh_rows() -> Vec<Fresh> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    text.lines()
        .skip(2)
        .map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            Fresh {
                name: c[0],
                sign: if c[1] == "1" { Sign::Plus } else { Sign::Minus },
                shape: common::list(c[2]),
                points: common::list(c[3]),
                data: common::list(c[4]),
                targets: common::list(c[5]),
                value: common::list(c[6]),
                scale: c[7].parse().unwrap_or(1.0),
            }
        })
        .collect()
}

#[cfg(test)]
fn cplx<T: Float>(flat: &[f64]) -> Vec<Complex<T>> {
    flat.chunks_exact(2)
        .map(|p| Complex::new(T::from_f64(p[0]), T::from_f64(p[1])))
        .collect()
}

#[cfg(test)]
fn pts<T: Float, const D: usize>(flat: &[f64]) -> Vec<[T; D]> {
    flat.chunks_exact(D)
        .map(|p| core::array::from_fn(|i| T::from_f64(p[i])))
        .collect()
}

#[cfg(test)]
fn check<T: Float>(got: &[Complex<T>], r: &Fresh, eps: T) {
    let limit = eps.to_f64() * r.scale;
    assert_eq!(got.len() * 2, r.value.len(), "{}", r.name);
    for (i, g) in got.iter().enumerate() {
        for (a, b) in [
            (g.re.to_f64(), r.value[2 * i]),
            (g.im.to_f64(), r.value[2 * i + 1]),
        ] {
            assert!(
                (a - b).abs() <= limit,
                "{} {:?} got {a} want {b} limit {limit}",
                r.name,
                r.shape
            );
        }
    }
}

#[cfg(test)]
fn run_d<T: Float, const D: usize>(r: &Fresh, eps: T, kind: u8) {
    let p = pts::<T, D>(&r.points);
    let d = cplx::<T>(&r.data);
    if kind == 3 {
        let t = pts::<T, D>(&r.targets);
        let mut out = vec![Complex::ZERO; t.len()];
        let mut sc = vec![Complex::ZERO; nufft3_scratch_len(&p, &t, eps).unwrap()];
        nufft3(&p, &d, &t, r.sign, eps, &mut out, &mut sc).unwrap();
        check(&out, r, eps);
        return;
    }
    let shape: [usize; D] = core::array::from_fn(|i| r.shape[i]);
    let cells: usize = r.shape.iter().product();
    let n = if kind == 1 { cells } else { p.len() };
    let mut out = vec![Complex::ZERO; n];
    let len = if D == 1 {
        nufft_scratch_len(cells, eps).unwrap()
    } else {
        nufft_grid_scratch_len(shape, eps).unwrap()
    };
    let mut sc = vec![Complex::ZERO; len];
    let pf: Vec<T> = r.points.iter().map(|&v| T::from_f64(v)).collect();
    match (D, kind) {
        (1, 1) => nufft1(&pf, &d, r.sign, eps, &mut out, &mut sc),
        (1, _) => nufft2(&pf, &d, r.sign, eps, &mut out, &mut sc),
        (2, 1) => nufft1_2d(
            &pts::<T, 2>(&r.points),
            &d,
            [shape[0], shape[1]],
            r.sign,
            eps,
            &mut out,
            &mut sc,
        ),
        (2, _) => nufft2_2d(
            &pts::<T, 2>(&r.points),
            &d,
            [shape[0], shape[1]],
            r.sign,
            eps,
            &mut out,
            &mut sc,
        ),
        (_, 1) => nufft1_3d(
            &pts::<T, 3>(&r.points),
            &d,
            [shape[0], shape[1], shape[2]],
            r.sign,
            eps,
            &mut out,
            &mut sc,
        ),
        _ => nufft2_3d(
            &pts::<T, 3>(&r.points),
            &d,
            [shape[0], shape[1], shape[2]],
            r.sign,
            eps,
            &mut out,
            &mut sc,
        ),
    }
    .unwrap();
    check(&out, r, eps);
}

#[cfg(test)]
fn replay<T: Float>(eps: T, prefix: &str) -> usize {
    let mut count = 0;
    for r in fresh_rows()
        .into_iter()
        .filter(|r| r.name.starts_with(prefix))
    {
        count += 1;
        let dims = r.name.as_bytes()[r.name.len() - 2] - b'0';
        let kind = r.name.as_bytes()[4] - b'0';
        if r.name == "polar" {
            let v = Complex::new(T::from_f64(r.points[0]), T::from_f64(r.points[1]));
            let var = ComplexVariance {
                re: T::from_f64(r.data[0]),
                im: T::from_f64(r.data[1]),
                covariance: T::from_f64(r.data[2]),
            };
            let got = polar(v, var).unwrap();
            let tol = 64.0 * T::EPSILON.to_f64();
            for (a, b) in [
                (got.amplitude.to_f64(), r.value[0]),
                (got.amplitude_std_dev.to_f64(), r.value[1]),
                (got.phase.to_f64(), r.value[2]),
                (got.phase_std_dev.to_f64(), r.value[3]),
            ] {
                assert!(
                    (a - b).abs() <= tol * b.abs().max(1e-3),
                    "polar got {a} want {b}"
                );
            }
            continue;
        }
        match dims {
            1 => run_d::<T, 1>(&r, eps, kind),
            2 => run_d::<T, 2>(&r, eps, kind),
            _ => run_d::<T, 3>(&r, eps, kind),
        }
    }
    count
}

#[test]
fn fresh_t1_1d_f64() {
    assert!(replay(1e-12_f64, "type1_1d") > 0);
}

#[test]
fn fresh_t1_1d_f32() {
    assert!(replay(1e-5_f32, "type1_1d") > 0);
}

#[test]
fn fresh_t2_1d_f64() {
    assert!(replay(1e-12_f64, "type2_1d") > 0);
}

#[test]
fn fresh_t2_1d_f32() {
    assert!(replay(1e-5_f32, "type2_1d") > 0);
}

#[test]
fn fresh_t1_2d_f64() {
    assert!(replay(1e-12_f64, "type1_2d") > 0);
}

#[test]
fn fresh_t1_2d_f32() {
    assert!(replay(1e-5_f32, "type1_2d") > 0);
}

#[test]
fn fresh_t2_2d_f64() {
    assert!(replay(1e-12_f64, "type2_2d") > 0);
}

#[test]
fn fresh_t2_2d_f32() {
    assert!(replay(1e-5_f32, "type2_2d") > 0);
}

#[test]
fn fresh_t1_3d_f64() {
    assert!(replay(1e-6_f64, "type1_3d") > 0);
}

#[test]
fn fresh_t1_3d_f32() {
    assert!(replay(1e-5_f32, "type1_3d") > 0);
}

#[test]
fn fresh_t2_3d_f64() {
    assert!(replay(1e-6_f64, "type2_3d") > 0);
}

#[test]
fn fresh_t2_3d_f32() {
    assert!(replay(1e-5_f32, "type2_3d") > 0);
}

#[test]
fn fresh_t3_1d_f64() {
    assert!(replay(1e-12_f64, "type3_1d") > 0);
}

#[test]
fn fresh_t3_1d_f32() {
    assert!(replay(1e-5_f32, "type3_1d") > 0);
}

#[test]
fn fresh_t3_2d_f64() {
    assert!(replay(1e-12_f64, "type3_2d") > 0);
}

#[test]
fn fresh_t3_2d_f32() {
    assert!(replay(1e-5_f32, "type3_2d") > 0);
}

#[test]
fn fresh_t3_3d_f64() {
    assert!(replay(1e-6_f64, "type3_3d") > 0);
}

#[test]
fn fresh_t3_3d_f32() {
    assert!(replay(1e-5_f32, "type3_3d") > 0);
}

#[test]
fn fresh_polar_f64() {
    assert!(replay(1e-12_f64, "polar") > 0);
}

#[test]
fn fresh_polar_f32() {
    assert!(replay(1e-5_f32, "polar") > 0);
}

#[test]
fn nan_and_inf_points_are_invalid_input() {
    let mut out = [Complex::ZERO; 4];
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(4, 1e-6_f64).unwrap()];
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let e = nufft1(
            &[bad],
            &[Complex::new(1.0, 0.0)],
            Sign::Plus,
            1e-6,
            &mut out,
            &mut sc,
        );
        assert!(
            matches!(e, Err(Error::InvalidInput { name: "points", .. })),
            "{e:?}"
        );
        let e = nufft1(
            &[0.0],
            &[Complex::new(bad, 0.0)],
            Sign::Plus,
            1e-6,
            &mut out,
            &mut sc,
        );
        assert!(
            matches!(
                e,
                Err(Error::InvalidInput {
                    name: "strengths",
                    ..
                })
            ),
            "{e:?}"
        );
    }
}

#[test]
fn eps_edges() {
    let mut out = [Complex::ZERO; 4];
    let mut sc = vec![Complex::ZERO; 4096];
    let p = [0.5_f64];
    let s = [Complex::new(1.0, 0.0)];
    for ok in [1e-12, 0.1] {
        nufft1(&p, &s, Sign::Plus, ok, &mut out, &mut sc).unwrap();
    }
    for bad in [
        1e-12_f64.next_down(),
        0.1_f64.next_up(),
        f64::NAN,
        f64::INFINITY,
        0.0,
        -1e-3,
    ] {
        let e = nufft1(&p, &s, Sign::Plus, bad, &mut out, &mut sc);
        assert!(
            matches!(e, Err(Error::InvalidInput { name: "eps", .. })),
            "{bad} {e:?}"
        );
    }
    let q = [0.5_f32];
    let t = [Complex::new(1.0_f32, 0.0)];
    let mut o32 = [Complex::ZERO; 4];
    let mut sf = vec![Complex::ZERO; 4096];
    nufft1(&q, &t, Sign::Plus, 1e-5, &mut o32, &mut sf).unwrap();
    let e = nufft1(&q, &t, Sign::Plus, 1e-6_f32, &mut o32, &mut sf);
    assert!(
        matches!(e, Err(Error::InvalidInput { name: "eps", .. })),
        "{e:?}"
    );
}

#[test]
fn length_and_overflow_variants() {
    let mut out = [Complex::ZERO; 4];
    let mut short = [Complex::ZERO; 1];
    let e = nufft1(
        &[0.5_f64],
        &[Complex::new(1.0, 0.0)],
        Sign::Plus,
        1e-6,
        &mut out,
        &mut short,
    );
    assert!(
        matches!(
            e,
            Err(Error::Length {
                name: "scratch",
                ..
            })
        ),
        "{e:?}"
    );
    let e = nufft_grid_scratch_len([usize::MAX, 2], 1e-6_f64);
    assert!(
        matches!(
            e,
            Err(Error::Overflow {
                function: "nufft_grid_scratch_len"
            })
        ),
        "{e:?}"
    );
    let e = nufft_grid_scratch_len([0, 2], 1e-6_f64);
    assert!(
        matches!(e, Err(Error::InvalidInput { name: "shape", .. })),
        "{e:?}"
    );
}

#[test]
fn point_at_zero_gives_strength_in_every_mode() {
    let s = Complex::new(1.25_f64, -0.5);
    let mut out = [Complex::ZERO; 9];
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(9, 1e-12_f64).unwrap()];
    nufft1(&[0.0], &[s], Sign::Minus, 1e-12, &mut out, &mut sc).unwrap();
    for o in out {
        assert!((o.re - s.re).abs() < 1e-10 && (o.im - s.im).abs() < 1e-10);
    }
}

/// Rounded shifts obey the input-error bound in D4.4, not a bit-equality rule.
#[test]
fn periodicity_gives_same_result() {
    rounded_periodicity::<f64>(1e-10);
    rounded_periodicity::<f32>(1e-5);
}

/// Powers of two make the product m * tau exact; only tau and the sum are rounded.
#[cfg(test)]
fn rounded_periodicity<T: Float>(eps: f64) {
    let tau = T::from_f64(core::f64::consts::TAU);
    let points = [
        T::from_f64(0.3),
        T::from_f64(1.1),
        T::ZERO,
        -tau / T::from_f64(2.0),
        tau / T::from_f64(2.0),
    ];
    let strengths = cplx::<T>(&[0.5, 0.25, -1.0, 2.0, 1.0, 0.0, 0.0, 0.5, -0.25, -0.5]);
    let scale = l1(&strengths);
    let reference_points: Vec<f64> = points.iter().map(|x| x.to_f64()).collect();
    let reference_strengths: Vec<_> = strengths
        .iter()
        .map(|c| Complex::new(c.re.to_f64(), c.im.to_f64()))
        .collect();
    for turns in [-1024.0, -1.0, 0.0, 1.0, 1024.0] {
        let shift = T::from_f64(turns) * tau;
        let moved: Vec<T> = points
            .iter()
            .enumerate()
            .map(|(j, &x)| x + if j % 2 == 0 { shift } else { -shift })
            .collect();
        let reference_moved: Vec<f64> = moved.iter().map(|x| x.to_f64()).collect();
        // d_j >= |fl(x_j + m_j*tau) - x_j - m_j*2*pi|; see dod.md.
        let weighted_error: f64 = points
            .iter()
            .zip(&strengths)
            .map(|(&x, c)| {
                let delta = if turns == 0.0 {
                    0.0
                } else {
                    T::EPSILON.to_f64() * (x.to_f64().abs() + 2.0 * shift.to_f64().abs())
                };
                c.re.to_f64().hypot(c.im.to_f64()) * delta
            })
            .sum();
        for n in [1, 8, 9] {
            for sign in [Sign::Plus, Sign::Minus] {
                let mut a = vec![Complex::ZERO; n];
                let mut b = a.clone();
                let mut da = vec![Complex::ZERO; n];
                let mut db = da.clone();
                let tolerance = T::from_f64(eps);
                let mut scratch = vec![Complex::ZERO; nufft_scratch_len(n, tolerance).unwrap()];
                nufft1(&points, &strengths, sign, tolerance, &mut a, &mut scratch).unwrap();
                nufft1(&moved, &strengths, sign, tolerance, &mut b, &mut scratch).unwrap();
                nudft1_direct(&reference_points, &reference_strengths, sign, &mut da).unwrap();
                nudft1_direct(&reference_moved, &reference_strengths, sign, &mut db).unwrap();
                // Keep the original per-transform tolerance; no representation term here.
                assert!(gap(&a, &da) <= eps * scale, "base: {turns} {n} {sign:?}");
                assert!(
                    gap(&b, &db) <= eps * scale,
                    "shift: {turns} {n} {sign:?}, error={} limit={}",
                    gap(&b, &db),
                    eps * scale
                );
                for (i, (x, y)) in a.iter().zip(&b).enumerate() {
                    let k = (f64::from(u32::try_from(i).unwrap())
                        - f64::from(u32::try_from(n / 2).unwrap()))
                    .abs();
                    let bound = 2.0 * eps * scale + k * weighted_error;
                    assert!(
                        (x.re.to_f64() - y.re.to_f64()).abs() <= bound
                            && (x.im.to_f64() - y.im.to_f64()).abs() <= bound,
                        "rounded periodicity: {turns} {n} {sign:?} k={k} bound={bound}"
                    );
                }
            }
        }
    }
}

#[test]
fn direct_sums_agree_with_each_other_for_one_point() {
    let s = [Complex::new(2.0_f64, 1.0)];
    let mut o1 = [Complex::ZERO; 5];
    nudft1_direct(&[0.7], &s, Sign::Plus, &mut o1).unwrap();
    let mut o2 = [Complex::ZERO; 1];
    let modes = [Complex::new(1.0, 0.0); 5];
    nudft2_direct(&[0.7], &modes, Sign::Plus, &mut o2).unwrap();
    let want = (0..5)
        .map(|i| f64::from(i) - 2.0)
        .map(|k| (k * 0.7).cos())
        .sum::<f64>();
    assert!((o2[0].re - want).abs() < 1e-12);
}

#[test]
fn polar_edges() {
    let z = ComplexVariance {
        re: 0.0_f64,
        im: 0.0,
        covariance: 0.0,
    };
    assert!(matches!(
        polar(Complex::new(0.0, 0.0), z),
        Err(Error::InvalidInput { name: "value", .. })
    ));
    let neg = ComplexVariance {
        re: -1.0_f64,
        im: 0.0,
        covariance: 0.0,
    };
    assert!(matches!(
        polar(Complex::new(1.0, 1.0), neg),
        Err(Error::InvalidInput {
            name: "variance",
            ..
        })
    ));
    let nan = ComplexVariance {
        re: f64::NAN,
        im: 0.0,
        covariance: 0.0,
    };
    assert!(matches!(
        polar(Complex::new(1.0, 1.0), nan),
        Err(Error::InvalidInput {
            name: "variance",
            ..
        })
    ));
    let p = polar(Complex::new(-3.0, 4.0), z).unwrap();
    assert!((p.amplitude - 5.0).abs() < 1e-15 && p.amplitude_std_dev == 0.0);
}

/// Largest finite strengths: a correct result or an error, never `Ok` with a non-finite output.
#[test]
fn finite_extreme_strengths_never_give_ok_with_nan() {
    let big = Complex::new(f64::MAX, 0.0);
    let mut out = [Complex::ZERO; 4];
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(4, 1e-6_f64).unwrap()];
    let r = nufft1(
        &[0.1, 0.2],
        &[big, big],
        Sign::Plus,
        1e-6,
        &mut out,
        &mut sc,
    );
    assert!(
        matches!(r, Err(Error::Overflow { function: "nufft1" })),
        "{r:?} {out:?}"
    );
}

/// The same for f32.
#[test]
fn finite_extreme_strengths_never_give_ok_with_nan_f32() {
    let big = Complex::new(f32::MAX, 0.0);
    let mut out = [Complex::ZERO; 4];
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(4, 1e-4_f32).unwrap()];
    let r = nufft1(
        &[0.1_f32, 0.2],
        &[big, big],
        Sign::Plus,
        1e-4,
        &mut out,
        &mut sc,
    );
    assert!(
        matches!(r, Err(Error::Overflow { function: "nufft1" })),
        "{r:?} {out:?}"
    );
}

/// A point of 1e300: the fast result must match the direct sum (libm reduction).
#[test]
fn very_large_point_matches_direct_sum() {
    let s = [Complex::new(1.0_f64, 0.0)];
    let mut fast = [Complex::ZERO; 4];
    let mut direct = fast;
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(4, 1e-6_f64).unwrap()];
    nudft1_direct(&[1e300], &s, Sign::Plus, &mut direct).unwrap();
    nufft1(&[1e300], &s, Sign::Plus, 1e-6, &mut fast, &mut sc).unwrap();
    for (a, b) in fast.iter().zip(direct) {
        assert!(
            (a.re - b.re).abs() < 1e-5 && (a.im - b.im).abs() < 1e-5,
            "{a:?} {b:?}"
        );
    }
}

/// The direct sum with a point of `f64::MAX`: k times the point overflows.
#[test]
fn direct_sum_never_gives_ok_with_nan() {
    let mut out = [Complex::ZERO; 4];
    let r = nudft1_direct(&[f64::MAX], &[Complex::new(1.0, 0.0)], Sign::Plus, &mut out);
    assert!(
        matches!(
            r,
            Err(Error::Overflow {
                function: "nudft1_direct"
            })
        ),
        "{r:?} {out:?}"
    );
}

/// No fresh polar input is a fixture input.
#[test]
fn fresh_polar_inputs_are_not_fixture_inputs() {
    let fixture: Vec<Vec<f64>> = common::rows("polar")
        .iter()
        .map(|r| vec![r.args[0].parse().unwrap(), r.args[1].parse().unwrap()])
        .collect();
    for r in fresh_rows().iter().filter(|r| r.name == "polar") {
        assert!(!fixture.contains(&r.points), "{:?}", r.points);
    }
}

// ---- F5: the statements that the first SVERIF run skipped ----

/// A fixed pseudo-random stream (not a fixture): a linear congruential step, value in [0, 1).
#[cfg(test)]
fn stream(seed: u64, n: usize) -> Vec<f64> {
    let mut s = seed;
    (0..n)
        .map(|_| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            f64::from(u32::try_from(s >> 32).unwrap_or(0)) / 4_294_967_296.0
        })
        .collect()
}

/// Points in [-3, 3) and strengths with parts in [-1, 1).
#[cfg(test)]
fn case(seed: u64, n: usize) -> (Vec<f64>, Vec<Complex<f64>>) {
    let p = stream(seed, n).iter().map(|v| 6.0 * v - 3.0).collect();
    let c = stream(seed + 1, 2 * n)
        .chunks_exact(2)
        .map(|v| Complex::new(2.0 * v[0] - 1.0, 2.0 * v[1] - 1.0))
        .collect();
    (p, c)
}

#[cfg(test)]
fn l1<T: Float>(c: &[Complex<T>]) -> f64 {
    c.iter()
        .map(|v| v.re.to_f64().hypot(v.im.to_f64()))
        .sum::<f64>()
}

#[cfg(test)]
fn gap<T: Float>(a: &[Complex<T>], b: &[Complex<f64>]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x.re.to_f64() - y.re).hypot(x.im.to_f64() - y.im))
        .fold(0.0, f64::max)
}

#[cfg(test)]
fn run1(p: &[f64], c: &[Complex<f64>], eps: f64, n: usize) -> Vec<Complex<f64>> {
    let mut out = vec![Complex::ZERO; n];
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(2 * n + 1, eps).unwrap()];
    nufft1(p, c, Sign::Plus, eps, &mut out, &mut sc).unwrap();
    out
}

#[cfg(test)]
fn direct(p: &[f64], c: &[Complex<f64>], sign: Sign, n: usize) -> Vec<Complex<f64>> {
    let mut out = vec![Complex::ZERO; n];
    nudft1_direct(p, c, sign, &mut out).unwrap();
    out
}

/// D2.5: the error of `nufft1` is not above `eps` (scaled by the sum of the strengths).
#[test]
fn eps_table_f64_and_f32() {
    let (p, c) = case(7, 60);
    let want = direct(&p, &c, Sign::Plus, 32);
    let scale = l1(&c);
    for eps in [1e-1, 1e-3, 1e-6, 1e-9, 1e-12] {
        let err = gap(&run1(&p, &c, eps, 32), &want) / scale;
        assert!(err <= eps, "f64 eps {eps} err {err}");
    }
    let p32: Vec<f32> = p.iter().map(|&v| f32::from_f64(v)).collect();
    let c32: Vec<Complex<f32>> = c
        .iter()
        .map(|v| Complex::new(f32::from_f64(v.re), f32::from_f64(v.im)))
        .collect();
    let back: Vec<f64> = p32.iter().map(|&v| f64::from(v)).collect();
    let cb: Vec<Complex<f64>> = c32
        .iter()
        .map(|v| Complex::new(f64::from(v.re), f64::from(v.im)))
        .collect();
    let want32 = direct(&back, &cb, Sign::Plus, 32);
    for eps in [1e-1_f32, 1e-3, 1e-5] {
        let mut out = vec![Complex::ZERO; 32];
        let mut sc = vec![Complex::ZERO; nufft_scratch_len(32, eps).unwrap()];
        nufft1(&p32, &c32, Sign::Plus, eps, &mut out, &mut sc).unwrap();
        let err = gap(&out, &want32) / l1(&cb);
        assert!(err <= f64::from(eps), "f32 eps {eps} err {err}");
    }
}

/// D4.10: the error does not grow when `eps` gets smaller.
#[test]
fn error_is_monotone_in_eps() {
    let (p, c) = case(11, 60);
    let want = direct(&p, &c, Sign::Minus, 32);
    let mut last = f64::INFINITY;
    for eps in [1e-1, 1e-3, 1e-6, 1e-9, 1e-12] {
        let mut out = vec![Complex::ZERO; 32];
        let mut sc = vec![Complex::ZERO; nufft_scratch_len(32, eps).unwrap()];
        nufft1(&p, &c, Sign::Minus, eps, &mut out, &mut sc).unwrap();
        let err = gap(&out, &want);
        assert!(
            err <= last * 1.000_000_1 + 1e-15,
            "eps {eps}: {err} > {last}"
        );
        last = err;
    }
}

#[cfg(test)]
fn same_bits<T: Float>(a: &[Complex<T>], b: &[Complex<T>]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            x.re.to_f64().to_bits() == y.re.to_f64().to_bits()
                && x.im.to_f64().to_bits() == y.im.to_f64().to_bits()
        })
}

/// D2.8 and D2.9: `nufft1_u` and `nufft2_u` keep the value bits; the variance matches the direct sum.
#[test]
fn u_forms_keep_bits_and_match_direct_variance() {
    let (p, c) = case(13, 40);
    let eps = 1e-9;
    let n = 16;
    let sd = [Complex::new(0.3, 0.2)];
    let std_dev = InputStdDev {
        strengths: &sd,
        points: &[0.0],
    };
    let mut sc = vec![Complex::ZERO; 4 * nufft_scratch_len(2 * n + 1, eps).unwrap()];
    let mut out = vec![Complex::ZERO; n];
    let mut var = vec![ComplexVariance::ZERO; n];
    nufft1_u(
        &p,
        &c,
        std_dev,
        Sign::Plus,
        eps,
        &mut out,
        &mut var,
        &mut sc,
    )
    .unwrap();
    assert!(same_bits(&out, &run1(&p, &c, eps, n)));
    let mut dout = vec![Complex::ZERO; n];
    let mut dvar = vec![ComplexVariance::ZERO; n];
    nudft1_direct_u(&p, &c, std_dev, Sign::Plus, &mut dout, &mut dvar).unwrap();
    let scale = 40.0 * (0.3_f64 * 0.3 + 0.2 * 0.2);
    for (a, b) in var.iter().zip(&dvar) {
        for (x, y) in [(a.re, b.re), (a.im, b.im), (a.covariance, b.covariance)] {
            assert!((x - y).abs() <= eps * scale, "{x} {y}");
        }
        assert!(a.re * a.im >= a.covariance * a.covariance - 1e-12, "D4.12");
    }
    let modes = &c[..n];
    let mut sc2 = vec![Complex::ZERO; 4 * nufft_scratch_len(2 * n + 1, eps).unwrap()];
    let mut plain = vec![Complex::ZERO; p.len()];
    nufft2(&p, modes, Sign::Plus, eps, &mut plain, &mut sc2).unwrap();
    let mut o2 = vec![Complex::ZERO; p.len()];
    let mut v2 = vec![ComplexVariance::ZERO; p.len()];
    let sd2 = InputStdDev {
        strengths: &sd,
        points: &[0.0],
    };
    nufft2_u(&p, modes, sd2, Sign::Plus, eps, &mut o2, &mut v2, &mut sc2).unwrap();
    assert!(same_bits(&plain, &o2));
}

/// D3.18 and D4.11: the edges of `std_dev`, zero gives zero, doubling gives four times.
#[test]
fn std_dev_edges_and_scaling() {
    let (p, c) = case(17, 10);
    let n = 8;
    let mut sc = vec![Complex::ZERO; 4 * nufft_scratch_len(n, 1e-6_f64).unwrap()];
    let mut out = vec![Complex::ZERO; n];
    let mut var = vec![ComplexVariance::ZERO; n];
    let mut call = |sd: &[Complex<f64>], v: &mut [ComplexVariance<f64>]| {
        let s = InputStdDev {
            strengths: sd,
            points: &[0.0],
        };
        nufft1_u(&p, &c, s, Sign::Plus, 1e-6, &mut out, v, &mut sc)
    };
    for bad in [-0.1, f64::NAN, f64::INFINITY] {
        let e = call(&[Complex::new(bad, 0.1)], &mut var);
        assert!(
            matches!(
                e,
                Err(Error::InvalidInput {
                    name: "std_dev",
                    ..
                })
            ),
            "{bad} {e:?}"
        );
    }
    let e = call(&[Complex::new(0.1, 0.1); 3], &mut var);
    assert!(
        matches!(
            e,
            Err(Error::Length {
                name: "std_dev",
                ..
            })
        ),
        "{e:?}"
    );
    call(&[Complex::new(0.0, 0.0)], &mut var).unwrap();
    assert!(
        var.iter()
            .all(|v| v.re == 0.0 && v.im == 0.0 && v.covariance == 0.0)
    );
    call(&[Complex::new(0.1, 0.2)], &mut var).unwrap();
    let one = var.clone();
    call(&[Complex::new(0.2, 0.4)], &mut var).unwrap();
    for (a, b) in one.iter().zip(&var) {
        assert!((4.0 * a.re - b.re).abs() <= 1e-9 * b.re.abs().max(1e-12));
        assert!((4.0 * a.im - b.im).abs() <= 1e-9 * b.im.abs().max(1e-12));
    }
}

/// Require a validation failure to name its exact input argument.
#[cfg(test)]
fn assert_invalid_argument(result: Result<(), Error>, argument: &str) {
    assert!(
        matches!(result, Err(Error::InvalidInput { name, .. }) if name == argument),
        "{result:?}"
    );
}

/// D3.1: a NaN in strengths or in modes gives `InvalidInput`.
#[test]
fn nan_in_values_is_invalid_input() {
    let nan = Complex::new(f64::NAN, 0.0);
    let mut out = [Complex::ZERO; 4];
    let mut sc = vec![Complex::ZERO; 4096];
    let e = nufft1(&[0.5], &[nan], Sign::Plus, 1e-6, &mut out, &mut sc);
    assert_invalid_argument(e, "strengths");
    let mut o1 = [Complex::ZERO; 1];
    let e = nufft2(&[0.5], &[nan; 4], Sign::Plus, 1e-6, &mut o1, &mut sc);
    assert_invalid_argument(e, "modes");
    let e = nufft1_2d(
        &[[0.5, 0.5]],
        &[nan],
        [2, 2],
        Sign::Plus,
        1e-6,
        &mut out,
        &mut sc,
    );
    assert_invalid_argument(e, "strengths");
    let e = nufft1_3d(
        &[[0.5; 3]],
        &[nan],
        [2, 2, 2],
        Sign::Plus,
        1e-6,
        &mut [Complex::ZERO; 8],
        &mut sc,
    );
    assert_invalid_argument(e, "strengths");
    let e = nufft2_2d(
        &[[0.5, 0.5]],
        &[nan; 4],
        [2, 2],
        Sign::Plus,
        1e-6,
        &mut o1,
        &mut sc,
    );
    assert_invalid_argument(e, "modes");
    let e = nufft2_3d(
        &[[0.5; 3]],
        &[nan; 8],
        [2, 2, 2],
        Sign::Plus,
        1e-6,
        &mut o1,
        &mut sc,
    );
    assert_invalid_argument(e, "modes");
}

#[cfg(test)]
fn setup(count: usize, mode_order: ModeOrder) -> BatchSetup<f64> {
    BatchSetup {
        count,
        sign: Sign::Plus,
        eps: 1e-9,
        mode_order,
    }
}

/// D2.6, D3.20: batch results equal single calls; the edges of `count` and `out`.
#[test]
fn batch_equals_single_calls_and_edges() {
    let (p, c) = case(19, 20);
    let n = 12;
    let count = 3;
    let strengths: Vec<Complex<f64>> = (0..count)
        .flat_map(|k| {
            c.iter().map(move |v| {
                Complex::new(v.re * f64::from(u32::try_from(k + 1).unwrap_or(1)), v.im)
            })
        })
        .collect();
    let mut order = vec![0_usize; p.len()];
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(n, 1e-9_f64).unwrap()];
    let mut out = vec![Complex::ZERO; count * n];
    nufft1_batch(
        &p,
        &strengths,
        setup(count, ModeOrder::Rising),
        &mut out,
        Memory {
            order: &mut order,
            scratch: &mut sc,
        },
    )
    .unwrap();
    for k in 0..count {
        let one = run1(&p, &strengths[k * 20..(k + 1) * 20], 1e-9, n);
        let err = gap(&out[k * n..(k + 1) * n], &one);
        assert!(
            err <= 1e-9 * l1(&strengths[k * 20..(k + 1) * 20]),
            "vector {k}: {err}"
        );
    }
    // count 1 equals a single call
    let mut one_out = vec![Complex::ZERO; n];
    nufft1_batch(
        &p,
        &c,
        setup(1, ModeOrder::Rising),
        &mut one_out,
        Memory {
            order: &mut order,
            scratch: &mut sc,
        },
    )
    .unwrap();
    assert!(gap(&one_out, &run1(&p, &c, 1e-9, n)) <= 1e-9 * l1(&c));
    // count 0
    let e = nufft1_batch(
        &p,
        &c,
        setup(0, ModeOrder::Rising),
        &mut out,
        Memory {
            order: &mut order,
            scratch: &mut sc,
        },
    );
    assert!(
        matches!(e, Err(Error::InvalidInput { name: "count", .. })),
        "{e:?}"
    );
    // out length not a multiple of count
    let e = nufft1_batch(
        &p,
        &strengths,
        setup(count, ModeOrder::Rising),
        &mut out[..count * n - 1],
        Memory {
            order: &mut order,
            scratch: &mut sc,
        },
    );
    assert!(matches!(e, Err(Error::Length { name: "out", .. })), "{e:?}");
}

/// D2.6: `nufft2_batch` equals `nufft2` for each vector.
#[test]
fn batch2_equals_single_calls() {
    let (p, c) = case(19, 20);
    let n = 12;
    let count = 3;
    let mut order = vec![0_usize; p.len()];
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(n, 1e-9_f64).unwrap()];
    let modes: Vec<Complex<f64>> = c.iter().cycle().take(count * n).copied().collect();
    let mut o2 = vec![Complex::ZERO; count * p.len()];
    nufft2_batch(
        &p,
        &modes,
        setup(count, ModeOrder::Rising),
        &mut o2,
        Memory {
            order: &mut order,
            scratch: &mut sc,
        },
    )
    .unwrap();
    for k in 0..count {
        let mut single = vec![Complex::ZERO; p.len()];
        nufft2(
            &p,
            &modes[k * n..(k + 1) * n],
            Sign::Plus,
            1e-9,
            &mut single,
            &mut sc,
        )
        .unwrap();
        assert!(
            gap(&o2[k * p.len()..(k + 1) * p.len()], &single)
                <= 1e-9 * l1(&modes[k * n..(k + 1) * n])
        );
    }
}

/// D2.7, D4.8: a plan run is close to `nufft1`/`nufft2`; two runs give the same bits.
#[test]
fn plan_matches_single_calls_and_is_deterministic() {
    let (p, c) = case(23, 20);
    let n = 12;
    let mut order = vec![0_usize; p.len()];
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(n, 1e-9_f64).unwrap()];
    let mut pl = Plan1::new(n, 1e-9, Sign::Plus, ModeOrder::Rising, &mut order, &mut sc).unwrap();
    pl.set_points(&p).unwrap();
    let mut a = vec![Complex::ZERO; n];
    let mut b = vec![Complex::ZERO; n];
    pl.execute1(&c, &mut a).unwrap();
    pl.execute1(&c, &mut b).unwrap();
    assert!(same_bits(&a, &b));
    assert!(gap(&a, &run1(&p, &c, 1e-9, n)) <= 1e-9 * l1(&c));
    let modes = &c[..n];
    let mut x = vec![Complex::ZERO; p.len()];
    let mut y = vec![Complex::ZERO; p.len()];
    pl.execute2(modes, &mut x).unwrap();
    pl.execute2(modes, &mut y).unwrap();
    assert!(same_bits(&x, &y));
    let mut single = vec![Complex::ZERO; p.len()];
    let mut sc2 = vec![Complex::ZERO; nufft_scratch_len(n, 1e-9_f64).unwrap()];
    nufft2(&p, modes, Sign::Plus, 1e-9, &mut single, &mut sc2).unwrap();
    assert!(gap(&x, &single) <= 1e-9 * l1(modes));
}

/// D4.1, D4.2, D4.3, D4.6, D4.7: linearity, adjoint, shift, mode 0, point order.
#[test]
fn transform_properties() {
    let (p, x) = case(29, 30);
    let (_, y) = case(31, 30);
    let n = 16;
    let eps = 1e-9;
    let tol = 20.0 * eps * l1(&x).max(l1(&y));
    // linearity with a complex a and a real b
    let (a, b) = (Complex::new(0.7, -0.4), Complex::new(1.3, 0.0));
    let mix: Vec<Complex<f64>> = x.iter().zip(&y).map(|(u, v)| a * *u + b * *v).collect();
    let (fx, fy) = (run1(&p, &x, eps, n), run1(&p, &y, eps, n));
    let want: Vec<Complex<f64>> = fx.iter().zip(&fy).map(|(u, v)| a * *u + b * *v).collect();
    assert!(gap(&run1(&p, &mix, eps, n), &want) <= 3.0 * tol);
    // adjoint: <T1 x, w> = <x, T2 w> with the opposite sign
    let w = &y[..n];
    let mut t2 = vec![Complex::ZERO; p.len()];
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(2 * n + 1, eps).unwrap()];
    nufft2(&p, w, Sign::Minus, eps, &mut t2, &mut sc).unwrap();
    let (mut lhs, mut rhs) = ((0.0, 0.0), (0.0, 0.0));
    for (f, v) in fx.iter().zip(w) {
        lhs.0 += f.re * v.re + f.im * v.im;
        lhs.1 += f.re * v.im - f.im * v.re;
    }
    for (xj, t) in x.iter().zip(&t2) {
        rhs.0 += xj.re * t.re + xj.im * t.im;
        rhs.1 += xj.re * t.im - xj.im * t.re;
    }
    let bound = 20.0 * eps * l1(&x) * l1(w);
    assert!(
        (lhs.0 - rhs.0).abs() <= bound && (lhs.1 - rhs.1).abs() <= bound,
        "{lhs:?} {rhs:?}"
    );
    // shift: mode k gets exp(i k d)
    let d = 0.3;
    let moved: Vec<f64> = p.iter().map(|v| v + d).collect();
    let fm = run1(&moved, &x, eps, n);
    for (i, (m, f)) in fm.iter().zip(&fx).enumerate() {
        let k =
            f64::from(u32::try_from(i).unwrap_or(0)) - f64::from(u32::try_from(n / 2).unwrap_or(0));
        let rot = Complex::new((k * d).cos(), (k * d).sin());
        let w2 = rot * *f;
        assert!((m.re - w2.re).hypot(m.im - w2.im) <= tol, "mode {k}");
    }
    // mode 0 is the sum of the strengths
    let sum = x.iter().fold(Complex::ZERO, |s, v| s + *v);
    let m0 = fx[n / 2];
    assert!((m0.re - sum.re).hypot(m0.im - sum.im) <= tol);
    // point order does not matter
    let rp: Vec<f64> = p.iter().rev().copied().collect();
    let rx: Vec<Complex<f64>> = x.iter().rev().copied().collect();
    assert!(gap(&run1(&rp, &rx, eps, n), &fx) <= tol);
}

/// D4.14: `polar` properties.
#[test]
fn polar_properties() {
    let var = ComplexVariance {
        re: 0.01,
        im: 0.02,
        covariance: 0.005,
    };
    for (re, im) in [
        (1.0, 2.0),
        (-3.0, 0.5),
        (-1.0, -1.0),
        (0.5, -4.0),
        (-2.0, 0.0),
    ] {
        let base = polar(Complex::new(re, im), var).unwrap();
        assert!(base.amplitude >= 0.0);
        assert!(base.phase > -core::f64::consts::PI && base.phase <= core::f64::consts::PI);
        let scaled = polar(Complex::new(5.0 * re, 5.0 * im), var).unwrap();
        assert!((scaled.amplitude - 5.0 * base.amplitude).abs() <= 1e-12 * scaled.amplitude);
        assert!((scaled.phase - base.phase).abs() <= 1e-12);
    }
}

/// D4.4: bit equality is justified when reduction gives identical coordinate bits.
#[test]
fn periodicity_preserves_output_bits() {
    // Retain the original rounded-input regression under the derived comparison bound.
    rounded_periodicity::<f64>(1e-10);
    let tau = core::f64::consts::TAU;
    let points = [tau / 4.0, -tau / 2.0, 0.0];
    let moved = [points[0] + tau, points[1] - tau, tau];
    for (x, y) in points.iter().zip(moved) {
        assert_ne!(x.to_bits(), y.to_bits());
        assert_eq!((x % tau).to_bits(), (y % tau).to_bits());
    }
    let strengths = [
        Complex::new(0.5, 0.25),
        Complex::new(-1.0, 2.0),
        Complex::new(1.0, 0.0),
    ];
    for n in [1, 8, 9] {
        for sign in [Sign::Plus, Sign::Minus] {
            let mut a = vec![Complex::ZERO; n];
            let mut b = a.clone();
            let mut scratch = vec![Complex::ZERO; nufft_scratch_len(n, 1e-12_f64).unwrap()];
            nufft1(&points, &strengths, sign, 1e-12, &mut a, &mut scratch).unwrap();
            nufft1(&moved, &strengths, sign, 1e-12, &mut b, &mut scratch).unwrap();
            assert!(same_bits(&a, &b), "D4.4: {n} {sign:?}: {a:?} != {b:?}");
        }
    }
}

// ---- F5 round 2: the Rust numerical proof (D1.9, D2.8-D2.10, D2.14, D3.1, D3.2, D3.6, D3.8, D3.22, D4.11, D4.15) ----

/// Strengths for the matrix tests: a fixed stream, converted to `T`.
#[cfg(test)]
fn mc<T: Float>(seed: u64, n: usize) -> Vec<Complex<T>> {
    let v = stream(seed, 2 * n);
    v.chunks_exact(2)
        .map(|w| Complex::new(T::from_f64(2.0 * w[0] - 1.0), T::from_f64(2.0 * w[1] - 1.0)))
        .collect()
}

/// Points in [-3, 3) as `T`.
#[cfg(test)]
fn mp<T: Float>(seed: u64, n: usize) -> Vec<T> {
    stream(seed, n)
        .iter()
        .map(|v| T::from_f64(6.0 * v - 3.0))
        .collect()
}

/// Positive standard uncertainties.
#[cfg(test)]
fn msd<T: Float>(seed: u64, n: usize, k: f64) -> Vec<Complex<T>> {
    let v = stream(seed, 2 * n);
    v.chunks_exact(2)
        .map(|w| Complex::new(T::from_f64(k * (0.1 + w[0])), T::from_f64(k * (0.1 + w[1]))))
        .collect()
}

/// Every public function and every `Plan1` method, in one precision.
#[cfg(test)]
fn matrix_line<T: Float>(eps: T) {
    let n = 12;
    let m = 7;
    let p = mp::<T>(3, m);
    let c = mc::<T>(4, m);
    let modes = mc::<T>(5, n);
    let sd = msd::<T>(6, m, 0.01);
    let psd = vec![T::from_f64(0.01); m];
    let isd = InputStdDev {
        strengths: &sd,
        points: &psd,
    };
    let sdm = msd::<T>(15, n, 0.01);
    let isd2 = InputStdDev {
        strengths: &sdm,
        points: &psd,
    };
    let mut o = vec![Complex::ZERO; n];
    let mut v = vec![ComplexVariance::ZERO; n];
    let mut ot = vec![Complex::ZERO; m];
    let mut vt = vec![ComplexVariance::ZERO; m];
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(2 * n + 1, eps).unwrap()];
    let sg = Sign::Plus;
    nufft1(&p, &c, sg, eps, &mut o, &mut sc).unwrap();
    nufft1_u(&p, &c, isd, sg, eps, &mut o, &mut v, &mut sc).unwrap();
    nufft2(&p, &modes, sg, eps, &mut ot, &mut sc).unwrap();
    nufft2_u(&p, &modes, isd2, sg, eps, &mut ot, &mut vt, &mut sc).unwrap();
    nudft1_direct(&p, &c, sg, &mut o).unwrap();
    nudft1_direct_u(&p, &c, isd, sg, &mut o, &mut v).unwrap();
    nudft2_direct(&p, &modes, sg, &mut ot).unwrap();
    let r = polar(
        Complex::new(T::ONE, T::ONE),
        ComplexVariance {
            re: T::ONE,
            im: T::ONE,
            covariance: T::ZERO,
        },
    )
    .unwrap();
    assert!(r.amplitude.to_f64() > 1.0);
}

#[cfg(test)]
fn matrix_grid<T: Float>(eps: T) {
    let m = 7;
    let p = mp::<T>(3, m);
    let sg = Sign::Plus;
    // grids
    let sh2 = [4usize, 3];
    let sh3 = [3usize, 2, 2];
    let p2: Vec<[T; 2]> = p
        .chunks(2)
        .filter(|w| w.len() == 2)
        .map(|w| [w[0], w[1]])
        .collect();
    let c2 = mc::<T>(7, p2.len());
    let p3: Vec<[T; 3]> = p
        .chunks(3)
        .filter(|w| w.len() == 3)
        .map(|w| [w[0], w[1], w[2]])
        .collect();
    let c3 = mc::<T>(8, p3.len());
    let g2 = GridStdDev {
        strengths: &msd::<T>(9, p2.len(), 0.01),
        points: &vec![[T::from_f64(0.01); 2]; p2.len()],
    };
    let g3 = GridStdDev {
        strengths: &msd::<T>(9, p3.len(), 0.01),
        points: &vec![[T::from_f64(0.01); 3]; p3.len()],
    };
    let mut o2 = vec![Complex::ZERO; 12];
    let mut v2 = vec![ComplexVariance::ZERO; 12];
    let mut s2 = vec![Complex::ZERO; nufft_grid_scratch_len(sh2, eps).unwrap()];
    nufft1_2d(&p2, &c2, sh2, sg, eps, &mut o2, &mut s2).unwrap();
    nufft1_2d_u(&p2, &c2, sh2, g2, sg, eps, (&mut o2, &mut v2), &mut s2).unwrap();
    let m2 = mc::<T>(10, 12);
    let mut ot2 = vec![Complex::ZERO; p2.len()];
    let mut vt2 = vec![ComplexVariance::ZERO; p2.len()];
    let g2m = GridStdDev {
        strengths: &msd::<T>(11, 12, 0.01),
        points: &vec![[T::from_f64(0.01); 2]; p2.len()],
    };
    nufft2_2d(&p2, &m2, sh2, sg, eps, &mut ot2, &mut s2).unwrap();
    nufft2_2d_u(&p2, &m2, sh2, g2m, sg, eps, (&mut ot2, &mut vt2), &mut s2).unwrap();
    let mut o3 = vec![Complex::ZERO; 12];
    let mut v3 = vec![ComplexVariance::ZERO; 12];
    let mut s3 = vec![Complex::ZERO; nufft_grid_scratch_len(sh3, eps).unwrap()];
    nufft1_3d(&p3, &c3, sh3, sg, eps, &mut o3, &mut s3).unwrap();
    nufft1_3d_u(&p3, &c3, sh3, g3, sg, eps, (&mut o3, &mut v3), &mut s3).unwrap();
    let m3 = mc::<T>(12, 12);
    let mut ot3 = vec![Complex::ZERO; p3.len()];
    let mut vt3 = vec![ComplexVariance::ZERO; p3.len()];
    let g3m = GridStdDev {
        strengths: &msd::<T>(13, 12, 0.01),
        points: &vec![[T::from_f64(0.01); 3]; p3.len()],
    };
    nufft2_3d(&p3, &m3, sh3, sg, eps, &mut ot3, &mut s3).unwrap();
    nufft2_3d_u(&p3, &m3, sh3, g3m, sg, eps, (&mut ot3, &mut vt3), &mut s3).unwrap();
}

#[cfg(test)]
fn matrix_t3<T: Float>(eps: T) {
    let m = 7;
    let p = mp::<T>(3, m);
    let c = mc::<T>(4, m);
    let sd = msd::<T>(6, m, 0.01);
    let sg = Sign::Plus;
    // type 3
    let t1: Vec<[T; 1]> = mp::<T>(14, 5).iter().map(|x| [*x]).collect();
    let q1: Vec<[T; 1]> = p.iter().map(|x| [*x]).collect();
    let mut s = vec![Complex::ZERO; nufft3_scratch_len(&q1, &t1, eps).unwrap()];
    let mut o5 = vec![Complex::ZERO; 5];
    let mut v5 = vec![ComplexVariance::ZERO; 5];
    nufft3(&q1, &c, &t1, sg, eps, &mut o5, &mut s).unwrap();
    let g1 = GridStdDev {
        strengths: &sd,
        points: &vec![[T::from_f64(0.01); 1]; m],
    };
    nufft3_u(&q1, &c, &t1, g1, sg, eps, (&mut o5, &mut v5), &mut s).unwrap();
}

#[cfg(test)]
fn matrix_plan<T: Float>(eps: T) {
    let n = 12;
    let m = 7;
    let p = mp::<T>(3, m);
    let c = mc::<T>(4, m);
    let modes = mc::<T>(5, n);
    let sd = msd::<T>(6, m, 0.01);
    let psd = vec![T::from_f64(0.01); m];
    let isd = InputStdDev {
        strengths: &sd,
        points: &psd,
    };
    let sdm = msd::<T>(15, n, 0.01);
    let isd2 = InputStdDev {
        strengths: &sdm,
        points: &psd,
    };
    let mut o = vec![Complex::ZERO; n];
    let mut v = vec![ComplexVariance::ZERO; n];
    let mut ot = vec![Complex::ZERO; m];
    let mut vt = vec![ComplexVariance::ZERO; m];
    let sg = Sign::Plus;
    // plan and batch
    let mut order = vec![0usize; m];
    let mut psc = vec![Complex::ZERO; nufft_scratch_len(2 * n + 1, eps).unwrap()];
    let mut pl = Plan1::new(n, eps, sg, ModeOrder::Rising, &mut order, &mut psc).unwrap();
    pl.set_points(&p).unwrap();
    pl.execute1(&c, &mut o).unwrap();
    pl.execute1_u(&c, isd, &mut o, &mut v).unwrap();
    pl.execute2(&modes, &mut ot).unwrap();
    pl.execute2_u(&modes, isd2, &mut ot, &mut vt).unwrap();
}

#[cfg(test)]
fn matrix_batch<T: Float>(eps: T) {
    let n = 12;
    let m = 7;
    let p = mp::<T>(3, m);
    let c = mc::<T>(4, m);
    let modes = mc::<T>(5, n);
    let sd = msd::<T>(6, m, 0.01);
    let sdm = msd::<T>(15, n, 0.01);
    let mut o = vec![Complex::ZERO; n];
    let mut v = vec![ComplexVariance::ZERO; n];
    let mut ot = vec![Complex::ZERO; m];
    let mut vt = vec![ComplexVariance::ZERO; m];
    let sg = Sign::Plus;
    let zero = [T::ZERO];
    let bsd = InputStdDev {
        strengths: &sd,
        points: &zero,
    };
    let bsd2 = InputStdDev {
        strengths: &sdm,
        points: &zero,
    };
    let setup = BatchSetup {
        count: 1,
        sign: sg,
        eps,
        mode_order: ModeOrder::Rising,
    };
    let mut order = vec![0usize; m];
    let mut bsc = vec![Complex::ZERO; nufft_scratch_len(2 * n + 1, eps).unwrap()];
    nufft1_batch(
        &p,
        &c,
        setup,
        &mut o,
        Memory {
            order: &mut order,
            scratch: &mut bsc,
        },
    )
    .unwrap();
    nufft2_batch(
        &p,
        &modes,
        setup,
        &mut ot,
        Memory {
            order: &mut order,
            scratch: &mut bsc,
        },
    )
    .unwrap();
    nufft1_batch_u(
        &p,
        &c,
        bsd,
        setup,
        &mut o,
        &mut v,
        Memory {
            order: &mut order,
            scratch: &mut bsc,
        },
    )
    .unwrap();
    nufft2_batch_u(
        &p,
        &modes,
        bsd2,
        setup,
        &mut ot,
        &mut vt,
        Memory {
            order: &mut order,
            scratch: &mut bsc,
        },
    )
    .unwrap();
}

/// D1.9: the call matrix compiles and passes in f32 and f64.
#[test]
fn public_precision_matrix() {
    matrix_all(1e-9_f64);
    matrix_all(1e-5_f32);
}

#[cfg(test)]
fn vbits<T: Float>(a: &[Complex<T>], b: &[Complex<T>]) -> bool {
    a.iter().zip(b).all(|(x, y)| {
        x.re.to_f64().to_bits() == y.re.to_f64().to_bits()
            && x.im.to_f64().to_bits() == y.im.to_f64().to_bits()
    })
}

/// The largest variance component, as a scale.
#[cfg(test)]
fn vmax(v: &[ComplexVariance<f64>]) -> f64 {
    v.iter()
        .fold(0.0, |m, x| m.max(x.re).max(x.im).max(x.covariance.abs()))
}

/// Compare variances with a relative tolerance on the largest component.
#[cfg(test)]
fn vclose(a: &[ComplexVariance<f64>], b: &[ComplexVariance<f64>], rel: f64, what: &str) {
    let s = vmax(b).max(1e-300);
    for (x, y) in a.iter().zip(b) {
        for (u, w) in [(x.re, y.re), (x.im, y.im), (x.covariance, y.covariance)] {
            assert!((u - w).abs() <= rel * s, "{what}: {u} vs {w} (scale {s})");
        }
    }
}

#[cfg(test)]
fn um_t1(sign: Sign) {
    let (m, n) = (9, 16);
    let p = mp::<f64>(21, m);
    let c = mc::<f64>(22, m);
    let sd = msd::<f64>(24, m, 0.02);
    let sd2: Vec<_> = sd
        .iter()
        .map(|z| Complex::new(2.0 * z.re, 2.0 * z.im))
        .collect();
    let psd: Vec<f64> = stream(25, m).iter().map(|v| 0.01 * (0.1 + v)).collect();
    let psd2: Vec<f64> = psd.iter().map(|v| 2.0 * v).collect();
    let zs = vec![Complex::ZERO; m];
    let zp = vec![0.0; m];
    let eps = 1e-10;
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(2 * n + 1, eps).unwrap()];
    // type 1
    let mut plain = vec![Complex::ZERO; n];
    nufft1(&p, &c, sign, eps, &mut plain, &mut sc).unwrap();
    let run = |s: &[Complex<f64>], q: &[f64], sc: &mut [Complex<f64>]| {
        let mut o = vec![Complex::ZERO; n];
        let mut v = vec![ComplexVariance::ZERO; n];
        nufft1_u(
            &p,
            &c,
            InputStdDev {
                strengths: s,
                points: q,
            },
            sign,
            eps,
            &mut o,
            &mut v,
            sc,
        )
        .unwrap();
        (o, v)
    };
    let (o1, v1) = run(&sd, &psd, &mut sc);
    assert!(vbits(&o1, &plain), "nufft1_u value bits");
    let mut dv = vec![ComplexVariance::ZERO; n];
    let mut dout = vec![Complex::ZERO; n];
    nudft1_direct_u(
        &p,
        &c,
        InputStdDev {
            strengths: &sd,
            points: &psd,
        },
        sign,
        &mut dout,
        &mut dv,
    )
    .unwrap();
    assert!(vmax(&dv) > 0.0);
    vclose(&v1, &dv, 1e-6, "nufft1_u vs direct");
    let (_, vz) = run(&zs, &zp, &mut sc);
    assert!(
        vz.iter()
            .all(|x| x.re == 0.0 && x.im == 0.0 && x.covariance == 0.0),
        "zero"
    );
    let (_, v2) = run(&sd2, &psd2, &mut sc);
    let v4: Vec<_> = v1
        .iter()
        .map(|x| ComplexVariance {
            re: 4.0 * x.re,
            im: 4.0 * x.im,
            covariance: 4.0 * x.covariance,
        })
        .collect();
    vclose(&v2, &v4, 1e-9, "doubled");
}

#[cfg(test)]
fn um_plan(sign: Sign) {
    let (m, n) = (9, 16);
    let p = mp::<f64>(21, m);
    let c = mc::<f64>(22, m);
    let sd = msd::<f64>(24, m, 0.02);
    let psd: Vec<f64> = stream(25, m).iter().map(|v| 0.01 * (0.1 + v)).collect();
    let eps = 1e-10;
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(2 * n + 1, eps).unwrap()];
    // plan execute1_u gives the same value and variance as the line call
    let mut order = vec![0usize; m];
    let mut psc = vec![Complex::ZERO; nufft_scratch_len(2 * n + 1, eps).unwrap()];
    let mut pl = Plan1::new(n, eps, sign, ModeOrder::Rising, &mut order, &mut psc).unwrap();
    pl.set_points(&p).unwrap();
    let mut l1o = vec![Complex::ZERO; n];
    let mut v1 = vec![ComplexVariance::ZERO; n];
    nufft1_u(
        &p,
        &c,
        InputStdDev {
            strengths: &sd,
            points: &psd,
        },
        sign,
        eps,
        &mut l1o,
        &mut v1,
        &mut sc,
    )
    .unwrap();
    let mut po = vec![Complex::ZERO; n];
    let mut pv = vec![ComplexVariance::ZERO; n];
    pl.execute1_u(
        &c,
        InputStdDev {
            strengths: &sd,
            points: &psd,
        },
        &mut po,
        &mut pv,
    )
    .unwrap();
    let mut pp = vec![Complex::ZERO; n];
    pl.execute1(&c, &mut pp).unwrap();
    assert!(vbits(&po, &pp), "plan value bits");
    vclose(&pv, &v1, 1e-12, "plan variance");
}

#[cfg(test)]
fn um_t2(sign: Sign) {
    let (m, n) = (9, 16);
    let p = mp::<f64>(21, m);
    let modes = mc::<f64>(23, n);
    let psd: Vec<f64> = stream(25, m).iter().map(|v| 0.01 * (0.1 + v)).collect();
    let psd2: Vec<f64> = psd.iter().map(|v| 2.0 * v).collect();
    let zp = vec![0.0; m];
    let eps = 1e-10;
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(2 * n + 1, eps).unwrap()];
    // type 2
    let mut plain2 = vec![Complex::ZERO; m];
    nufft2(&p, &modes, sign, eps, &mut plain2, &mut sc).unwrap();
    let sdm = msd::<f64>(26, n, 0.02);
    let mut o = vec![Complex::ZERO; m];
    let mut v = vec![ComplexVariance::ZERO; m];
    nufft2_u(
        &p,
        &modes,
        InputStdDev {
            strengths: &sdm,
            points: &psd,
        },
        sign,
        eps,
        &mut o,
        &mut v,
        &mut sc,
    )
    .unwrap();
    assert!(vbits(&o, &plain2), "nufft2_u value bits");
    let mut z = vec![ComplexVariance::ZERO; m];
    let zm = vec![Complex::ZERO; n];
    nufft2_u(
        &p,
        &modes,
        InputStdDev {
            strengths: &zm,
            points: &zp,
        },
        sign,
        eps,
        &mut o,
        &mut z,
        &mut sc,
    )
    .unwrap();
    assert!(
        z.iter()
            .all(|x| x.re == 0.0 && x.im == 0.0 && x.covariance == 0.0)
    );
    let sdq: Vec<_> = sdm
        .iter()
        .map(|q| Complex::new(2.0 * q.re, 2.0 * q.im))
        .collect();
    let mut d = vec![ComplexVariance::ZERO; m];
    nufft2_u(
        &p,
        &modes,
        InputStdDev {
            strengths: &sdq,
            points: &psd2,
        },
        sign,
        eps,
        &mut o,
        &mut d,
        &mut sc,
    )
    .unwrap();
    let v4: Vec<_> = v
        .iter()
        .map(|x| ComplexVariance {
            re: 4.0 * x.re,
            im: 4.0 * x.im,
            covariance: 4.0 * x.covariance,
        })
        .collect();
    vclose(&d, &v4, 1e-9, "type 2 doubled");
}

#[cfg(test)]
fn um_grid() {
    let m = 9;
    let p = mp::<f64>(21, m);
    let eps = 1e-10;
    // grid and type 3: zero and doubled
    let pg: Vec<[f64; 2]> = p.chunks_exact(2).map(|w| [w[0], w[1]]).collect();
    let cg = mc::<f64>(27, pg.len());
    let sh = [4usize, 4];
    let sg = msd::<f64>(28, pg.len(), 0.02);
    let sg2: Vec<_> = sg
        .iter()
        .map(|z| Complex::new(2.0 * z.re, 2.0 * z.im))
        .collect();
    let pgs = vec![[0.01, 0.02]; pg.len()];
    let pgs2 = vec![[0.02, 0.04]; pg.len()];
    let mut gs = vec![Complex::ZERO; nufft_grid_scratch_len(sh, eps).unwrap()];
    let mut plain = vec![Complex::ZERO; 16];
    nufft1_2d(&pg, &cg, sh, Sign::Plus, eps, &mut plain, &mut gs).unwrap();
    let mut o = vec![Complex::ZERO; 16];
    let (mut a, mut b, mut z) = (
        vec![ComplexVariance::ZERO; 16],
        vec![ComplexVariance::ZERO; 16],
        vec![ComplexVariance::ZERO; 16],
    );
    nufft1_2d_u(
        &pg,
        &cg,
        sh,
        GridStdDev {
            strengths: &sg,
            points: &pgs,
        },
        Sign::Plus,
        eps,
        (&mut o, &mut a),
        &mut gs,
    )
    .unwrap();
    assert!(vbits(&o, &plain));
    nufft1_2d_u(
        &pg,
        &cg,
        sh,
        GridStdDev {
            strengths: &sg2,
            points: &pgs2,
        },
        Sign::Plus,
        eps,
        (&mut o, &mut b),
        &mut gs,
    )
    .unwrap();
    let zs2 = vec![Complex::ZERO; pg.len()];
    let zp2 = vec![[0.0; 2]; pg.len()];
    nufft1_2d_u(
        &pg,
        &cg,
        sh,
        GridStdDev {
            strengths: &zs2,
            points: &zp2,
        },
        Sign::Plus,
        eps,
        (&mut o, &mut z),
        &mut gs,
    )
    .unwrap();
    assert!(vmax(&a) > 0.0 && vmax(&z) == 0.0);
    let a4: Vec<_> = a
        .iter()
        .map(|x| ComplexVariance {
            re: 4.0 * x.re,
            im: 4.0 * x.im,
            covariance: 4.0 * x.covariance,
        })
        .collect();
    vclose(&b, &a4, 1e-9, "grid doubled");
}

#[cfg(test)]
fn um_t3() {
    let m = 9;
    let p = mp::<f64>(21, m);
    let c = mc::<f64>(22, m);
    let sd = msd::<f64>(24, m, 0.02);
    let sd2: Vec<_> = sd
        .iter()
        .map(|z| Complex::new(2.0 * z.re, 2.0 * z.im))
        .collect();
    let psd: Vec<f64> = stream(25, m).iter().map(|v| 0.01 * (0.1 + v)).collect();
    let psd2: Vec<f64> = psd.iter().map(|v| 2.0 * v).collect();
    let zs = vec![Complex::ZERO; m];
    let eps = 1e-10;
    let q: Vec<[f64; 1]> = p.iter().map(|x| [*x]).collect();
    let t: Vec<[f64; 1]> = mp::<f64>(29, 5).iter().map(|x| [*x]).collect();
    let mut s3 = vec![Complex::ZERO; nufft3_scratch_len(&q, &t, eps).unwrap()];
    let mut plain = vec![Complex::ZERO; 5];
    nufft3(&q, &c, &t, Sign::Plus, eps, &mut plain, &mut s3).unwrap();
    let p1: Vec<[f64; 1]> = psd.iter().map(|v| [*v]).collect();
    let p12: Vec<[f64; 1]> = psd2.iter().map(|v| [*v]).collect();
    let z1 = vec![[0.0; 1]; m];
    let (mut a, mut b, mut z) = (
        vec![ComplexVariance::ZERO; 5],
        vec![ComplexVariance::ZERO; 5],
        vec![ComplexVariance::ZERO; 5],
    );
    let mut o = vec![Complex::ZERO; 5];
    nufft3_u(
        &q,
        &c,
        &t,
        GridStdDev {
            strengths: &sd,
            points: &p1,
        },
        Sign::Plus,
        eps,
        (&mut o, &mut a),
        &mut s3,
    )
    .unwrap();
    assert!(vbits(&o, &plain));
    nufft3_u(
        &q,
        &c,
        &t,
        GridStdDev {
            strengths: &sd2,
            points: &p12,
        },
        Sign::Plus,
        eps,
        (&mut o, &mut b),
        &mut s3,
    )
    .unwrap();
    nufft3_u(
        &q,
        &c,
        &t,
        GridStdDev {
            strengths: &zs,
            points: &z1,
        },
        Sign::Plus,
        eps,
        (&mut o, &mut z),
        &mut s3,
    )
    .unwrap();
    assert!(vmax(&a) > 0.0 && vmax(&z) == 0.0);
    let a4: Vec<_> = a
        .iter()
        .map(|x| ComplexVariance {
            re: 4.0 * x.re,
            im: 4.0 * x.im,
            covariance: 4.0 * x.covariance,
        })
        .collect();
    vclose(&b, &a4, 1e-9, "type 3 doubled");
}

/// Independent f64 variance of type 2 (strength part only): `sum_k |w|` terms of the modes.
#[cfg(test)]
fn ref_var2(p: &[f64], sd: &[Complex<f64>], n: usize, sign: Sign) -> Vec<ComplexVariance<f64>> {
    let sg = if matches!(sign, Sign::Plus) {
        1.0
    } else {
        -1.0
    };
    p.iter()
        .map(|&x| {
            let mut v = ComplexVariance::<f64>::ZERO;
            for (i, s) in sd.iter().enumerate() {
                let k =
                    f64::from(i32::try_from(i).unwrap()) - f64::from(i32::try_from(n / 2).unwrap());
                let (wi, wr) = (sg * k * x).sin_cos();
                let (a, b) = (s.re * s.re, s.im * s.im);
                v.re += a * wr * wr + b * wi * wi;
                v.im += a * wi * wi + b * wr * wr;
                v.covariance += (a - b) * wr * wi;
            }
            v
        })
        .collect()
}

#[cfg(test)]
fn to64<T: Float>(v: &[Complex<T>]) -> Vec<Complex<f64>> {
    v.iter()
        .map(|z| Complex::new(z.re.to_f64(), z.im.to_f64()))
        .collect()
}

#[cfg(test)]
fn var64<T: Float>(v: &[ComplexVariance<T>]) -> Vec<ComplexVariance<f64>> {
    v.iter()
        .map(|z| ComplexVariance {
            re: z.re.to_f64(),
            im: z.im.to_f64(),
            covariance: z.covariance.to_f64(),
        })
        .collect()
}

/// Zero uncertainty gives zero variance; doubled strength uncertainty gives four times.
#[cfg(test)]
fn um_zero_double<T: Float>(eps: T, sign: Sign) {
    let (m, n) = (9, 16);
    let e = eps.to_f64();
    let p = mp::<T>(21, m);
    let c = mc::<T>(22, m);
    let sd = msd::<T>(24, m, 0.02);
    let zero = [T::ZERO];
    let mut sc = vec![Complex::ZERO; 4 * nufft_scratch_len(2 * n + 1, eps).unwrap()];
    let oz = InputStdDev {
        strengths: &sd,
        points: &zero,
    };
    // zero gives zero, doubled gives four times (covariance included)
    let zs = vec![Complex::ZERO; m];
    let zi = InputStdDev {
        strengths: &zs,
        points: &zero,
    };
    let (mut o, mut z) = (vec![Complex::ZERO; n], vec![ComplexVariance::ZERO; n]);
    nufft1_u(&p, &c, zi, sign, eps, &mut o, &mut z, &mut sc).unwrap();
    assert!(
        z.iter()
            .all(|x| x.re == T::ZERO && x.im == T::ZERO && x.covariance == T::ZERO)
    );
    let sd2: Vec<_> = sd
        .iter()
        .map(|q| Complex::new(q.re + q.re, q.im + q.im))
        .collect();
    let (mut o, mut w) = (vec![Complex::ZERO; n], vec![ComplexVariance::ZERO; n]);
    let doubled = InputStdDev {
        strengths: &sd2,
        points: &zero,
    };
    nufft1_u(&p, &c, doubled, sign, eps, &mut o, &mut w, &mut sc).unwrap();
    let (mut o, mut w1) = (vec![Complex::ZERO; n], vec![ComplexVariance::ZERO; n]);
    nufft1_u(&p, &c, oz, sign, eps, &mut o, &mut w1, &mut sc).unwrap();
    let four: Vec<_> = var64(&w1)
        .iter()
        .map(|x| ComplexVariance {
            re: 4.0 * x.re,
            im: 4.0 * x.im,
            covariance: 4.0 * x.covariance,
        })
        .collect();
    vclose(&var64(&w), &four, e, "doubled");
}

/// Independent f64 reference variances: type 1 with point uncertainty, type 1 without, type 2.
#[cfg(test)]
type Refs = (
    Vec<ComplexVariance<f64>>,
    Vec<ComplexVariance<f64>>,
    Vec<ComplexVariance<f64>>,
);

#[cfg(test)]
fn um_refs<T: Float>(
    p: &[T],
    c: &[Complex<T>],
    sd: &[Complex<T>],
    psd: &[T],
    sdm: &[Complex<T>],
    sign: Sign,
) -> Refs {
    let n = sdm.len();
    let pf: Vec<f64> = p.iter().map(|v| v.to_f64()).collect();
    let (cf, sdf, sd_modes64) = (to64(c), to64(sd), to64(sdm));
    let psdf: Vec<f64> = psd.iter().map(|v| v.to_f64()).collect();
    let mut d1 = vec![Complex::ZERO; n];
    let mut r1 = vec![ComplexVariance::ZERO; n];
    let sdi = InputStdDev {
        strengths: &sdf,
        points: &psdf,
    };
    nudft1_direct_u(&pf, &cf, sdi, sign, &mut d1, &mut r1).unwrap();
    let mut r1z = vec![ComplexVariance::ZERO; n];
    let sdi = InputStdDev {
        strengths: &sdf,
        points: &[0.0],
    };
    nudft1_direct_u(&pf, &cf, sdi, sign, &mut d1, &mut r1z).unwrap();
    (r1, r1z, ref_var2(&pf, &sd_modes64, n, sign))
}

/// Batch forms of both transforms: bits equal the plain batch call; variance meets the bound.
#[cfg(test)]
fn um_batch<T: Float>(
    p: &[T],
    c: &[Complex<T>],
    modes: &[Complex<T>],
    (oz, o2): (InputStdDev<'_, T>, InputStdDev<'_, T>),
    (r1z, r2): (&[ComplexVariance<f64>], &[ComplexVariance<f64>]),
    sign: Sign,
    eps: T,
) {
    let (m, n) = (p.len(), modes.len());
    let e = eps.to_f64();
    let bound = |got: &[ComplexVariance<T>], want: &[ComplexVariance<f64>], what: &str| {
        vclose(&var64(got), want, e, what);
        assert!(vmax(want) > 0.0, "{what}: reference is zero");
    };
    let setup = BatchSetup {
        count: 1,
        sign,
        eps,
        mode_order: ModeOrder::Rising,
    };
    let mut border = vec![0usize; m];
    let mut bsc = vec![Complex::ZERO; 4 * nufft_scratch_len(2 * n + 1, eps).unwrap()];
    let (mut o, mut v) = (vec![Complex::ZERO; n], vec![ComplexVariance::ZERO; n]);
    let (mut b1, mut b2) = (vec![Complex::ZERO; n], vec![Complex::ZERO; m]);
    let mem = Memory {
        order: &mut border,
        scratch: &mut bsc,
    };
    nufft1_batch(p, c, setup, &mut b1, mem).unwrap();
    let mem = Memory {
        order: &mut border,
        scratch: &mut bsc,
    };
    nufft2_batch(p, modes, setup, &mut b2, mem).unwrap();
    let mem = Memory {
        order: &mut border,
        scratch: &mut bsc,
    };
    nufft1_batch_u(p, c, oz, setup, &mut o, &mut v, mem).unwrap();
    assert!(vbits(&o, &b1), "nufft1_batch_u bits");
    bound(&v, r1z, "nufft1_batch_u");
    let (mut o, mut v) = (vec![Complex::ZERO; m], vec![ComplexVariance::ZERO; m]);
    let mem = Memory {
        order: &mut border,
        scratch: &mut bsc,
    };
    nufft2_batch_u(p, modes, o2, setup, &mut o, &mut v, mem).unwrap();
    assert!(vbits(&o, &b2), "nufft2_batch_u bits");
    bound(&v, r2, "nufft2_batch_u");
}

/// D2.8, D2.9, D4.11: every uncertainty entry point, in one precision: value bits equal the plain
/// call; variance meets eps of its largest component against an independent f64 sum; zero and
/// doubled uncertainties give zero and four times, covariance included.
#[cfg(test)]
fn um_all<T: Float>(eps: T) {
    let (m, n) = (9, 16);
    let e = eps.to_f64();
    let p = mp::<T>(21, m);
    let c = mc::<T>(22, m);
    let modes = mc::<T>(23, n);
    let sd = msd::<T>(24, m, 0.02);
    let sdm = msd::<T>(26, n, 0.02);
    let psd: Vec<T> = stream(25, m)
        .iter()
        .map(|v| T::from_f64(0.01 * (0.1 + v)))
        .collect();
    let zero = [T::ZERO];
    for sign in [Sign::Plus, Sign::Minus] {
        let mut sc = vec![Complex::ZERO; 4 * nufft_scratch_len(2 * n + 1, eps).unwrap()];
        let mut plain1 = vec![Complex::ZERO; n];
        nufft1(&p, &c, sign, eps, &mut plain1, &mut sc).unwrap();
        let mut plain2 = vec![Complex::ZERO; m];
        nufft2(&p, &modes, sign, eps, &mut plain2, &mut sc).unwrap();
        let (r1, r1z, r2) = um_refs(&p, &c, &sd, &psd, &sdm, sign);
        let one = InputStdDev {
            strengths: &sd,
            points: &psd,
        };
        let oz = InputStdDev {
            strengths: &sd,
            points: &zero,
        };
        let o2 = InputStdDev {
            strengths: &sdm,
            points: &zero,
        };
        let bound = |got: &[ComplexVariance<T>], want: &[ComplexVariance<f64>], what: &str| {
            vclose(&var64(got), want, e, what);
            assert!(vmax(want) > 0.0, "{what}: reference is zero");
        };
        // line forms
        let (mut o, mut v) = (vec![Complex::ZERO; n], vec![ComplexVariance::ZERO; n]);
        nufft1_u(&p, &c, one, sign, eps, &mut o, &mut v, &mut sc).unwrap();
        assert!(vbits(&o, &plain1), "nufft1_u bits");
        bound(&v, &r1, "nufft1_u");
        let (mut o, mut v2) = (vec![Complex::ZERO; m], vec![ComplexVariance::ZERO; m]);
        nufft2_u(&p, &modes, o2, sign, eps, &mut o, &mut v2, &mut sc).unwrap();
        assert!(vbits(&o, &plain2), "nufft2_u bits");
        bound(&v2, &r2, "nufft2_u");
        // plan forms, both methods
        let mut order = vec![0usize; m];
        let mut psc = vec![Complex::ZERO; 4 * nufft_scratch_len(2 * n + 1, eps).unwrap()];
        let mut pl = Plan1::new(n, eps, sign, ModeOrder::Rising, &mut order, &mut psc).unwrap();
        pl.set_points(&p).unwrap();
        let (mut o, mut v) = (vec![Complex::ZERO; n], vec![ComplexVariance::ZERO; n]);
        pl.execute1_u(&c, one, &mut o, &mut v).unwrap();
        let mut pp = vec![Complex::ZERO; n];
        pl.execute1(&c, &mut pp).unwrap();
        assert!(vbits(&o, &pp), "execute1_u bits");
        bound(&v, &r1, "execute1_u");
        let (mut o, mut v) = (vec![Complex::ZERO; m], vec![ComplexVariance::ZERO; m]);
        pl.execute2_u(&modes, o2, &mut o, &mut v).unwrap();
        let mut pp = vec![Complex::ZERO; m];
        pl.execute2(&modes, &mut pp).unwrap();
        assert!(vbits(&o, &pp), "execute2_u bits");
        bound(&v, &r2, "execute2_u");
        um_batch(&p, &c, &modes, (oz, o2), (&r1z, &r2), sign, eps);
        um_zero_double(eps, sign);
    }
}

/// D2.8, D2.9, D4.11: values equal the plain call bit for bit; variance equals a direct sum; zero
/// uncertainty gives zero variance and covariance; doubled uncertainty gives four times.
#[test]
fn uncertainty_matrix() {
    for sign in [Sign::Plus, Sign::Minus] {
        um_t1(sign);
        um_plan(sign);
        um_t2(sign);
    }
    um_grid();
    um_t3();
    um_all(1e-10_f64);
    um_all(1e-4_f32);
}

#[cfg(test)]
fn short_err(e: Result<(), Error>, need: usize) {
    assert_eq!(
        e,
        Err(Error::Length {
            name: "scratch",
            expected: need,
            found: need - 1
        })
    );
}

#[cfg(test)]
fn scratch_line() {
    let eps = 1e-8;
    let p = mp::<f64>(31, 6);
    let c = mc::<f64>(32, 6);
    let n = 8;
    let need = nufft_scratch_len(n, eps).unwrap();
    let mut o = vec![Complex::ZERO; n];
    let mut ok = vec![Complex::ZERO; need];
    nufft1(&p, &c, Sign::Plus, eps, &mut o, &mut ok).unwrap();
    short_err(
        nufft1(&p, &c, Sign::Plus, eps, &mut o, &mut ok[..need - 1]),
        need,
    );
    let modes = mc::<f64>(33, n);
    let mut ot = vec![Complex::ZERO; 6];
    nufft2(&p, &modes, Sign::Plus, eps, &mut ot, &mut ok).unwrap();
    short_err(
        nufft2(&p, &modes, Sign::Plus, eps, &mut ot, &mut ok[..need - 1]),
        need,
    );
}

#[cfg(test)]
fn scratch_grid() {
    let eps = 1e-8;
    let p = mp::<f64>(31, 6);
    let c = mc::<f64>(32, 6);
    // grids
    let p2: Vec<[f64; 2]> = p.chunks_exact(2).map(|w| [w[0], w[1]]).collect();
    let c2 = &c[..3];
    let p3: Vec<[f64; 3]> = p.chunks_exact(3).map(|w| [w[0], w[1], w[2]]).collect();
    let c3 = &c[..2];
    let need2 = nufft_grid_scratch_len([4usize, 4], eps).unwrap();
    let mut o2 = vec![Complex::ZERO; 16];
    let mut s2 = vec![Complex::ZERO; need2];
    nufft1_2d(&p2, c2, [4, 4], Sign::Plus, eps, &mut o2, &mut s2).unwrap();
    short_err(
        nufft1_2d(
            &p2,
            c2,
            [4, 4],
            Sign::Plus,
            eps,
            &mut o2,
            &mut s2[..need2 - 1],
        ),
        need2,
    );
    let m2 = mc::<f64>(34, 16);
    let mut t2 = vec![Complex::ZERO; 3];
    nufft2_2d(&p2, &m2, [4, 4], Sign::Plus, eps, &mut t2, &mut s2).unwrap();
    short_err(
        nufft2_2d(
            &p2,
            &m2,
            [4, 4],
            Sign::Plus,
            eps,
            &mut t2,
            &mut s2[..need2 - 1],
        ),
        need2,
    );
    let need3 = nufft_grid_scratch_len([4usize, 2, 2], eps).unwrap();
    let mut o3 = vec![Complex::ZERO; 16];
    let mut s3 = vec![Complex::ZERO; need3];
    nufft1_3d(&p3, c3, [4, 2, 2], Sign::Plus, eps, &mut o3, &mut s3).unwrap();
    short_err(
        nufft1_3d(
            &p3,
            c3,
            [4, 2, 2],
            Sign::Plus,
            eps,
            &mut o3,
            &mut s3[..need3 - 1],
        ),
        need3,
    );
    let m3 = mc::<f64>(35, 16);
    let mut t3 = vec![Complex::ZERO; 2];
    nufft2_3d(&p3, &m3, [4, 2, 2], Sign::Plus, eps, &mut t3, &mut s3).unwrap();
    short_err(
        nufft2_3d(
            &p3,
            &m3,
            [4, 2, 2],
            Sign::Plus,
            eps,
            &mut t3,
            &mut s3[..need3 - 1],
        ),
        need3,
    );
}

#[cfg(test)]
fn scratch_t3() {
    let eps = 1e-8;
    let p = mp::<f64>(31, 6);
    let c = mc::<f64>(32, 6);
    let p2: Vec<[f64; 2]> = p.chunks_exact(2).map(|w| [w[0], w[1]]).collect();
    let c2 = &c[..3];
    let p3: Vec<[f64; 3]> = p.chunks_exact(3).map(|w| [w[0], w[1], w[2]]).collect();
    let c3 = &c[..2];
    // type 3, in 1, 2 and 3 dimensions
    let q1: Vec<[f64; 1]> = p.iter().map(|x| [*x]).collect();
    let t1: Vec<[f64; 1]> = vec![[0.5], [-1.5], [2.0]];
    let n1 = nufft3_scratch_len(&q1, &t1, eps).unwrap();
    let mut o = vec![Complex::ZERO; 3];
    let mut s = vec![Complex::ZERO; n1];
    nufft3(&q1, &c, &t1, Sign::Plus, eps, &mut o, &mut s).unwrap();
    short_err(
        nufft3(&q1, &c, &t1, Sign::Plus, eps, &mut o, &mut s[..n1 - 1]),
        n1,
    );
    let t2p: Vec<[f64; 2]> = vec![[0.5, 1.0], [-1.5, 0.25]];
    let n2 = nufft3_scratch_len(&p2, &t2p, eps).unwrap();
    let mut o = vec![Complex::ZERO; 2];
    let mut s = vec![Complex::ZERO; n2];
    nufft3(&p2, c2, &t2p, Sign::Plus, eps, &mut o, &mut s).unwrap();
    short_err(
        nufft3(&p2, c2, &t2p, Sign::Plus, eps, &mut o, &mut s[..n2 - 1]),
        n2,
    );
    let t3p: Vec<[f64; 3]> = vec![[0.5, 1.0, -1.0], [-1.5, 0.25, 0.5]];
    let n3 = nufft3_scratch_len(&p3, &t3p, eps).unwrap();
    let mut s = vec![Complex::ZERO; n3];
    nufft3(&p3, c3, &t3p, Sign::Plus, eps, &mut o, &mut s).unwrap();
    short_err(
        nufft3(&p3, c3, &t3p, Sign::Plus, eps, &mut o, &mut s[..n3 - 1]),
        n3,
    );
}

/// D2.14: exact scratch sizes succeed; one element less gives the named `scratch` error.
#[test]
fn scratch_size_matrix() {
    scratch_line();
    scratch_grid();
    scratch_t3();
}

#[cfg(test)]
fn inv(e: Result<(), Error>, what: &str) {
    assert!(
        matches!(e, Err(Error::InvalidInput { .. })),
        "{what}: {e:?}"
    );
}

#[cfg(test)]
fn nf_line_pts(bad: f64) {
    let eps = 1e-6;
    let mut sc = vec![Complex::ZERO; 1 << 17];
    let n = 4;
    let c = [Complex::new(1.0, 0.5), Complex::new(-0.5, 0.25)];
    let modes = mc::<f64>(41, n);
    let sdm = vec![Complex::new(0.01, 0.01); n];
    let sds = vec![Complex::new(0.01, 0.01); 2];
    let mut o = vec![Complex::ZERO; n];
    let mut v = vec![ComplexVariance::ZERO; n];
    let mut ot = vec![Complex::ZERO; 2];
    let mut vt = vec![ComplexVariance::ZERO; 2];
    // line
    for pts in [[bad, 0.2], [0.1, bad]] {
        inv(
            nufft1(&pts, &c, Sign::Plus, eps, &mut o, &mut sc),
            "nufft1 points",
        );
        inv(
            nufft1_u(
                &pts,
                &c,
                InputStdDev {
                    strengths: &sds,
                    points: &[0.0],
                },
                Sign::Plus,
                eps,
                &mut o,
                &mut v,
                &mut sc,
            ),
            "nufft1_u points",
        );
        inv(
            nufft2(&pts, &modes, Sign::Plus, eps, &mut ot, &mut sc),
            "nufft2 points",
        );
        inv(
            nufft2_u(
                &pts,
                &modes,
                InputStdDev {
                    strengths: &sdm,
                    points: &[0.0],
                },
                Sign::Plus,
                eps,
                &mut ot,
                &mut vt,
                &mut sc,
            ),
            "nufft2_u points",
        );
    }
}

#[cfg(test)]
fn nf_line_vals(bad: f64) {
    let eps = 1e-6;
    let mut sc = vec![Complex::ZERO; 1 << 17];
    let good = [0.1, 0.2];
    let sds = vec![Complex::new(0.01, 0.01); 2];
    let cb = [
        [Complex::new(bad, 0.0), Complex::new(0.0, bad)],
        [Complex::new(0.5, 0.0), Complex::new(bad, bad)],
    ];
    let mut o = vec![Complex::ZERO; 4];
    let mut v = vec![ComplexVariance::ZERO; 4];
    for s in cb {
        inv(
            nufft1(&good, &s, Sign::Plus, eps, &mut o, &mut sc),
            "nufft1 strengths",
        );
        inv(
            nufft1_u(
                &good,
                &s,
                InputStdDev {
                    strengths: &sds,
                    points: &[0.0],
                },
                Sign::Plus,
                eps,
                &mut o,
                &mut v,
                &mut sc,
            ),
            "nufft1_u strengths",
        );
    }
}

#[cfg(test)]
fn nf_line_modes(bad: f64) {
    let eps = 1e-6;
    let mut sc = vec![Complex::ZERO; 1 << 17];
    let good = [0.1, 0.2];
    let mut ot = vec![Complex::ZERO; 2];
    let mut vt = vec![ComplexVariance::ZERO; 2];
    let sdm = vec![Complex::new(0.01, 0.01); 4];
    let mb = [
        Complex::new(bad, 0.0),
        Complex::new(0.0, bad),
        Complex::new(0.5, 0.5),
        Complex::new(0.5, 0.5),
    ];
    inv(
        nufft2(&good, &mb, Sign::Plus, eps, &mut ot, &mut sc),
        "nufft2 modes",
    );
    inv(
        nufft2_u(
            &good,
            &mb,
            InputStdDev {
                strengths: &sdm,
                points: &[0.0],
            },
            Sign::Plus,
            eps,
            &mut ot,
            &mut vt,
            &mut sc,
        ),
        "nufft2_u modes",
    );
}

#[cfg(test)]
fn nf_line_std(bad: f64) {
    let eps = 1e-6;
    let mut sc = vec![Complex::ZERO; 1 << 17];
    let good = [0.1, 0.2];
    let c = [Complex::new(1.0, 0.5), Complex::new(-0.5, 0.25)];
    let sds = vec![Complex::new(0.01, 0.01); 2];
    let sdm = vec![Complex::new(0.01, 0.01); 4];
    let modes = mc::<f64>(41, 4);
    let mut o = vec![Complex::ZERO; 4];
    let mut v = vec![ComplexVariance::ZERO; 4];
    let mut ot = vec![Complex::ZERO; 2];
    let mut vt = vec![ComplexVariance::ZERO; 2];
    let sb = [Complex::new(bad, 0.01), Complex::new(0.01, bad)];
    inv(
        nufft1_u(
            &good,
            &c,
            InputStdDev {
                strengths: &sb,
                points: &[0.0],
            },
            Sign::Plus,
            eps,
            &mut o,
            &mut v,
            &mut sc,
        ),
        "nufft1_u std",
    );
    inv(
        nufft1_u(
            &good,
            &c,
            InputStdDev {
                strengths: &sds,
                points: &[bad, 0.0],
            },
            Sign::Plus,
            eps,
            &mut o,
            &mut v,
            &mut sc,
        ),
        "nufft1_u pstd",
    );
    let sbm = [Complex::new(bad, 0.01); 4];
    inv(
        nufft2_u(
            &good,
            &modes,
            InputStdDev {
                strengths: &sbm,
                points: &[0.0],
            },
            Sign::Plus,
            eps,
            &mut ot,
            &mut vt,
            &mut sc,
        ),
        "nufft2_u std",
    );
    inv(
        nufft2_u(
            &good,
            &modes,
            InputStdDev {
                strengths: &sdm,
                points: &[bad, 0.0],
            },
            Sign::Plus,
            eps,
            &mut ot,
            &mut vt,
            &mut sc,
        ),
        "nufft2_u pstd",
    );
}

#[cfg(test)]
fn nf_line(bad: f64) {
    nf_line_pts(bad);
    nf_line_vals(bad);
    nf_line_modes(bad);
    nf_line_std(bad);
}

#[cfg(test)]
fn nf_grid(bad: f64) {
    let eps = 1e-6;
    let mut sc = vec![Complex::ZERO; 1 << 17];
    let mut ot = vec![Complex::ZERO; 2];
    let c = [Complex::new(1.0, 0.5), Complex::new(-0.5, 0.25)];
    let cb = [
        [Complex::new(bad, 0.0), Complex::new(0.0, bad)],
        [Complex::new(0.5, 0.0), Complex::new(bad, bad)],
    ];
    let g2 = [[0.1, 0.2], [0.3, 0.4]];
    let g3 = [[0.1, 0.2, 0.3], [0.3, 0.4, 0.5]];
    let sh2 = [2usize, 2];
    let sh3 = [2usize, 2, 1];
    let mut o4 = vec![Complex::ZERO; 4];
    let m4 = mc::<f64>(42, 4);
    let bp2 = [[bad, 0.0], [0.0, bad]];
    let bp3 = [[bad, 0.0, 0.0], [0.0, 0.0, bad]];
    inv(
        nufft1_2d(&bp2, &c, sh2, Sign::Plus, eps, &mut o4, &mut sc),
        "1_2d points",
    );
    inv(
        nufft1_3d(&bp3, &c, sh3, Sign::Plus, eps, &mut o4, &mut sc),
        "1_3d points",
    );
    inv(
        nufft2_2d(&bp2, &m4, sh2, Sign::Plus, eps, &mut ot, &mut sc),
        "2_2d points",
    );
    inv(
        nufft2_3d(&bp3, &m4, sh3, Sign::Plus, eps, &mut ot, &mut sc),
        "2_3d points",
    );
    for s in cb {
        inv(
            nufft1_2d(&g2, &s, sh2, Sign::Plus, eps, &mut o4, &mut sc),
            "1_2d strengths",
        );
        inv(
            nufft1_3d(&g3, &s, sh3, Sign::Plus, eps, &mut o4, &mut sc),
            "1_3d strengths",
        );
    }
    let mb4 = [
        Complex::new(bad, 0.0),
        Complex::new(0.0, bad),
        Complex::new(0.5, 0.5),
        Complex::new(0.5, 0.5),
    ];
    inv(
        nufft2_2d(&g2, &mb4, sh2, Sign::Plus, eps, &mut ot, &mut sc),
        "2_2d modes",
    );
    inv(
        nufft2_3d(&g3, &mb4, sh3, Sign::Plus, eps, &mut ot, &mut sc),
        "2_3d modes",
    );
}

#[cfg(test)]
fn nf_grid_u1(bad: f64) {
    let eps = 1e-6;
    let mut sc = vec![Complex::ZERO; 1 << 17];
    let c = [Complex::new(1.0, 0.5), Complex::new(-0.5, 0.25)];
    let g2 = [[0.1, 0.2], [0.3, 0.4]];
    let g3 = [[0.1, 0.2, 0.3], [0.3, 0.4, 0.5]];
    let sh2 = [2usize, 2];
    let sh3 = [2usize, 2, 1];
    let mut o4 = vec![Complex::ZERO; 4];
    let mut v4 = vec![ComplexVariance::ZERO; 4];
    let sd2 = vec![Complex::new(0.01, 0.01); 2];
    let zp2 = vec![[0.0; 2]; 2];
    let zp3 = vec![[0.0; 3]; 2];
    let sb2 = vec![Complex::new(bad, 0.01); 2];
    let bq2 = vec![[bad, 0.0]; 2];
    let bq3 = vec![[0.0, bad, 0.0]; 2];
    macro_rules! u {
        ($f:ident, $pts:expr, $vals:expr, $sh:expr, $sdv:expr, $pst:expr, $out:expr, $v:expr, $w:expr) => {
            inv(
                $f(
                    $pts,
                    $vals,
                    $sh,
                    GridStdDev {
                        strengths: $sdv,
                        points: $pst,
                    },
                    Sign::Plus,
                    eps,
                    (&mut $out, &mut $v),
                    &mut sc,
                ),
                $w,
            );
        };
    }
    u!(nufft1_2d_u, &g2, &c, sh2, &sb2, &zp2, o4, v4, "1_2d_u std");
    u!(nufft1_2d_u, &g2, &c, sh2, &sd2, &bq2, o4, v4, "1_2d_u pstd");
    u!(nufft1_3d_u, &g3, &c, sh3, &sb2, &zp3, o4, v4, "1_3d_u std");
    u!(nufft1_3d_u, &g3, &c, sh3, &sd2, &bq3, o4, v4, "1_3d_u pstd");
}

#[cfg(test)]
fn nf_grid_u2a(bad: f64) {
    let eps = 1e-6;
    let mut sc = vec![Complex::ZERO; 1 << 17];
    let mut ot = vec![Complex::ZERO; 2];
    let mut vt = vec![ComplexVariance::ZERO; 2];
    let g2 = [[0.1, 0.2], [0.3, 0.4]];
    let sh2 = [2usize, 2];
    let m4 = mc::<f64>(42, 4);
    let sd4 = vec![Complex::new(0.01, 0.01); 4];
    let zp2 = vec![[0.0; 2]; 2];
    let sb4 = vec![Complex::new(0.01, bad); 4];
    let bq2 = vec![[bad, 0.0]; 2];
    macro_rules! u {
        ($f:ident, $pts:expr, $vals:expr, $sh:expr, $sdv:expr, $pst:expr, $out:expr, $v:expr, $w:expr) => {
            inv(
                $f(
                    $pts,
                    $vals,
                    $sh,
                    GridStdDev {
                        strengths: $sdv,
                        points: $pst,
                    },
                    Sign::Plus,
                    eps,
                    (&mut $out, &mut $v),
                    &mut sc,
                ),
                $w,
            );
        };
    }
    u!(nufft2_2d_u, &g2, &m4, sh2, &sb4, &zp2, ot, vt, "2_2d_u std");
    u!(
        nufft2_2d_u,
        &g2,
        &m4,
        sh2,
        &sd4,
        &bq2,
        ot,
        vt,
        "2_2d_u pstd"
    );
}

#[cfg(test)]
fn nf_grid_u2b(bad: f64) {
    let eps = 1e-6;
    let mut sc = vec![Complex::ZERO; 1 << 17];
    let mut ot = vec![Complex::ZERO; 2];
    let mut vt = vec![ComplexVariance::ZERO; 2];
    let g3 = [[0.1, 0.2, 0.3], [0.3, 0.4, 0.5]];
    let sh3 = [2usize, 2, 1];
    let m4 = mc::<f64>(42, 4);
    let sd4 = vec![Complex::new(0.01, 0.01); 4];
    let zp3 = vec![[0.0; 3]; 2];
    let sb4 = vec![Complex::new(0.01, bad); 4];
    let bq3 = vec![[0.0, bad, 0.0]; 2];
    macro_rules! u {
        ($f:ident, $pts:expr, $vals:expr, $sh:expr, $sdv:expr, $pst:expr, $out:expr, $v:expr, $w:expr) => {
            inv(
                $f(
                    $pts,
                    $vals,
                    $sh,
                    GridStdDev {
                        strengths: $sdv,
                        points: $pst,
                    },
                    Sign::Plus,
                    eps,
                    (&mut $out, &mut $v),
                    &mut sc,
                ),
                $w,
            );
        };
    }
    u!(nufft2_3d_u, &g3, &m4, sh3, &sb4, &zp3, ot, vt, "2_3d_u std");
    u!(
        nufft2_3d_u,
        &g3,
        &m4,
        sh3,
        &sd4,
        &bq3,
        ot,
        vt,
        "2_3d_u pstd"
    );
}

#[cfg(test)]
fn nf_grid_u2c(bad: f64) {
    let eps = 1e-6;
    let mut sc = vec![Complex::ZERO; 1 << 17];
    let mut ot = vec![Complex::ZERO; 2];
    let mut vt = vec![ComplexVariance::ZERO; 2];
    let c = [Complex::new(1.0, 0.5), Complex::new(-0.5, 0.25)];
    let g2 = [[0.1, 0.2], [0.3, 0.4]];
    let g3 = [[0.1, 0.2, 0.3], [0.3, 0.4, 0.5]];
    let (sh2, sh3) = ([2usize, 2], [2usize, 2, 1]);
    let mut o4 = vec![Complex::ZERO; 4];
    let mut v4 = vec![ComplexVariance::ZERO; 4];
    let m4 = mc::<f64>(42, 4);
    let sd4 = vec![Complex::new(0.01, 0.01); 4];
    let sd2 = vec![Complex::new(0.01, 0.01); 2];
    let (zp2, zp3) = (vec![[0.0; 2]; 2], vec![[0.0; 3]; 2]);
    let (bp2, bp3) = ([[bad; 2]; 2], [[bad; 3]; 2]);
    let mb4 = [Complex::new(bad, bad); 4];
    macro_rules! u {
        ($f:ident, $pts:expr, $vals:expr, $sh:expr, $sdv:expr, $pst:expr, $out:expr, $v:expr, $w:expr) => {
            inv(
                $f(
                    $pts,
                    $vals,
                    $sh,
                    GridStdDev {
                        strengths: $sdv,
                        points: $pst,
                    },
                    Sign::Plus,
                    eps,
                    (&mut $out, &mut $v),
                    &mut sc,
                ),
                $w,
            );
        };
    }
    u!(
        nufft1_2d_u,
        &bp2,
        &c,
        sh2,
        &sd2,
        &zp2,
        o4,
        v4,
        "1_2d_u points"
    );
    u!(
        nufft2_3d_u,
        &bp3,
        &m4,
        sh3,
        &sd4,
        &zp3,
        ot,
        vt,
        "2_3d_u points"
    );
    u!(
        nufft1_3d_u,
        &g3,
        &[Complex::new(bad, 0.0), Complex::new(0.0, bad)],
        sh3,
        &sd2,
        &zp3,
        o4,
        v4,
        "1_3d_u strengths"
    );
    u!(
        nufft2_2d_u,
        &g2,
        &mb4,
        sh2,
        &sd4,
        &zp2,
        ot,
        vt,
        "2_2d_u modes"
    );
}

#[cfg(test)]
fn nf_grid_u2(bad: f64) {
    nf_grid_u2a(bad);
    nf_grid_u2b(bad);
    nf_grid_u2c(bad);
}

#[cfg(test)]
fn nf_grid_u(bad: f64) {
    nf_grid_u1(bad);
    nf_grid_u2(bad);
}

#[cfg(test)]
fn nf_t3(bad: f64) {
    let eps = 1e-6;
    let mut sc = vec![Complex::ZERO; 1 << 17];
    let c = [Complex::new(1.0, 0.5), Complex::new(-0.5, 0.25)];
    // type 3 targets and points
    let q: Vec<[f64; 1]> = vec![[0.1], [0.2]];
    let tb: Vec<[f64; 1]> = vec![[bad], [1.0]];
    let mut o2 = vec![Complex::ZERO; 2];
    inv(
        nufft3(&q, &c, &tb, Sign::Plus, eps, &mut o2, &mut sc),
        "type 3 targets",
    );
    inv(
        nufft3(&tb, &c, &q, Sign::Plus, eps, &mut o2, &mut sc),
        "type 3 points",
    );
    assert!(nufft3_scratch_len(&tb, &q, eps).is_err());
}

/// D3.1, D3.2: every twelve float-input function returns `InvalidInput` for NaN and signed
/// infinity in points, values and both deviations; no call panics.
#[test]
fn nonfinite_input_matrix() {
    let bads = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    for bad in bads {
        nf_line(bad);
        nf_grid(bad);
        nf_grid_u(bad);
        nf_t3(bad);
    }
}

#[cfg(test)]
fn ne_subnormal() {
    // Subnormal points and strengths (f64): the result is finite and within eps of the direct sum.
    let sub = f64::from_bits(1);
    let big_sub = f64::MIN_POSITIVE / 4.0;
    let p = [sub, -big_sub, 0.5, 2.0 * big_sub];
    let c = [
        Complex::new(big_sub, -sub),
        Complex::new(sub, sub),
        Complex::new(0.5, big_sub),
        Complex::new(1.0, 0.0),
    ];
    let eps = 1e-9;
    let got = run1(&p, &c, eps, 8);
    let want = direct(&p, &c, Sign::Plus, 8);
    assert!(got.iter().all(|v| v.re.is_finite() && v.im.is_finite()));
    assert!(gap(&got, &want) <= eps * l1(&c));
}

#[cfg(test)]
fn ne_f32() {
    // f32 strengths near 1e20: the sum stays inside f32, so the call succeeds within 10 eps.
    let p32 = mp::<f32>(51, 20);
    let c32: Vec<Complex<f32>> = mc::<f32>(52, 20)
        .iter()
        .map(|z| Complex::new(z.re * 1e20, z.im * 1e20))
        .collect();
    let epsf = 1e-5_f32;
    let mut o = vec![Complex::ZERO; 16];
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(16, epsf).unwrap()];
    nufft1(&p32, &c32, Sign::Plus, epsf, &mut o, &mut sc).unwrap();
    let p64: Vec<f64> = p32.iter().map(|x| f64::from(*x)).collect();
    let c64: Vec<Complex<f64>> = c32
        .iter()
        .map(|z| Complex::new(f64::from(z.re), f64::from(z.im)))
        .collect();
    let want = direct(&p64, &c64, Sign::Plus, 16);
    let err = gap(&o, &want) / l1(&c64);
    assert!(
        err <= f64::from(epsf),
        "f32 1e20 err {err} above the spec bound eps"
    );
    // f32 strengths at 3e38 overflow in the sum of two: the call must not give Ok with infinity.
    let huge = [Complex::new(3.0e38_f32, 0.0); 2];
    let r = nufft1(&[0.0, 0.0], &huge, Sign::Plus, epsf, &mut o, &mut sc);
    match r {
        Ok(()) => assert!(o.iter().all(|v| v.re.is_finite() && v.im.is_finite())),
        Err(e) => assert!(
            matches!(e, Error::Overflow { .. } | Error::InvalidInput { .. }),
            "{e:?}"
        ),
    }
}

#[cfg(test)]
fn ne_single() {
    // A single exponential: one point, one strength, in both precisions, at the limits of eps.
    for x in [-3.0_f64, -0.25, 0.0, 1.0, 3.0] {
        let want = [Complex::new(
            0.75 * x.cos() - 0.5 * x.sin(),
            0.75 * x.sin() + 0.5 * x.cos(),
        )];
        let s = [Complex::new(0.75, 0.5)];
        let mut o1 = [Complex::ZERO; 1];
        let mut sc1 = vec![Complex::ZERO; nufft_scratch_len(1, 1e-12_f64).unwrap()];
        nufft1(&[x], &s, Sign::Plus, 1e-12, &mut o1, &mut sc1).unwrap();
        // mode index 0 of one mode is the sum of c exp(0) = c
        let direct0 = direct(&[x], &s, Sign::Plus, 1);
        assert!(gap(&o1, &direct0) <= 1e-12);
        // two modes: mode -1 holds c exp(-i x)
        let got = run1(&[x], &s, 1e-12, 2);
        let d2 = direct(&[x], &s, Sign::Plus, 2);
        assert!(gap(&got, &d2) <= 1e-12 * 1.25);
        let mut o32 = [Complex::ZERO; 2];
        let mut sc32 = vec![Complex::ZERO; nufft_scratch_len(2, 1e-5_f32).unwrap()];
        let sf = [Complex::new(0.75_f32, 0.5)];
        nufft1(
            &[<f32 as Float>::from_f64(x)],
            &sf,
            Sign::Plus,
            1e-5_f32,
            &mut o32,
            &mut sc32,
        )
        .unwrap();
        assert!(gap(&o32, &d2) <= 2e-5, "single exponential f32 at {x}");
        assert!(want[0].re.is_finite());
        // D4.15: the direct sum in f32 and in f64 differ by at most f32 roundoff of |c|.
        let xf = <f32 as Float>::from_f64(x);
        let mut df = [Complex::ZERO; 2];
        nudft1_direct(&[xf], &sf, Sign::Plus, &mut df).unwrap();
        let x64 = f64::from(xf);
        let d64 = direct(&[x64], &[Complex::new(0.75, 0.5)], Sign::Plus, 2);
        let diff = gap(&df, &d64);
        let bound = 8.0 * f64::from(f32::EPSILON) * 0.9;
        assert!(diff <= bound, "direct f32 vs f64 at {x}: {diff}");
    }
}

/// D3.22: both sides of every kernel-width threshold in eps and of every grid-size threshold
/// in the mode count; the spec bound `eps * l1(strengths)` is unchanged on every side.
#[cfg(test)]
fn ne_thresholds() {
    let (pp, cc) = case(71, 30);
    let mut seen = 0;
    for j in 1..=12 {
        let t = 10.0_f64.powi(-j);
        for f in [0.999, 0.999_999, 1.0, 1.000_001, 1.001] {
            let eps = t * f;
            if !(1e-12..=0.1).contains(&eps) {
                continue;
            }
            let width = nufft_scratch_len(1, eps).unwrap() / 2;
            let mut ns = vec![1usize, 2, 3];
            for k in 2..8 {
                let q = 1usize << k;
                ns.extend([q - 1, q, q + 1]);
            }
            ns.extend([width - 1, width, width + 1, 2 * width]);
            for n in ns {
                let got = run1(&pp, &cc, eps, n);
                let want = direct(&pp, &cc, Sign::Plus, n);
                let err = gap(&got, &want) / l1(&cc);
                assert!(err <= eps, "n {n} eps {eps:e} err {err:e}");
                seen += 1;
            }
        }
    }
    assert!(seen > 400);
}

#[cfg(test)]
fn ne_geometry() {
    // Both sides of every geometry switch: the mode count n around the kernel width and around
    // powers of two, for several eps (width 7 to 19).
    let (pp, cc) = case(61, 40);
    for eps in [1e-1, 1e-3, 1e-6, 1e-9, 1e-12] {
        let width = nufft_scratch_len(1, eps).unwrap() / 2; // the grid for one mode is 2 * width rounded
        for n in [
            1usize,
            2,
            3,
            6,
            7,
            8,
            9,
            12,
            13,
            14,
            15,
            16,
            17,
            31,
            32,
            33,
            width.saturating_sub(1).max(1),
            width,
            width + 1,
        ] {
            let got = run1(&pp, &cc, eps, n);
            let want = direct(&pp, &cc, Sign::Plus, n);
            let err = gap(&got, &want) / l1(&cc);
            assert!(err <= eps, "n {n} eps {eps} err {err}");
        }
    }
    // The scratch size steps at the switch: one more mode never gives a smaller grid.
    let mut last = 0;
    for n in 1..70 {
        let s = nufft_scratch_len(n, 1e-6_f64).unwrap();
        assert!(s >= last, "scratch shrinks at n {n}");
        last = s;
    }
}

/// D3.1 D3.2 D3.6 D3.8 D3.22: remaining numeric edges.
#[test]
fn remaining_numeric_edges() {
    ne_subnormal();
    ne_f32();
    ne_single();
    ne_geometry();
    ne_thresholds();
}

#[cfg(test)]
fn matrix_all<T: Float>(eps: T) {
    matrix_line(eps);
    matrix_grid(eps);
    matrix_t3(eps);
    matrix_plan(eps);
    matrix_batch(eps);
}

/// Given public functions, when their comments are read, then each contract is explicit.
#[test]
fn public_doc_contract() {
    let sources = [
        include_str!("../src/plan.rs"),
        include_str!("../src/line.rs"),
        include_str!("../src/grid.rs"),
        include_str!("../src/targets.rs"),
        include_str!("../src/nudft.rs"),
        include_str!("../src/uncertainty.rs"),
    ];
    let mut count = 0;
    for source in sources {
        let lines: Vec<_> = source.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if !line.trim_start().starts_with("pub fn ") {
                continue;
            }
            count += 1;
            let doc = lines[..i]
                .iter()
                .rev()
                .take_while(|s| s.trim_start().starts_with("///"))
                .copied()
                .collect::<Vec<_>>()
                .join("\n");
            for required in [
                "# Examples",
                "```",
                "# Errors",
                "f32",
                "f64",
                "radians",
                "mode",
                "sign",
            ] {
                assert!(doc.contains(required), "{line}: missing {required}");
            }
            assert!(
                doc.contains("error") && (doc.contains("out") || doc.contains("buffer")),
                "{line}: error output contract"
            );
        }
    }
    assert_eq!(count, 31);
    audit_public_items();
}

/// Retained audit: item, units, accepted range, precision rule, bibliography status.
/// Units of a complex value come from the caller. Variance has that unit squared.
/// EPS means finite eps in [1e-12, 0.1] (f64) or [1e-5, 0.1] (f32).
/// FAST means f64 geometry and coefficients, one conversion, then caller-type sums/FFT.
/// U means independent strength errors; position errors use the first derivative.
/// UNREAD means every ref has read none; no full derivation. It is not a read citation.
#[cfg(test)]
const PUBLIC_ITEM_AUDIT: &str = r"
number::ExactNumber | exact input value; ratio denominator nonzero | integer f64 limit refused; pair denominator zero refused | exact input value; one rounding to f64 | no entry: trait of input types; to_f64 defines the rounding | `_ratio` form takes;Fraction;needs its type
number::Fraction | exact rational value | exact rational; checked arithmetic in the shared number core | exact arithmetic; no rounding | no entry: re-export of the shared number core type | exact rational
grid::GridStdDev | strength/mode unit for strengths; radians per point axis | one or per-input arrays; finite nonnegative deviations checked by consumers | independent components; exact strength propagation up to transform error; first derivative positions | no entry: parameter type; same-as grid uncertainty functions retain unread source gap | radians;independent;first derivative
complex::Complex | caller unit for re/im; ZERO has same unit | any T, including non-finite; checks belong to consumers | new and fields preserve bits; arithmetic uses T | no entry: data type; Complex::new and Complex::* define pair/accessors | real part first
complex::Complex::new | caller unit for re/im | any T; no validation or error | stores components unchanged; no arithmetic | definition | re + i im
error::Error | not applicable; named errors and element counts | non-exhaustive InvalidInput/Length/Overflow; named fields | not applicable; no numerical result | no entry: error protocol, not a numerical method | Why a function
float::Float | sin/cos/atan2 angles in radians; other units follow operation | sealed to f32/f64; elementary domains follow operation | caller type; from_f64 nearest, to_f64 exact; elementary functions use libm | no entry: operation interface; no read source for libm precision bound | f32;f64;sealed
nudft::Sign | dimensionless exponent sign | Minus gives negative exponent; Plus positive | not applicable; discrete choice | no entry: exponent convention defined in nudft1_direct | sign
nudft::InputStdDev | strength unit for strengths; radians for points | one or per-input, finite nonnegative; independent components | strength propagation exact; position propagation first derivative | no entry: parameter type; derived method nudft1_direct_u | standard uncertaint
uncertainty::ComplexVariance | squared value unit for re/im/covariance; ZERO is zero | plain fields; polar validates finite nonnegative diagonal | stores T; covariance propagation uses caller type | no entry: result record; derivations in nudft1_direct_u and polar | variances
uncertainty::Polar | value unit for amplitude/std_dev; radians for phase/std_dev | phase from -pi to pi; polar rejects unresolved phase | T result; first derivative uncertainty, not exact nonlinear propagation | no entry: result record; derived method polar | radians;pi
uncertainty::polar | value unit for amplitude; radians for phase and its deviation | finite value/variance; diagonal nonnegative; amplitude resolved above uncertainty | f32/f64; first derivative; no published coefficient table | derived | radians;[-pi, pi];first;f32;f64
plan::ModeOrder | dimensionless mode indices | Rising from -n/2 to n-n/2-1; Fft nonnegative then negative | not applicable; index permutation only | no entry: ordering convention in Plan1::new | order
plan::Plan1 | point radians; output has input value unit | new EPS and n positive; set_points finite and order buffer sufficient | FAST; repeatable plan bits; last bits can differ from single call | no entry: container; individual methods have entries | last bits;same bits
plan::BatchSetup | count in vectors; eps dimensionless; sign/order discrete | count positive; EPS; execute2_u requires Rising | T eps; FAST through Plan1 | no entry: parameters; Plan1::new defines setup | shape
plan::Memory | order in point indices; scratch in complex elements | order at least point count; scratch per size helper | no arithmetic; borrows caller buffers of T | no entry: storage record; Plan1::new defines memory use | memory
nudft::nudft1_direct | point radians; value input unit | finite inputs; matched lengths; 1..2^32-1 modes | caller f32/f64; direct sum, no fast eps bound | definition | radians;2^32;f32;f64
line::nudft2_direct | point radians; value mode unit | finite inputs; matched out/points; nonempty modes within 32 bits | caller f32/f64; direct sum, no fast eps bound | definition | radians;32 bits;f32;f64
nudft::nudft1_direct_u | point/deviation radians; value input unit; variance squared unit | direct limits; one or per-input deviations finite nonnegative; variance matches out | U; value bits same as direct; caller f32/f64 | derived | first derivative;same bits;negative
line::nufft_scratch_len | complex elements; eps dimensionless | EPS; n positive; checked size fits 32 bits | f64 geometry; f32/f64 eps limits; integer size | definition | [1e-12, 0.1];[1e-5, 0.1];overflow
grid::nufft_grid_scratch_len | complex elements; shape in modes; eps dimensionless | EPS; D two or three; positive axes; checked size | f64 geometry; f32/f64 eps limits; integer size | definition | two or three;[1e-12, 0.1];[1e-5, 0.1]
targets::nufft3_scratch_len | complex elements; point dot target is radians | EPS; D one to three; finite coordinates; phase and grid limits | f64 geometry; f32/f64 eps limits; integer size | definition | radians;2^32;[1e-12, 0.1];[1e-5, 0.1]
line::nufft1 | point radians; value input unit | EPS; finite inputs; matched lengths; nonempty out; sufficient scratch | FAST | UNREAD: all refs read none; no full derivation | radians;f64;rounded once;f32;# Errors;# Examples
line::nufft2 | point radians; value input unit | EPS; finite inputs; nonempty modes; out matches points; sufficient scratch | FAST | UNREAD: all refs read none; no full derivation | radians;f64;rounded once;f32;# Errors;# Examples
grid::nufft1_2d | point radians; value input unit | EPS; two positive axes; finite inputs; exact lengths; checked sizes; sufficient scratch | FAST | UNREAD: all refs read none; no full derivation | radians;f64;rounded once;f32;# Errors;# Examples
grid::nufft2_2d | point radians; value input unit | EPS; two positive axes; finite inputs; exact lengths; checked sizes; sufficient scratch | FAST | UNREAD: all refs read none; no full derivation | radians;f64;rounded once;f32;# Errors;# Examples
grid::nufft1_3d | point radians; value input unit | EPS; three positive axes; finite inputs; exact lengths; checked sizes; sufficient scratch | FAST | UNREAD: all refs read none; no full derivation | radians;f64;rounded once;f32;# Errors;# Examples
grid::nufft2_3d | point radians; value input unit | EPS; three positive axes; finite inputs; exact lengths; checked sizes; sufficient scratch | FAST | UNREAD: all refs read none; no full derivation | radians;f64;rounded once;f32;# Errors;# Examples
targets::nufft3 | point dot target radians; value strength unit | EPS; D one to three; finite coordinates/values; phase/grid limits; out matches targets | FAST | UNREAD: all refs read none; no full derivation | radians;f64;rounded once;f32;# Errors;# Examples
plan::Plan1::execute1 | point radians; value input unit | plan setup limits; strengths match points; out matches modes; finite strengths | FAST | UNREAD: all refs read none; no full derivation | radians;f64;rounded once;f32;# Errors;# Examples
plan::Plan1::execute2 | point radians; value input unit | plan setup limits; modes match n; out matches points; finite modes | FAST | UNREAD: all refs read none; no full derivation | radians;f64;rounded once;f32;# Errors;# Examples
plan::nufft1_batch | point radians; value input unit | EPS; positive count; lengths divisible by count; plan buffer and finite input rules | FAST | UNREAD: all refs read none; no full derivation | radians;f64;rounded once;f32;# Errors;# Examples
plan::nufft2_batch | point radians; value input unit | EPS; positive count; per-vector mode count positive; plan buffer and finite input rules | FAST | UNREAD: all refs read none; no full derivation | radians;f64;rounded once;f32;# Errors;# Examples
line::nufft1_u | value input unit; variance squared unit; position deviations radians | nufft1 limits; valid deviations; variance matches out; scratch for doubled modes | FAST; U; value bits same as plain form | same-as nufft1 | radians;f64;f32;# Errors;# Examples
line::nufft2_u | value input unit; variance squared unit; position deviations radians | nufft2 limits; valid deviations; variance matches out; scratch for doubled modes | FAST; U; value bits same as plain form | same-as nufft2 | radians;f64;f32;# Errors;# Examples
grid::nufft1_2d_u | value input unit; variance squared unit; position deviations radians | nufft1_2d limits; one or per-input finite nonnegative deviations; exact variance length | FAST; U; value bits same as plain form | same-as nufft1_2d | radians;f64;f32;# Errors;# Examples
grid::nufft2_2d_u | value input unit; variance squared unit; position deviations radians | nufft2_2d limits; one or per-input finite nonnegative deviations; exact variance length | FAST; U; value bits same as plain form | same-as nufft2_2d | radians;f64;f32;# Errors;# Examples
grid::nufft1_3d_u | value input unit; variance squared unit; position deviations radians | nufft1_3d limits; one or per-input finite nonnegative deviations; exact variance length | FAST; U; value bits same as plain form | same-as nufft1_3d | radians;f64;f32;# Errors;# Examples
grid::nufft2_3d_u | value input unit; variance squared unit; position deviations radians | nufft2_3d limits; one or per-input finite nonnegative deviations; exact variance length | FAST; U; value bits same as plain form | same-as nufft2_3d | radians;f64;f32;# Errors;# Examples
targets::nufft3_u | point dot target radians; strength deviation input unit; variance squared unit | nufft3 limits; one or per-input finite nonnegative deviations; variance matches out | FAST; U; value bits same as plain form | same-as nufft3 | radians;f64;f32;# Errors;# Examples
plan::Plan1::execute1_u | value input unit; variance squared unit; position deviations radians | execute1 limits; valid deviations; scratch for 2*n+1 modes | FAST; U; value bits same as plain form | same-as Plan1::execute1 | radians;f64;f32;# Errors;# Examples
plan::Plan1::execute2_u | value input unit; variance squared unit; position deviations radians | execute2 limits; valid deviations; Rising order only | FAST; U; value bits same as plain form | same-as Plan1::execute2 | radians;f64;f32;# Errors;# Examples
plan::nufft1_batch_u | value input unit; variance squared unit; position deviations radians | batch limits; shared deviations; zero position deviations; shared n variances | FAST; U; value bits same as plain form | same-as nufft1_batch | radians;f64;f32;# Errors;# Examples
plan::nufft2_batch_u | value input unit; variance squared unit; position deviations radians | batch limits; shared deviations; zero position deviations; Rising only; shared point variances | FAST; U; value bits same as plain form | same-as nufft2_batch | radians;f64;f32;# Errors;# Examples
plan::Plan1::new | point radians; eps dimensionless | EPS; n positive; scratch per size helper; no plan on error | FAST setup; stores caller eps | definition | [1e-12, 0.1];[1e-5, 0.1];rounded once
plan::Plan1::set_points | point radians; order in indices | finite points; enough order capacity; old points preserved on error | FAST geometry; sort affects sum order | definition | finite;order buffer;rounded once
";

#[cfg(test)]
fn public_item_sources() -> [(&'static str, &'static str); 11] {
    [
        ("number", include_str!("../src/number.rs")),
        ("complex", include_str!("../src/complex.rs")),
        ("error", include_str!("../src/error.rs")),
        ("float", include_str!("../src/float.rs")),
        ("nudft", include_str!("../src/nudft.rs")),
        ("uncertainty", include_str!("../src/uncertainty.rs")),
        ("line", include_str!("../src/line.rs")),
        ("grid", include_str!("../src/grid.rs")),
        ("plan", include_str!("../src/plan.rs")),
        ("targets", include_str!("../src/targets.rs")),
        ("lib", include_str!("../src/lib.rs")),
    ]
}

#[cfg(test)]
fn public_exports() -> std::collections::BTreeSet<String> {
    include_str!("../src/lib.rs")
        .split("pub use ")
        .skip(1)
        .flat_map(|part| {
            let statement = part.split(';').next().unwrap();
            let names = statement.split_once("::").unwrap().1;
            names
                .trim_matches(['{', '}', ' ', '\n'])
                .split(',')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .filter(|name| {
                    let generated = [
                        include_str!("../src/generated/grid.rs"),
                        include_str!("../src/generated/line.rs"),
                        include_str!("../src/generated/nudft.rs"),
                        include_str!("../src/generated/plan.rs"),
                    ];
                    !((name.ends_with("_f32") || name.ends_with("_ratio"))
                        && generated
                            .iter()
                            .any(|source| source.contains(&format!("pub fn {name}("))))
                })
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Find the contract, across attributes, without reading implementation text as documentation.
#[cfg(test)]
fn item_doc(source: &str, name: &str) -> String {
    let lines: Vec<_> = source.lines().collect();
    let at = lines
        .iter()
        .position(|line| {
            let line = line.trim_start();
            [
                "pub fn ",
                "pub const fn ",
                "pub struct ",
                "pub enum ",
                "pub trait ",
            ]
            .iter()
            .any(|prefix| {
                line.strip_prefix(prefix)
                    .is_some_and(|tail| tail.split(['<', '(', ' ', ':']).next() == Some(name))
            }) || line
                .strip_prefix("pub use ")
                .is_some_and(|tail| tail.trim_end_matches(';').ends_with(&format!("::{name}")))
        })
        .unwrap_or_else(|| panic!("missing public declaration {name}"));
    let mut doc = lines[..at]
        .iter()
        .rev()
        .take_while(|line| {
            let line = line.trim();
            line.starts_with("///") || line.starts_with("#[") || line.is_empty()
        })
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    if !lines[at].contains("fn ") {
        for line in lines[at + 1..].iter().take_while(|line| **line != "}") {
            if line.trim_start().starts_with("///") {
                doc.push('\n');
                doc.push_str(line);
            }
        }
    }
    doc
}

#[cfg(test)]
fn audit_public_items() {
    let exports = public_exports();
    let sources = public_item_sources();
    let mut audited = std::collections::BTreeSet::new();
    for row in PUBLIC_ITEM_AUDIT.lines().filter(|line| !line.is_empty()) {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 6, "audit columns: {row}");
        assert!(
            cells.iter().all(|cell| !cell.is_empty()),
            "empty audit: {row}"
        );
        let (module, item) = cells[0].split_once("::").unwrap();
        let name = item.rsplit("::").next().unwrap();
        let source = sources.iter().find(|(m, _)| *m == module).unwrap().1;
        let doc = item_doc(source, name);
        assert!(!doc.is_empty(), "missing contract: {item}");
        for excerpt in cells[5].split(';') {
            assert!(
                doc.contains(excerpt),
                "{item}: missing contract excerpt {excerpt}"
            );
        }
        assert!(audited.insert(item.to_owned()), "duplicate audit: {item}");
        if !item.contains("::") {
            assert!(exports.contains(item), "audit of non-export {item}");
        }
        audit_item_bibliography(item, cells[4]);
    }
    let top: std::collections::BTreeSet<_> = audited
        .iter()
        .filter(|name| !name.contains("::"))
        .cloned()
        .collect();
    assert_eq!(top, exports, "every public re-export needs an audit");
    audit_associated_items(&audited);
}

#[cfg(test)]
fn audit_associated_items(audited: &std::collections::BTreeSet<String>) {
    let mut found = std::collections::BTreeSet::new();
    for (module, source) in public_item_sources() {
        if !["complex", "plan"].contains(&module) {
            continue;
        }
        let owner = if module == "complex" {
            "Complex"
        } else {
            "Plan1"
        };
        for line in source.lines().filter(|line| line.starts_with("    pub ")) {
            if let Some(tail) = line
                .trim()
                .strip_prefix("pub fn ")
                .or_else(|| line.trim().strip_prefix("pub const fn "))
            {
                let name = tail.split(['(', '<']).next().unwrap();
                found.insert(format!("{owner}::{name}"));
            }
        }
    }
    let expected: std::collections::BTreeSet<_> = audited
        .iter()
        .filter(|name| name.contains("::"))
        .cloned()
        .collect();
    assert_eq!(
        found, expected,
        "every inherent public function needs an audit"
    );
}

/// The text of a joined file: `tools/parts.py` makes it from its folder, also in a fresh clone.
#[cfg(test)]
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{name}: tools/parts.py failed");
    String::from_utf8(out.stdout).unwrap()
}

#[cfg(test)]
fn audit_item_bibliography(item: &str, status: &str) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate.sh").is_file() {
        // The archive excludes the bibliography. Retained audit and rustdoc still run there.
        return;
    }
    let functions = joined("docs/bibliography/functions.toml");
    let header = format!("[\"{item}\"]");
    let entry = functions
        .split_once(&header)
        .map(|(_, tail)| tail.split("\n[\"").next().unwrap());
    if let Some(entry) = entry {
        for reference in entry.lines().filter(|line| line.contains("work = ")) {
            assert!(
                reference.contains("read = \"none\""),
                "{item}: re-audit read status"
            );
            assert!(
                reference.contains("locator = \"missing\""),
                "{item}: re-audit locator"
            );
        }
        if let Some(method) = entry.lines().find_map(|line| {
            line.strip_prefix("method = \"")
                .and_then(|tail| tail.strip_suffix('"'))
        }) {
            let (path, heading) = method.split_once('#').unwrap();
            let text = std::fs::read_to_string(root.join(path)).unwrap();
            assert!(
                text.lines().any(|line| {
                    line.strip_prefix("## ")
                        .is_some_and(|title| title.to_lowercase().replace("::", "") == heading)
                }),
                "{item}: missing method heading"
            );
        }
        if status.starts_with("UNREAD") {
            assert!(
                entry.contains("read = \"none\""),
                "{item}: unread status changed"
            );
            let missing = joined("docs/missing-citations.txt");
            assert!(
                missing
                    .lines()
                    .any(|line| line.starts_with(&format!("{item}\t")))
            );
        } else if let Some(base) = status.strip_prefix("same-as ") {
            assert!(entry.contains(&format!("of = \"{base}\"")));
            audit_item_bibliography(base, "UNREAD");
        } else {
            assert!(
                entry.contains(&format!("kind = \"{status}\"")),
                "{item}: kind mismatch"
            );
        }
    } else {
        assert!(
            status.starts_with("no entry:"),
            "{item}: missing bibliography entry"
        );
    }
}

/// Given binding pages, when audited, then each states calls and error kinds.
#[test]
fn binding_doc_contract() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate.sh").is_file() {
        // The crate archive contains Rust docs, rather than binding pages.
        println!(
            "package contract: Rust documentation checked; binding pages are source-tree only"
        );
        public_doc_contract();
        assert!(include_str!("../README.md").contains("nudft1_direct"));
        return;
    }
    for (page, required) in [
        (
            std::fs::read_to_string(root.join("docs/c-api.md")).unwrap(),
            vec![
                "nufft1",
                "nufft2",
                "nufft3",
                "polar",
                "RM_NUFFT_INVALID_INPUT",
                "RM_NUFFT_LENGTH",
                "RM_NUFFT_OVERFLOW",
            ],
        ),
        (
            std::fs::read_to_string(root.join("docs/go.md")).unwrap(),
            vec![
                "Nufft1",
                "Nufft2",
                "Nufft3",
                "NewPolar",
                "InvalidInputError",
                "LengthError",
                "OverflowError",
            ],
        ),
        (
            std::fs::read_to_string(root.join("go/README.md")).unwrap(),
            vec![
                "Nufft1",
                "Nufft2",
                "Nufft3",
                "NewPolar",
                "InvalidInputError",
                "LengthError",
                "OverflowError",
            ],
        ),
        (
            std::fs::read_to_string(root.join("wasm/js/README.md")).unwrap(),
            vec![
                "nufft1",
                "nufft2",
                "nufft3",
                "polar",
                "InvalidInput",
                "Length",
                "Overflow",
            ],
        ),
    ] {
        for word in required {
            assert!(page.contains(word), "binding page misses {word}");
        }
    }
    binding_sentence_sample();
}

/// Check the retained prose sample against its pages and the 25-word limit.
#[cfg(test)]
fn binding_sentence_sample() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = std::fs::read_to_string(root.join("docs/sverif/report.md")).unwrap();
    let sample = report
        .split("<!-- sentence-sample:start -->")
        .nth(1)
        .unwrap();
    let sample = sample.split("<!-- sentence-sample:end -->").next().unwrap();
    let sentences: Vec<_> = sample
        .lines()
        .filter(|line| line.starts_with("| S"))
        .collect();
    assert_eq!(sentences.len(), 20);
    for row in sentences {
        let cells: Vec<_> = row.split('|').collect();
        let sentence = cells[3].trim();
        let words = sentence.split_whitespace().count();
        assert!((1..=25).contains(&words), "{row}: {words} words");
        let page = match cells[2].trim() {
            "README.md" => include_str!("../README.md").to_owned(),
            "docs/go.md" => std::fs::read_to_string(root.join("docs/go.md")).unwrap(),
            "docs/c-api.md" => std::fs::read_to_string(root.join("docs/c-api.md")).unwrap(),
            "wasm/js/README.md" => std::fs::read_to_string(root.join("wasm/js/README.md")).unwrap(),
            "go/README.md" => std::fs::read_to_string(root.join("go/README.md")).unwrap(),
            other => panic!("unknown sample page {other}"),
        };
        let normalized = page.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            normalized.contains(sentence),
            "sample is not verbatim: {row}"
        );
    }
}

/// Given temporary oracle regeneration, when compared, then all numeric rows agree.
#[test]
fn fixture_oracle_contract() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate.sh").is_file() {
        // Validate packaged data without an interpreter or the source-only generator.
        println!("package contract: fixture rows checked; oracle regeneration is source-tree only");
        let data = include_str!("fixtures/values.tsv");
        assert!(data.starts_with("# generator: tools/oracle/gen_fixtures.py"));
        assert_eq!(data.lines().skip(2).count(), 128);
        for line in data.lines().skip(2) {
            assert_eq!(line.split('\t').count(), 5);
        }
        batch_oracle_reuse();
        return;
    }
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/sverif/fresh_points.py", "--audit-fixtures"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("numeric rows match: 128"), "{text}");
    assert!(text.contains("batch-named rows: 0"), "{text}");
    assert!(text.contains("metadata:"), "{text}");
    assert!(text.contains("batch_oracle_reuse"));
}

/// Batch vectors reuse each plain line oracle row, for both signs and precisions.
#[cfg(test)]
fn batch_oracle_rows<T: Float>(eps: T) {
    for name in ["type1_1d", "type2_1d"] {
        let rows = common::rows(name);
        assert!(!rows.is_empty());
        for row in rows {
            let sign = if row.args[0] == "1" {
                Sign::Plus
            } else {
                Sign::Minus
            };
            let n: usize = row.args[1].parse().unwrap();
            let points: Vec<T> = common::list::<f64>(row.args[2])
                .into_iter()
                .map(T::from_f64)
                .collect();
            let data = cplx::<T>(&common::list::<f64>(row.args[3]));
            let expected = cplx::<f64>(&common::list::<f64>(row.value));
            let mut out = vec![Complex::ZERO; 2 * expected.len()];
            let mut order = vec![0; points.len()];
            let mut scratch = vec![Complex::ZERO; nufft_scratch_len(n, eps).unwrap()];
            let setup = BatchSetup {
                count: 2,
                sign,
                eps,
                mode_order: ModeOrder::Rising,
            };
            let memory = Memory {
                order: &mut order,
                scratch: &mut scratch,
            };
            let input = [data.as_slice(), data.as_slice()].concat();
            if name == "type1_1d" {
                nufft1_batch(&points, &input, setup, &mut out, memory).unwrap();
            } else {
                nufft2_batch(&points, &input, setup, &mut out, memory).unwrap();
            }
            let limit = eps.to_f64() * row.scale.parse::<f64>().unwrap();
            for (got, want) in out.iter().zip(expected.iter().cycle()) {
                assert!((got.re.to_f64() - want.re).abs() <= limit, "{name}");
                assert!((got.im.to_f64() - want.im).abs() <= limit, "{name}");
            }
        }
    }
}

#[test]
fn batch_oracle_reuse() {
    batch_oracle_rows(1e-12_f64);
    batch_oracle_rows(1e-5_f32);
}

/// D2.10: ten fresh direct-uncertainty rows (five cases, both signs) from the 40-digit oracle.
/// The direct sum meets 64 f64 epsilons of the row scale; the fast form meets eps of it.
#[test]
fn fresh_direct_uncertainty() {
    let rows: Vec<Fresh> = fresh_rows()
        .into_iter()
        .filter(|r| r.name == "direct_u_1d")
        .collect();
    assert_eq!(rows.len(), 10);
    assert!(rows.iter().any(|r| matches!(r.sign, Sign::Plus)));
    assert!(rows.iter().any(|r| matches!(r.sign, Sign::Minus)));
    for r in &rows {
        let (n, m) = (r.shape[0], r.shape[1]);
        let c: Vec<Complex<f64>> = r.data[..2 * n]
            .chunks_exact(2)
            .map(|p| Complex::new(p[0], p[1]))
            .collect();
        let sd: Vec<Complex<f64>> = r.data[2 * n..4 * n]
            .chunks_exact(2)
            .map(|p| Complex::new(p[0], p[1]))
            .collect();
        let sp = &r.data[4 * n..5 * n];
        let std_dev = InputStdDev {
            strengths: &sd,
            points: sp,
        };
        let vscale = r.value[2 * m..].iter().fold(1.0_f64, |a, v| a.max(v.abs()));
        let mut out = vec![Complex::ZERO; m];
        let mut var = vec![ComplexVariance::ZERO; m];
        nudft1_direct_u(&r.points, &c, std_dev, r.sign, &mut out, &mut var).unwrap();
        let tol = 64.0 * f64::EPSILON;
        for (k, (o, v)) in out.iter().zip(&var).enumerate() {
            for (got, want, s) in [
                (o.re, r.value[2 * k], r.scale),
                (o.im, r.value[2 * k + 1], r.scale),
                (v.re, r.value[2 * m + 3 * k], vscale),
                (v.im, r.value[2 * m + 3 * k + 1], vscale),
                (v.covariance, r.value[2 * m + 3 * k + 2], vscale),
            ] {
                assert!((got - want).abs() <= tol * s, "mode {k}: {got} vs {want}");
            }
        }
        // The fast form: values at the spec bound, variance at the same relative bound.
        let eps = 1e-10;
        let mut sc = vec![Complex::ZERO; 4 * nufft_scratch_len(2 * m + 1, eps).unwrap()];
        let mut fo = vec![Complex::ZERO; m];
        let mut fv = vec![ComplexVariance::ZERO; m];
        nufft1_u(
            &r.points, &c, std_dev, r.sign, eps, &mut fo, &mut fv, &mut sc,
        )
        .unwrap();
        for (k, (o, v)) in fo.iter().zip(&fv).enumerate() {
            for (got, want, s) in [
                (o.re, r.value[2 * k], r.scale),
                (o.im, r.value[2 * k + 1], r.scale),
                (v.re, r.value[2 * m + 3 * k], vscale),
                (v.im, r.value[2 * m + 3 * k + 1], vscale),
                (v.covariance, r.value[2 * m + 3 * k + 2], vscale),
            ] {
                assert!(
                    (got - want).abs() <= eps * s,
                    "fast mode {k}: {got} vs {want}"
                );
            }
        }
    }
}

/// F8: the pure Go direct sum must report the native overflow instead of success.
#[test]
fn pure_go_direct_overflow_is_named() {
    // The native error remains checked in the Rust-only crate archive.
    for sign in [Sign::Plus, Sign::Minus] {
        for value in [Complex::new(f64::MAX, 0.0), Complex::new(0.0, f64::MAX)] {
            let mut out = [Complex::ZERO; 3];
            assert_eq!(
                nudft1_direct(&[0.0, 0.0], &[value, value], sign, &mut out),
                Err(Error::Overflow {
                    function: "nudft1_direct"
                })
            );
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate.sh").is_file() {
        // Go sources and its toolchain are outside the Rust package contract.
        println!("package contract: native overflow checked; Go probe is source-tree only");
        return;
    }
    let folder = root.join("target/sverif-go-overflow");
    std::fs::create_dir_all(&folder).unwrap();
    let source = folder.join("main.go");
    std::fs::write(
        &source,
        r#"package main
import (
    "fmt"
    "math"
    n "ricemath.com/nufft"
)
func main() {
    points := []float64{0, 0}
    values := []n.Complex[float64]{{Re: math.MaxFloat64}, {Re: math.MaxFloat64}}
    out := make([]n.Complex[float64], 3)
    err := n.Nudft1Direct(points, values, n.SignPlus, out)
    fmt.Println(err)
}
"#,
    )
    .unwrap();
    let output = std::process::Command::new("go")
        .arg("run")
        .arg(&source)
        .current_dir(root.join("go"))
        .env("GOPROXY", "off")
        .env("GOTOOLCHAIN", "local")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        "nudft1_direct: the value does not fit"
    );
}
