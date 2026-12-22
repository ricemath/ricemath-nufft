//! The seed functions against the fixtures.

#[cfg(test)]
mod common;

use ricemath_nufft::{
    Complex, ComplexVariance, Float, InputStdDev, Sign, nudft1_direct, nudft1_direct_u,
};

#[cfg(test)]
fn real<T: Float>(text: &str) -> Vec<T> {
    let parts: Vec<f64> = common::list(text);
    parts.into_iter().map(T::from_f64).collect()
}

#[cfg(test)]
fn complex<T: Float>(text: &str) -> Vec<Complex<T>> {
    let pair = |p: &[T]| Complex::new(p[0], p[1]);
    real(text).chunks(2).map(pair).collect()
}

#[cfg(test)]
fn close<T: Float>(got: &[T], row: &common::Row, factor: f64) {
    let limit = factor * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap();
    let expected: Vec<f64> = common::list(row.value);
    assert_eq!(got.len(), expected.len());
    for (g, e) in got.iter().zip(expected) {
        assert!((g.to_f64() - e).abs() <= limit, "{g} {e} {limit}");
    }
}

#[cfg(test)]
fn replay<T: Float>() {
    for r in common::rows("type1_1d") {
        let sign = if r.args[0] == "1" {
            Sign::Plus
        } else {
            Sign::Minus
        };
        let mut out = vec![Complex::ZERO; r.args[1].parse().unwrap()];
        nudft1_direct(&real(r.args[2]), &complex(r.args[3]), sign, &mut out).unwrap();
        let got: Vec<T> = out.iter().flat_map(|v| [v.re, v.im]).collect();
        close(&got, &r, 8.0);
    }
    for r in common::rows("type1_1d_u") {
        let (points, c) = (real::<T>(r.args[1]), complex(r.args[2]));
        let (strengths, moved) = (complex(r.args[3]), real(r.args[4]));
        let std_dev = InputStdDev {
            strengths: &strengths,
            points: &moved,
        };
        let n = r.args[0].parse().unwrap();
        let (mut out, mut variance) = (vec![Complex::ZERO; n], vec![ComplexVariance::ZERO; n]);
        nudft1_direct_u(&points, &c, std_dev, Sign::Plus, &mut out, &mut variance).unwrap();
        let parts = |v: &ComplexVariance<T>| [v.re, v.im, v.covariance];
        let got: Vec<T> = variance.iter().flat_map(parts).collect();
        close(&got, &r, 8.0);
        let mut plain = vec![Complex::ZERO; n];
        nudft1_direct(&points, &c, Sign::Plus, &mut plain).unwrap();
        assert_eq!(out, plain);
    }
}

#[test]
fn the_direct_sums_replay_the_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn input_rules() {
    let one = [Complex::new(1.0, 0.0); 2];
    let x = [0.0, 0.5];
    let (mut out, mut variance) = ([Complex::ZERO; 2], [ComplexVariance::ZERO; 2]);
    assert!(nudft1_direct(&x, &one[..1], Sign::Plus, &mut out).is_err());
    assert!(nudft1_direct(&x, &one, Sign::Plus, &mut []).is_err());
    assert!(nudft1_direct(&[0.0, f64::NAN], &one, Sign::Plus, &mut out).is_err());
    for (s, p, name) in [(-1.0, 0.0, "std_dev"), (0.0, f64::NAN, "point_std_dev")] {
        let std_dev = InputStdDev {
            strengths: &[Complex::new(s, 0.0)],
            points: &[p],
        };
        let run = nudft1_direct_u(&x, &one, std_dev, Sign::Plus, &mut out, &mut variance);
        assert!(run.unwrap_err().to_string().contains(name));
    }
}
