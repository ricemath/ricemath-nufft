//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

// The C names of the plain functions in these sweeps: grid_scratch_len_2d, grid_scratch_len_3d, scratch_len,
// nufft3_1d, nufft3_2d, nufft3_3d, nufft3_scratch_len_1d, nufft3_scratch_len_2d, nufft3_scratch_len_3d,
// nufft1_2d, nufft1_3d, nufft2_2d, nufft2_3d.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_nufft::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// 0, -1 (the largest value) and the smallest and largest values of `usize`, with some others.
#[cfg(target_pointer_width = "64")]
const LARGE_WHOLE: usize = 1 << 32;
#[cfg(target_pointer_width = "32")]
const LARGE_WHOLE: usize = u32::MAX as usize - 2;

const WHOLE: [usize; 9] = [
    0,
    1,
    2,
    usize::MAX,
    usize::MAX - 1,
    usize::MAX / 2,
    1 << 31,
    LARGE_WHOLE,
    u32::MAX as usize,
];

/// Runs the call; a panic gives the name of the function.
#[cfg(test)]
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
#[cfg(test)]
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// A small whole number as a float.
#[cfg(test)]
fn f(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

#[cfg(test)]
fn z(n: usize) -> Vec<Complex<f64>> {
    vec![Complex::ZERO; n]
}

#[cfg(test)]
fn c(re: f64, im: f64) -> Complex<f64> {
    Complex::new(re, im)
}

/// Complex values of a vector, the first one from the arguments.
#[cfg(test)]
fn with_first(first: Complex<f64>, n: usize) -> Vec<Complex<f64>> {
    let mut all: Vec<Complex<f64>> = (1..n).map(|i| c(0.31 * f(i) - 0.4, 0.17 * f(i))).collect();
    all.insert(0, first);
    all
}

/// The modes and the values of a plan.
type Both = (Vec<Complex<f64>>, Vec<Complex<f64>>);

#[cfg(test)]
fn plan(eps: f64, p: f64, re: f64, im: f64) -> Result<Both, Error> {
    let mut order = [0_usize; 2];
    let mut scratch = z(512);
    let mut plan = Plan1::new(3, eps, Sign::Plus, ModeOrder::Fft, &mut order, &mut scratch)?;
    let points = [p, 0.3];
    plan.set_points(&points)?;
    let (mut modes, mut values) = (z(3), z(2));
    plan.execute1(&[c(re, im), c(0.5, -0.3)], &mut modes)?;
    plan.execute2(&[c(re, im), c(0.2, 0.1), c(-0.4, 0.9)], &mut values)?;
    Ok((modes, values))
}

#[test]
fn scratch_lengths_and_polar() {
    sweeps! {
        nufft_scratch_len(e = 1e-6) => nufft_scratch_len(16, e);
        nufft_grid_scratch_len(e = 1e-3) => nufft_grid_scratch_len([3, 4], e);
        nufft_grid_scratch_len_3d(e = 1e-3) => nufft_grid_scratch_len([3, 4, 2], e);
        nufft3_scratch_len(p = 0.5, t = 0.7, e = 1e-6) => nufft3_scratch_len(&[[p]], &[[t]], e);
        nufft3_scratch_len_2d(p = 0.5, t = 0.7, e = 1e-6) => nufft3_scratch_len(&[[p, 0.1]], &[[0.2, t]], e);
        nufft3_scratch_len_3d(p = 0.5, t = 0.7, e = 1e-6) => nufft3_scratch_len(&[[p, 0.1, 0.3]], &[[0.2, t, 0.4]], e);
        polar(re = 0.7, im = -0.2, vr = 0.01, vi = 0.02, cv = 0.001) => polar(c(re, im), ComplexVariance { re: vr, im: vi, covariance: cv });
    }
}

#[test]
fn one_dimension() {
    sweeps! {
        nufft1(p = 0.3, q = -1.1, re = 0.7, im = -0.2, e = 1e-6) => {
            let mut out = z(3);
            nufft1(&[p, q], &[c(re, im), c(0.5, -0.3)], Sign::Plus, e, &mut out, &mut z(512)).map(|()| out)
        };
        nufft2(p = 0.3, q = -1.1, re = 0.7, im = -0.2, e = 1e-6) => {
            let mut out = z(2);
            nufft2(&[p, q], &[c(re, im), c(0.2, 0.1), c(-0.4, 0.9)], Sign::Minus, e, &mut out, &mut z(512)).map(|()| out)
        };
        nudft1_direct(p = 0.3, q = -1.1, re = 0.7, im = -0.2) => {
            let mut out = z(3);
            nudft1_direct(&[p, q], &[c(re, im), c(0.5, -0.3)], Sign::Plus, &mut out).map(|()| out)
        };
        nudft2_direct(p = 0.3, q = -1.1, re = 0.7, im = -0.2) => {
            let mut out = z(2);
            nudft2_direct(&[p, q], &[c(re, im), c(0.2, 0.1), c(-0.4, 0.9)], Sign::Minus, &mut out).map(|()| out)
        };
        plan_new_set_points_execute(e = 1e-6, p = 0.3, re = 0.7, im = -0.2) => plan(e, p, re, im);
        nufft1_batch(p = 0.3, re = 0.7, im = -0.2, e = 1e-6) => {
            let mut out = z(6);
            let memory = Memory { order: &mut [0], scratch: &mut z(512) };
            let setup = BatchSetup { count: 2, sign: Sign::Plus, eps: e, mode_order: ModeOrder::Rising };
            nufft1_batch(&[p], &[c(re, im), c(0.5, 0.1)], setup, &mut out, memory).map(|()| out)
        };
        nufft2_batch(p = 0.3, re = 0.7, im = -0.2, e = 1e-6) => {
            let mut out = z(2);
            let memory = Memory { order: &mut [0], scratch: &mut z(512) };
            let setup = BatchSetup { count: 2, sign: Sign::Minus, eps: e, mode_order: ModeOrder::Fft };
            nufft2_batch(&[p], &[c(re, im), c(0.5, 0.1), c(0.2, 0.3), c(0.1, 0.0), c(0.9, 0.2), c(0.3, 0.3)], setup, &mut out, memory).map(|()| out)
        };
    }
}

#[test]
fn one_dimension_with_uncertainty() {
    sweeps! {
        nufft1_u(p = 0.3, re = 0.7, im = -0.2, sr = 0.01, si = 0.02, sp = 0.001, e = 1e-6) => {
            let (mut out, mut variance) = (z(3), vec![ComplexVariance::ZERO; 3]);
            let std_dev = InputStdDev { strengths: &[c(sr, si)], points: &[sp] };
            nufft1_u(&[p], &[c(re, im)], std_dev, Sign::Plus, e, &mut out, &mut variance, &mut z(512)).map(|()| (out, variance))
        };
        nufft2_u(p = 0.3, re = 0.7, im = -0.2, sr = 0.01, sp = 0.001, e = 1e-6) => {
            let (mut out, mut variance) = (z(1), vec![ComplexVariance::ZERO; 1]);
            let std_dev = InputStdDev { strengths: &[c(sr, sr), c(sr, sr), c(sr, sr)], points: &[sp] };
            nufft2_u(&[p], &[c(re, im), c(0.2, 0.1), c(0.1, 0.4)], std_dev, Sign::Minus, e, &mut out, &mut variance, &mut z(512)).map(|()| (out, variance))
        };
        nudft1_direct_u(p = 0.3, re = 0.7, im = -0.2, sr = 0.01, sp = 0.001) => {
            let (mut out, mut variance) = (z(3), vec![ComplexVariance::ZERO; 3]);
            let std_dev = InputStdDev { strengths: &[c(sr, sr)], points: &[sp] };
            nudft1_direct_u(&[p], &[c(re, im)], std_dev, Sign::Plus, &mut out, &mut variance).map(|()| (out, variance))
        };
        execute1_u(p = 0.3, re = 0.7, sr = 0.01, sp = 0.001, e = 1e-6) => {
            let mut order = [0_usize; 1];
            let mut scratch = z(512);
            let mut plan = Plan1::new(3, e, Sign::Plus, ModeOrder::Rising, &mut order, &mut scratch)?;
            let points = [p];
            plan.set_points(&points)?;
            let (mut out, mut variance) = (z(3), vec![ComplexVariance::ZERO; 3]);
            let std_dev = InputStdDev { strengths: &[c(sr, sr)], points: &[sp] };
            plan.execute1_u(&[c(re, 0.1)], std_dev, &mut out, &mut variance).map(|()| (out, variance))
        };
    }
}

#[test]
fn two_and_three_dimensions() {
    sweeps! {
        nufft1_2d(p = 0.3, q = -1.1, re = 0.7, im = -0.2, e = 0.1) => {
            let mut out = z(6);
            nufft1_2d(&[[p, q]], &[c(re, im)], [2, 3], Sign::Plus, e, &mut out, &mut z(4000)).map(|()| out)
        };
        nufft2_2d(p = 0.3, q = -1.1, re = 0.7, im = -0.2, e = 0.1) => {
            let mut out = z(1);
            nufft2_2d(&[[p, q]], &with_first(c(re, im), 6), [2, 3], Sign::Minus, e, &mut out, &mut z(4000)).map(|()| out)
        };
        nufft1_3d(p = 0.3, re = 0.7, e = 0.1) => {
            let mut out = z(8);
            nufft1_3d(&[[p, -1.1, 0.4]], &[c(re, -0.2)], [2, 2, 2], Sign::Plus, e, &mut out, &mut z(30000)).map(|()| out)
        };
        nufft2_3d(p = 0.3, re = 0.7, e = 0.1) => {
            let mut out = z(1);
            nufft2_3d(&[[p, -1.1, 0.4]], &with_first(c(re, -0.2), 8), [2, 2, 2], Sign::Minus, e, &mut out, &mut z(30000)).map(|()| out)
        };
        nufft1_2d_u(p = 0.3, re = 0.7, im = -0.2, sr = 0.01, sp = 0.001, e = 0.1) => {
            let (mut out, mut variance) = (z(6), vec![ComplexVariance::ZERO; 6]);
            let std_dev = GridStdDev { strengths: &[c(sr, sr)], points: &[[sp, sp]] };
            nufft1_2d_u(&[[p, 0.2]], &[c(re, im)], [2, 3], std_dev, Sign::Plus, e, (&mut out, &mut variance), &mut z(4000)).map(|()| (out, variance))
        };
        nufft3_1d(p = 0.5, t = 0.7, re = 0.7, im = -0.2, e = 0.1) => {
            let mut out = z(1);
            nufft3(&[[p]], &[c(re, im)], &[[t]], Sign::Plus, e, &mut out, &mut z(4000)).map(|()| out)
        };
        nufft3_2d(p = 0.5, t = 0.7, re = 0.7, im = -0.2, e = 0.1) => {
            let mut out = z(1);
            nufft3(&[[p, 0.1]], &[c(re, im)], &[[0.2, t]], Sign::Minus, e, &mut out, &mut z(30000)).map(|()| out)
        };
        nufft3_3d(p = 0.5, t = 0.7, e = 0.1) => {
            let mut out = z(1);
            nufft3(&[[p, 0.1, 0.3]], &[c(0.7, -0.2)], &[[0.2, t, 0.4]], Sign::Plus, e, &mut out, &mut z(270_000)).map(|()| out)
        };
        nufft3_u(p = 0.5, t = 0.7, re = 0.7, sr = 0.01, sp = 0.001, e = 0.1) => {
            let (mut out, mut variance) = (z(1), vec![ComplexVariance::ZERO; 1]);
            let std_dev = GridStdDev { strengths: &[c(sr, sr)], points: &[[sp]] };
            nufft3_u(&[[p]], &[c(re, 0.1)], &[[t]], std_dev, Sign::Plus, e, (&mut out, &mut variance), &mut z(4000)).map(|()| (out, variance))
        };
    }
}

#[test]
fn whole_numbers() {
    let sign = Sign::Plus;
    for n in WHOLE {
        run("nufft_scratch_len", &[], || nufft_scratch_len(n, 1e-6_f64));
        for m in WHOLE {
            run("nufft_grid_scratch_len", &[], || {
                nufft_grid_scratch_len([n, m], 1e-6_f64)
            });
            run("nufft_grid_scratch_len", &[], || {
                nufft_grid_scratch_len([n, m, 3], 1e-6_f64)
            });
            run("nufft1_2d", &[], || {
                nufft1_2d(
                    &[[0.1, 0.2]],
                    &[c(1.0, 0.5)],
                    [n, m],
                    sign,
                    1e-6,
                    &mut z(8),
                    &mut z(64),
                )
                .map(|()| 0)
            });
            run("nufft2_3d", &[], || {
                nufft2_3d(
                    &[[0.1, 0.2, 0.3]],
                    &z(4),
                    [n, m, 2],
                    sign,
                    1e-6,
                    &mut z(1),
                    &mut z(64),
                )
                .map(|()| 0)
            });
            run("Plan1::new", &[], || {
                let (mut order, mut scratch) = ([0_usize; 2], z(64));
                Plan1::new(n, 1e-6, sign, ModeOrder::Rising, &mut order, &mut scratch).map(|_| ())
            });
            run("nufft1_batch", &[], || {
                let setup = BatchSetup {
                    count: n,
                    sign,
                    eps: 1e-6,
                    mode_order: ModeOrder::Fft,
                };
                let memory = Memory {
                    order: &mut [0],
                    scratch: &mut z(64),
                };
                nufft1_batch(&[0.1], &[c(1.0, 0.0)], setup, &mut z(m.min(64)), memory)
            });
        }
    }
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let sign = Sign::Minus;
    for n in 0..4 {
        let (p, s) = (vec![0.3; n], z(n));
        run("nufft1", &[], || {
            nufft1(&p, &s, sign, 1e-6, &mut z(n), &mut z(512))
        });
        run("nufft1 short", &[], || {
            nufft1(&p, &s, sign, 1e-6, &mut z(3), &mut z(n))
        });
        run("nufft1 values", &[], || {
            nufft1(&p, &z(2), sign, 1e-6, &mut z(3), &mut z(512))
        });
        run("nufft2", &[], || {
            nufft2(&p, &s, sign, 1e-6, &mut z(n), &mut z(512))
        });
        run("nufft2 out", &[], || {
            nufft2(&[0.3; 2], &z(3), sign, 1e-6, &mut z(n), &mut z(512))
        });
        run("nudft1_direct", &[], || {
            nudft1_direct(&p, &s, sign, &mut z(n))
        });
        run("nudft2_direct", &[], || {
            nudft2_direct(&p, &s, sign, &mut z(n))
        });
    }
}

#[test]
fn empty_lists_and_wrong_lengths_of_the_grid_and_batch_functions() {
    let sign = Sign::Minus;
    for n in 0..4 {
        let (p, s) = (vec![0.3; n], z(n));
        run("nufft3", &[], || {
            nufft3(
                &[[0.3, 0.1]; 2][..n.min(2)],
                &s,
                &[[0.5, 0.2]; 3][..n.min(3)],
                sign,
                1e-6,
                &mut z(n),
                &mut z(512),
            )
        });
        run("nufft1_2d", &[], || {
            nufft1_2d(
                &[[0.3, 0.1]; 3][..n.min(3)],
                &s,
                [n, 2],
                sign,
                1e-6,
                &mut z(n),
                &mut z(512),
            )
        });
        run("nufft2_3d", &[], || {
            nufft2_3d(
                &[[0.3, 0.1, 0.2]; 3][..n.min(3)],
                &s,
                [n, 2, 2],
                sign,
                1e-6,
                &mut z(n),
                &mut z(512),
            )
        });
        run("nufft1_batch", &[], || {
            let setup = BatchSetup {
                count: n,
                sign,
                eps: 1e-6,
                mode_order: ModeOrder::Rising,
            };
            nufft1_batch(
                &p,
                &s,
                setup,
                &mut z(n),
                Memory {
                    order: &mut vec![0; n],
                    scratch: &mut z(64),
                },
            )
        });
        run("Plan1::execute1", &[], || {
            let (mut order, mut scratch) = (vec![0_usize; n], z(512));
            let mut plan = Plan1::new(3, 1e-6, sign, ModeOrder::Rising, &mut order, &mut scratch)?;
            plan.set_points(&p)?;
            plan.execute1(&s, &mut z(n))
        });
        run("nudft1_direct_u", &[], || {
            let std_dev = InputStdDev {
                strengths: &s,
                points: &p,
            };
            nudft1_direct_u(
                &p,
                &s,
                std_dev,
                sign,
                &mut z(n),
                &mut vec![ComplexVariance::ZERO; n + 1],
            )
        });
    }
}
