//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

// The C names of the plain functions that these calls cover: grid_scratch_len_2d, grid_scratch_len_3d,
// scratch_len, nufft3_1d, nufft3_2d, nufft3_3d, nufft3_scratch_len_1d, nufft3_scratch_len_2d,
// nufft3_scratch_len_3d, nufft1_2d, nufft1_3d, nufft2_2d, nufft2_3d.

use core::fmt::Debug;
use ricemath_nufft::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

#[cfg(test)]
fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
#[cfg(test)]
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

#[cfg(test)]
fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
#[cfg(test)]
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

const P1: [f64; 4] = [0.317, -1.2903, 2.6931, 0.0713];
const S1: [Complex<f64>; 4] = [
    Complex::new(0.731, -0.2191),
    Complex::new(1.37, 0.4412),
    Complex::new(-0.6183, 0.9027),
    Complex::new(0.2549, 1.1131),
];
const M1: [Complex<f64>; 5] = [
    Complex::new(0.4127, 0.0931),
    Complex::new(-0.8123, 0.2207),
    Complex::new(1.0573, -0.6419),
    Complex::new(0.1931, 0.7717),
    Complex::new(-0.3347, -0.5021),
];
const P2: [[f64; 2]; 3] = [[0.317, -1.2903], [2.6931, 0.0713], [-0.9127, 1.6131]];
const P3: [[f64; 3]; 2] = [[0.317, -1.2903, 0.5113], [2.6931, 0.0713, -2.3017]];
const S2: [Complex<f64>; 3] = [
    Complex::new(0.731, -0.2191),
    Complex::new(1.37, 0.4412),
    Complex::new(-0.6183, 0.9027),
];
const S3: [Complex<f64>; 2] = [Complex::new(0.731, -0.2191), Complex::new(1.37, 0.4412)];
const T1: [[f64; 1]; 3] = [[0.713], [-1.4127], [2.0931]];
const T2: [[f64; 2]; 2] = [[0.713, 1.0193], [-1.4127, 0.3321]];
const T3: [[f64; 3]; 2] = [[0.713, 1.0193, -0.2207], [-1.4127, 0.3321, 0.9013]];
const P1F: [f32; 4] = [0.317, -1.2903, 2.6931, 0.0713];
const S1F: [Complex<f32>; 4] = [
    Complex::new(0.731, -0.2191),
    Complex::new(1.37, 0.4412),
    Complex::new(-0.6183, 0.9027),
    Complex::new(0.2549, 1.1131),
];
const Z: Complex<f64> = Complex::ZERO;

