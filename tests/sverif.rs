//! SVERIF-2 checks: fresh oracle points and the edge cases of docs/sverif/dod.md.
#[cfg(test)]
mod common;

use ricemath_nufft::{
    Complex, ComplexVariance, Error, Float, Sign, nudft1_direct, nudft2_direct,
    nufft_grid_scratch_len, nufft_scratch_len, nufft1, nufft1_2d, nufft1_3d, nufft2, nufft2_2d,
    nufft2_3d, nufft3, nufft3_scratch_len, polar,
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
    let limit = 10.0 * eps.to_f64() * r.scale;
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
            let tol = 1e-3_f64.max(100.0 * eps.to_f64());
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
    let mut s32 = vec![Complex::ZERO; 4096];
    nufft1(&q, &t, Sign::Plus, 1e-5, &mut o32, &mut s32).unwrap();
    let e = nufft1(&q, &t, Sign::Plus, 1e-6_f32, &mut o32, &mut s32);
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
    assert!(matches!(e, Err(Error::Length { .. })), "{e:?}");
    let e = nufft_grid_scratch_len([usize::MAX, 2], 1e-6_f64);
    assert!(
        matches!(e, Err(Error::Overflow { .. } | Error::InvalidInput { .. })),
        "{e:?}"
    );
    let e = nufft_grid_scratch_len([0, 2], 1e-6_f64);
    assert!(matches!(e, Err(Error::InvalidInput { .. })), "{e:?}");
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

#[test]
fn periodicity_gives_same_result() {
    let tau = core::f64::consts::TAU;
    let s = [Complex::new(0.5_f64, 0.25), Complex::new(-1.0, 2.0)];
    let mut a = [Complex::ZERO; 8];
    let mut b = a;
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(8, 1e-10_f64).unwrap()];
    nufft1(&[0.3, 1.1], &s, Sign::Plus, 1e-10, &mut a, &mut sc).unwrap();
    nufft1(
        &[0.3 + tau, 1.1 - tau],
        &s,
        Sign::Plus,
        1e-10,
        &mut b,
        &mut sc,
    )
    .unwrap();
    for (x, y) in a.iter().zip(b) {
        assert!((x.re - y.re).abs() < 1e-8 && (x.im - y.im).abs() < 1e-8);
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
    assert!(polar(Complex::new(0.0, 0.0), z).is_err());
    let neg = ComplexVariance {
        re: -1.0_f64,
        im: 0.0,
        covariance: 0.0,
    };
    assert!(polar(Complex::new(1.0, 1.0), neg).is_err());
    let nan = ComplexVariance {
        re: f64::NAN,
        im: 0.0,
        covariance: 0.0,
    };
    assert!(polar(Complex::new(1.0, 1.0), nan).is_err());
    let p = polar(Complex::new(-3.0, 4.0), z).unwrap();
    assert!((p.amplitude - 5.0).abs() < 1e-15 && p.amplitude_std_dev == 0.0);
}

/// Largest finite strengths: a correct result or an error, never `Ok` with a non-finite output.
#[test]
#[ignore = "SVERIF F1: nufft1 returns Ok with NaN in out for strengths of f64::MAX"]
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
        r.is_err() || out.iter().all(|c| c.re.is_finite() && c.im.is_finite()),
        "{r:?} {out:?}"
    );
}

/// The same for f32.
#[test]
#[ignore = "SVERIF F1: nufft1 returns Ok with NaN in out for strengths of f32::MAX"]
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
        r.is_err() || out.iter().all(|c| c.re.is_finite() && c.im.is_finite()),
        "{r:?} {out:?}"
    );
}

/// A point of 1e300: the fast result must match the direct sum (libm reduction).
#[test]
#[ignore = "SVERIF F2: nufft1 reduces a point of 1e300 modulo 2 pi with the rounded constant"]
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
#[ignore = "SVERIF F3: nudft1_direct returns Ok with NaN in out for a point of f64::MAX"]
fn direct_sum_never_gives_ok_with_nan() {
    let mut out = [Complex::ZERO; 4];
    let r = nudft1_direct(&[f64::MAX], &[Complex::new(1.0, 0.0)], Sign::Plus, &mut out);
    assert!(
        r.is_err() || out.iter().all(|c| c.re.is_finite() && c.im.is_finite()),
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
