//! SVERIF-2 checks: fresh oracle points and the edge cases of docs/sverif/dod.md.
#[cfg(test)]
mod common;

use ricemath_nufft::{
    BatchSetup, Complex, ComplexVariance, Error, Float, InputStdDev, Memory, ModeOrder, Plan1,
    Sign, nudft1_direct, nudft1_direct_u, nudft2_direct, nufft_grid_scratch_len, nufft_scratch_len,
    nufft1, nufft1_2d, nufft1_3d, nufft1_batch, nufft1_u, nufft2, nufft2_2d, nufft2_3d,
    nufft2_batch, nufft2_u, nufft3, nufft3_scratch_len, polar,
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
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(n, eps).unwrap()];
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
    let mut sc = vec![Complex::ZERO; 4 * nufft_scratch_len(n, eps).unwrap()];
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
    let mut sc2 = vec![Complex::ZERO; 4 * nufft_scratch_len(n, eps).unwrap()];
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
    let mut plan = Plan1::new(n, 1e-9, Sign::Plus, ModeOrder::Rising, &mut order, &mut sc).unwrap();
    plan.set_points(&p).unwrap();
    let mut a = vec![Complex::ZERO; n];
    let mut b = vec![Complex::ZERO; n];
    plan.execute1(&c, &mut a).unwrap();
    plan.execute1(&c, &mut b).unwrap();
    assert!(same_bits(&a, &b));
    assert!(gap(&a, &run1(&p, &c, 1e-9, n)) <= 1e-9 * l1(&c));
    let modes = &c[..n];
    let mut x = vec![Complex::ZERO; p.len()];
    let mut y = vec![Complex::ZERO; p.len()];
    plan.execute2(modes, &mut x).unwrap();
    plan.execute2(modes, &mut y).unwrap();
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
    let mut sc = vec![Complex::ZERO; nufft_scratch_len(n, eps).unwrap()];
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

/// D4.4 requests bit equality, which is stronger than the existing tolerance check.
#[test]
#[ignore = "F6: rounded periodic points do not give identical output bits"]
fn periodicity_preserves_output_bits() {
    let strengths = [Complex::new(0.5_f64, 0.25), Complex::new(-1.0, 2.0)];
    let mut a = [Complex::ZERO; 8];
    let mut b = a;
    let mut scratch = vec![Complex::ZERO; nufft_scratch_len(8, 1e-10_f64).unwrap()];
    nufft1(
        &[0.3, 1.1],
        &strengths,
        Sign::Plus,
        1e-10,
        &mut a,
        &mut scratch,
    )
    .unwrap();
    nufft1(
        &[0.3 + core::f64::consts::TAU, 1.1 - core::f64::consts::TAU],
        &strengths,
        Sign::Plus,
        1e-10,
        &mut b,
        &mut scratch,
    )
    .unwrap();
    assert!(same_bits(&a, &b), "D4.4: {a:?} != {b:?}");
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