/// A small whole number as a float.
#[cfg(test)]
fn f(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

#[cfg(test)]
fn ramp(n: usize, a: f64, b: f64) -> Vec<Complex<f64>> {
    (0..n)
        .map(|i| Complex::new(a * f(i) - 0.7, b * f(i)))
        .collect()
}

#[cfg(test)]
fn zeros(n: usize) -> Vec<Complex<f64>> {
    vec![Z; n]
}

/// Variance of a mode from a standard deviation in each strength.
#[cfg(test)]
fn deviation(n: usize) -> Vec<Complex<f64>> {
    (0..n)
        .map(|i| Complex::new(0.01 + 0.003 * f(i), 0.02 + 0.0017 * f(i)))
        .collect()
}

/// Plan1 over a sorted copy of the points; the result of both executions.
#[cfg(test)]
fn plan_calls() -> (Vec<Complex<f64>>, Vec<Complex<f64>>) {
    let mut order = [0_usize; 4];
    let mut scratch = zeros(256);
    let mut plan = Plan1::new(
        5,
        1e-7,
        Sign::Minus,
        ModeOrder::Fft,
        &mut order,
        &mut scratch,
    )
    .unwrap();
    plan.set_points(&P1).unwrap();
    let mut modes = zeros(5);
    plan.execute1(&S1, &mut modes).unwrap();
    let mut values = zeros(4);
    plan.execute2(&M1, &mut values).unwrap();
    (modes, values)
}

#[cfg(test)]
fn plan_calls_u() -> (Vec<Complex<f64>>, Vec<ComplexVariance<f64>>) {
    let mut order = [0_usize; 4];
    let mut scratch = zeros(256);
    let mut plan = Plan1::new(
        5,
        1e-7,
        Sign::Plus,
        ModeOrder::Rising,
        &mut order,
        &mut scratch,
    )
    .unwrap();
    plan.set_points(&P1).unwrap();
    let (sd, pd) = (deviation(4), [0.001, 0.002, 0.0015, 0.0007]);
    let mut modes = zeros(5);
    let mut variance = vec![ComplexVariance::ZERO; 5];
    let std_dev = InputStdDev {
        strengths: &sd,
        points: &pd,
    };
    plan.execute1_u(&S1, std_dev, &mut modes, &mut variance)
        .unwrap();
    (modes, variance)
}

#[cfg(test)]
fn first_calls() -> Vec<(&'static str, String)> {
    pins! {
        nufft_scratch_len(37, 1e-7_f64);
        nufft_scratch_len(11, 1.3e-4_f32);
        nufft_grid_scratch_len([5, 7], 1e-6_f64);
        nufft_grid_scratch_len([3, 4, 5], 2.3e-4_f32);
        nufft3_scratch_len(&P1.map(|x| [x]), &T1, 1e-6_f64);
        nufft3_scratch_len(&P2, &T2, 1e-6_f64);
        nufft3_scratch_len(&P3, &T3, 1e-6_f64);
        with(&zeros(5), |out| nufft1(&P1, &S1, Sign::Plus, 1e-6, out, &mut zeros(512)));
        with(&zeros(5), |out| nufft1(&P1, &S1, Sign::Minus, 1e-9, out, &mut zeros(512)));
        with(&[Complex::<f32>::ZERO; 5], |out| nufft1(&P1F, &S1F, Sign::Plus, 1e-4, out, &mut [Complex::ZERO; 512]));
        with(&zeros(4), |out| nufft2(&P1, &M1, Sign::Plus, 1e-6, out, &mut zeros(512)));
        with(&zeros(4), |out| nufft2(&P1, &M1, Sign::Minus, 1e-10, out, &mut zeros(512)));
        with(&zeros(5), |out| nudft1_direct(&P1, &S1, Sign::Plus, out));
        with(&zeros(5), |out| nudft1_direct(&P1, &S1, Sign::Minus, out));
        with(&zeros(4), |out| nudft2_direct(&P1, &M1, Sign::Plus, out));
        with(&zeros(4), |out| nudft2_direct(&P1, &M1, Sign::Minus, out));
        polar(Complex::new(0.731, -0.2191), ComplexVariance { re: 0.012, im: 0.034, covariance: 0.0031 });
        polar(Complex::new(-1.7, 0.0), ComplexVariance { re: 0.5, im: 0.25, covariance: -0.05 });
        plan_calls();
        plan_calls_u();
    }
    .to_vec()
}

#[cfg(test)]
fn other_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&zeros(6), |out| nufft1_2d(&P2, &S2, [2, 3], Sign::Plus, 1e-6, out, &mut zeros(40000)));
        with(&zeros(12), |out| nufft1_2d(&P2, &S2, [3, 4], Sign::Minus, 1e-8, out, &mut zeros(40000)));
        with(&zeros(3), |out| nufft2_2d(&P2, &ramp(6, 0.31, 0.11), [2, 3], Sign::Plus, 1e-6, out, &mut zeros(40000)));
        with(&zeros(8), |out| nufft1_3d(&P3, &S3, [2, 2, 2], Sign::Plus, 1e-6, out, &mut zeros(2_200_000)));
        with(&zeros(2), |out| nufft2_3d(&P3, &ramp(8, 0.27, 0.13), [2, 2, 2], Sign::Minus, 1e-6, out, &mut zeros(2_200_000)));
        with(&zeros(3), |out| nufft3(&P1.map(|x| [x]), &S1, &T1, Sign::Plus, 1e-6, out, &mut zeros(40000)));
        with(&zeros(2), |out| nufft3(&P2, &S2, &T2, Sign::Minus, 1e-6, out, &mut zeros(40000)));
        with(&zeros(2), |out| nufft3(&P3, &S3, &T3, Sign::Plus, 1e-7, out, &mut zeros(2_200_000)));
        with(&zeros(10), |out| nufft1_batch(&P1, &[S1, S1.map(|c| c * Complex::new(0.5, 0.25))].concat(), BatchSetup { count: 2, sign: Sign::Plus, eps: 1e-6, mode_order: ModeOrder::Rising }, out, Memory { order: &mut [0; 4], scratch: &mut zeros(512) }));
        with(&zeros(8), |out| nufft2_batch(&P1, &[M1, M1].concat(), BatchSetup { count: 2, sign: Sign::Minus, eps: 1e-6, mode_order: ModeOrder::Fft }, out, Memory { order: &mut [0; 4], scratch: &mut zeros(512) }));
        {
            let (sd, pd) = (deviation(4), [0.001, 0.002, 0.0015, 0.0007]);
            let (mut out, mut variance) = (zeros(5), vec![ComplexVariance::ZERO; 5]);
            let r = nufft1_u(&P1, &S1, InputStdDev { strengths: &sd, points: &pd }, Sign::Plus, 1e-6, &mut out, &mut variance, &mut zeros(512));
            (r, out, variance)
        };
        {
            let (sd, pd) = (deviation(4), [0.001, 0.002, 0.0015, 0.0007]);
            let (mut out, mut variance) = (zeros(5), vec![ComplexVariance::ZERO; 5]);
            let r = nudft1_direct_u(&P1, &S1, InputStdDev { strengths: &sd, points: &pd }, Sign::Minus, &mut out, &mut variance);
            (r, out, variance)
        };
    }
    .to_vec()
}

#[cfg(test)]
fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [first_calls(), other_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
