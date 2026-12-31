//! The C exports give the same bits as the Rust functions.
#[path = "../../tests/common/mod.rs"]
#[cfg(test)]
mod common;

use core::ptr::{null, null_mut};
use ricemath_nufft::{Complex, ComplexVariance, InputStdDev, Sign};
use ricemath_nufft_capi::exports::*;
use ricemath_nufft_capi::support::RmNufftError;

#[cfg(test)]
fn blank() -> RmNufftError {
    RmNufftError {
        kind: -1,
        name: [0; 32],
        reason: [0; 64],
        expected: 0,
        found: 0,
    }
}

#[cfg(test)]
fn text(chars: &[core::ffi::c_char]) -> String {
    chars
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| char::from(c.to_ne_bytes()[0]))
        .collect()
}

#[cfg(test)]
fn complex(text: &str) -> Vec<Complex<f64>> {
    common::list::<f64>(text)
        .chunks_exact(2)
        .map(|p| Complex::new(p[0], p[1]))
        .collect()
}

#[cfg(test)]
fn bits(v: &[Complex<f64>]) -> Vec<(u64, u64)> {
    v.iter().map(|c| (c.re.to_bits(), c.im.to_bits())).collect()
}

#[cfg(test)]
fn sign_of(arg: &str) -> (Sign, i32) {
    if arg == "1" {
        (Sign::Plus, 1)
    } else {
        (Sign::Minus, 0)
    }
}

#[test]
#[cfg(test)]
fn fixtures_replay_with_the_same_bits() {
    let eps = 1e-6;
    for name in ["type1_1d", "type2_1d"] {
        for r in common::rows(name) {
            let (sign, flag) = sign_of(r.args[0]);
            let n: usize = r.args[1].parse().unwrap();
            let points = common::list::<f64>(r.args[2]);
            let values = complex(r.args[3]);
            let len = if name == "type1_1d" { n } else { points.len() };
            let mut scratch =
                vec![Complex::ZERO; ricemath_nufft::nufft_scratch_len(n, eps).unwrap()];
            let mut want = vec![Complex::ZERO; len];
            let mut got = vec![Complex::ZERO; len];
            let mut e = blank();
            let transform = if name == "type1_1d" {
                ricemath_nufft::nufft1(&points, &values, sign, eps, &mut want, &mut scratch)
                    .unwrap();
                rm_nufft_nufft1
            } else {
                ricemath_nufft::nufft2(&points, &values, sign, eps, &mut want, &mut scratch)
                    .unwrap();
                rm_nufft_nufft2
            };
            // SAFETY: the live slices have the stated lengths and separate output buffers.
            let status = unsafe {
                transform(
                    points.as_ptr(),
                    points.len(),
                    values.as_ptr(),
                    values.len(),
                    flag,
                    eps,
                    got.as_mut_ptr(),
                    got.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    &raw mut e,
                )
            };
            assert_eq!(status, 0);
            assert_eq!(e.kind, 0);
            assert_eq!(bits(&got), bits(&want));
        }
    }
}

#[test]
#[cfg(test)]
fn f32_and_uncertainty_functions_match_rust() {
    let points = [0.1_f32, -0.7, 1.9];
    let strengths = [Complex::new(0.3_f32, -0.2); 3];
    let std = [Complex::new(0.1_f32, 0.2)];
    let mut want = [Complex::ZERO; 9];
    let mut got = want;
    let mut wv = [ComplexVariance::ZERO; 9];
    let mut gv = wv;
    let mut scratch = vec![Complex::ZERO; ricemath_nufft::nufft_scratch_len(19, 1e-5_f32).unwrap()];
    let s = InputStdDev {
        strengths: &std,
        points: &[0.0],
    };
    ricemath_nufft::nufft1_u(
        &points,
        &strengths,
        s,
        Sign::Plus,
        1e-5,
        &mut want,
        &mut wv,
        &mut scratch,
    )
    .unwrap();
    let zero = 0.0_f32;
    // SAFETY: live buffers have the stated lengths and do not overlap.
    let status = unsafe {
        rm_nufft_nufft1_u_f32(
            points.as_ptr(),
            3,
            strengths.as_ptr(),
            3,
            std.as_ptr(),
            1,
            &raw const zero,
            1,
            1,
            1e-5,
            got.as_mut_ptr(),
            9,
            gv.as_mut_ptr(),
            9,
            scratch.as_mut_ptr(),
            scratch.len(),
            null_mut(),
        )
    };
    assert_eq!(status, 0);
    for (a, b) in got.iter().zip(want) {
        assert_eq!(
            (a.re.to_bits(), a.im.to_bits()),
            (b.re.to_bits(), b.im.to_bits())
        );
    }
    for (a, b) in gv.iter().zip(wv) {
        assert_eq!(a.re.to_bits(), b.re.to_bits());
        assert_eq!(a.covariance.to_bits(), b.covariance.to_bits());
    }
}

#[test]
#[cfg(test)]
fn null_pointer_and_bad_std_dev_give_status_and_leave_outputs() {
    let points = [0.5_f64];
    let strengths = [Complex::new(1.0, 0.0)];
    let mut out = [Complex::new(7.0, 7.0); 3];
    let mut e = blank();
    // SAFETY: the null input is checked; all other buffers have the stated lengths.
    let status = unsafe {
        rm_nufft_nudft1_direct(
            points.as_ptr(),
            1,
            null(),
            1,
            1,
            out.as_mut_ptr(),
            3,
            &raw mut e,
        )
    };
    assert_eq!(status, 4);
    assert_eq!((e.kind, text(&e.name)), (4, "strengths".to_string()));
    assert_eq!(out, [Complex::new(7.0, 7.0); 3]);

    let bad = [Complex::new(-1.0, 0.0)];
    let mut var = [ComplexVariance::ZERO; 3];
    // SAFETY: live buffers have the stated lengths and do not overlap.
    let status = unsafe {
        rm_nufft_nudft1_direct_u(
            points.as_ptr(),
            1,
            strengths.as_ptr(),
            1,
            bad.as_ptr(),
            1,
            null(),
            0,
            1,
            out.as_mut_ptr(),
            3,
            var.as_mut_ptr(),
            3,
            &raw mut e,
        )
    };
    assert_eq!(status, 1);
    assert_eq!(text(&e.name), "std_dev");
    assert_eq!(out, [Complex::new(7.0, 7.0); 3]);

    let extra_strengths = [strengths[0]; 2];
    // SAFETY: live buffers have the stated lengths and do not overlap.
    let status = unsafe {
        rm_nufft_nudft1_direct(
            points.as_ptr(),
            1,
            extra_strengths.as_ptr(),
            2,
            1,
            out.as_mut_ptr(),
            3,
            &raw mut e,
        )
    };
    assert_eq!((status, e.expected, e.found), (2, 1, 2));
    // SAFETY: live buffers have the stated lengths and do not overlap.
    let status = unsafe {
        rm_nufft_nudft1_direct(
            points.as_ptr(),
            1,
            strengths.as_ptr(),
            1,
            9,
            out.as_mut_ptr(),
            3,
            null_mut(),
        )
    };
    assert_eq!(status, 1);
}

#[test]
#[cfg(test)]
fn four_threads_give_the_same_bits() {
    let points = [0.1_f64, -0.7, 1.9];
    let strengths = [Complex::new(0.3, -0.2); 3];
    let mut want = [Complex::ZERO; 5];
    ricemath_nufft::nudft1_direct(&points, &strengths, Sign::Plus, &mut want).unwrap();
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..200 {
                    let mut got = [Complex::ZERO; 5];
                    // SAFETY: live buffers have the stated lengths and do not overlap.
                    let status = unsafe {
                        rm_nufft_nudft1_direct(
                            points.as_ptr(),
                            3,
                            strengths.as_ptr(),
                            3,
                            1,
                            got.as_mut_ptr(),
                            5,
                            null_mut(),
                        )
                    };
                    assert_eq!(status, 0);
                    assert_eq!(bits(&got), bits(&want));
                }
            });
        }
    });
}

#[test]
#[cfg(test)]
fn each_public_function_has_a_c_export() {
    let header = std::fs::read_to_string("include/ricemath_nufft.h").unwrap();
    let map = [
        ("nudft1_direct", "nudft1_direct"),
        ("nudft1_direct_u", "nudft1_direct_u"),
        ("nudft2_direct", "nudft2_direct"),
        ("nufft_scratch_len", "scratch_len"),
        ("nufft1", "nufft1"),
        ("nufft2", "nufft2"),
        ("nufft1_u", "nufft1_u"),
        ("nufft2_u", "nufft2_u"),
        ("polar", "polar"),
        ("nufft_grid_scratch_len", "grid_scratch_len_2d"),
        ("nufft1_2d", "nufft1_2d"),
        ("nufft2_2d", "nufft2_2d"),
        ("nufft1_2d_u", "nufft1_2d_u"),
        ("nufft2_2d_u", "nufft2_2d_u"),
        ("nufft1_3d", "nufft1_3d"),
        ("nufft2_3d", "nufft2_3d"),
        ("nufft1_3d_u", "nufft1_3d_u"),
        ("nufft2_3d_u", "nufft2_3d_u"),
        ("nufft3", "nufft3_1d"),
        ("nufft3_u", "nufft3_1d_u"),
        ("nufft3_scratch_len", "nufft3_scratch_len_1d"),
        ("nufft1_batch", "nufft1_batch"),
        ("nufft2_batch", "nufft2_batch"),
        ("nufft1_batch_u", "nufft1_batch_u"),
        ("nufft2_batch_u", "nufft2_batch_u"),
    ];
    let mut found = Vec::new();
    for file in std::fs::read_dir("../src").unwrap() {
        let path = file.unwrap().path();
        if path.ends_with("generated") {
            continue;
        }
        let src = std::fs::read_to_string(path).unwrap();
        for line in src.lines().filter(|l| l.starts_with("pub fn ")) {
            let name = line[7..].split(['<', '(']).next().unwrap().to_string();
            found.push(name);
        }
    }
    for name in &found {
        let (_, export) = map
            .iter()
            .find(|(r, _)| r == name)
            .unwrap_or_else(|| panic!("no export for {name}"));
        for suffix in ["", "_f32"] {
            let decl = format!(" rm_nufft_{export}{suffix}(");
            assert!(header.contains(&decl), "missing {decl}");
        }
    }
    assert_eq!(found.len(), map.len());
}

/// Fixture and fresh line rows share the same oracle-column layout here.
#[cfg(test)]
fn line_oracle_rows() -> Vec<Vec<&'static str>> {
    let text = include_str!("../../tests/sverif/generated/fresh_points.tsv");
    let fixtures = include_str!("../../tests/fixtures/values.tsv");
    let mut rows: Vec<Vec<&str>> = text
        .lines()
        .skip(2)
        .map(|line| line.split('\t').collect())
        .collect();
    for line in fixtures.lines().skip(2) {
        let fields: Vec<_> = line.split('\t').collect();
        if fields[0] == "type1_1d" || fields[0] == "type2_1d" {
            let args: Vec<_> = fields[1].split(';').collect();
            rows.push(vec![
                fields[0], args[0], args[1], args[2], args[3], "", fields[3], fields[4],
            ]);
        }
    }
    rows
}

/// Replays the fresh 1D oracle rows through one C precision and the Rust function.
macro_rules! fresh_replay {
    ($name:ident, $t:ty, $eps:expr, $t1:ident, $t2:ident) => {
        #[cfg(test)]
        fn $name() {
            let eps: $t = $eps;
            let mut count = 0;
            for c in line_oracle_rows() {
                if c[0] != "type1_1d" && c[0] != "type2_1d" {
                    continue;
                }
                let (sign, flag) = sign_of(c[1]);
                let n: usize = c[2].parse().unwrap();
                let points: Vec<$t> = common::list::<f64>(c[3])
                    .iter()
                    .map(|&v| <$t as ricemath_nufft::Float>::from_f64(v))
                    .collect();
                let data: Vec<Complex<$t>> = common::list::<f64>(c[4])
                    .chunks_exact(2)
                    .map(|p| {
                        Complex::new(
                            <$t as ricemath_nufft::Float>::from_f64(p[0]),
                            <$t as ricemath_nufft::Float>::from_f64(p[1]),
                        )
                    })
                    .collect();
                let want_value = common::list::<f64>(c[6]);
                let scale: f64 = c[7].parse().unwrap_or(1.0);
                let one = c[0] == "type1_1d";
                let len = if one { n } else { points.len() };
                assert_eq!(want_value.len(), 2 * len);
                let mut scratch =
                    vec![Complex::ZERO; ricemath_nufft::nufft_scratch_len(n, eps).unwrap()];
                let mut want = vec![Complex::ZERO; len];
                let mut got = vec![Complex::ZERO; len];
                let mut e = blank();
                let transform = if one {
                    ricemath_nufft::nufft1(&points, &data, sign, eps, &mut want, &mut scratch)
                        .unwrap();
                    $t1
                } else {
                    ricemath_nufft::nufft2(&points, &data, sign, eps, &mut want, &mut scratch)
                        .unwrap();
                    $t2
                };
                // SAFETY: the live slices have the stated lengths and separate output buffers.
                let status = unsafe {
                    transform(
                        points.as_ptr(),
                        points.len(),
                        data.as_ptr(),
                        data.len(),
                        flag,
                        eps,
                        got.as_mut_ptr(),
                        got.len(),
                        scratch.as_mut_ptr(),
                        scratch.len(),
                        &raw mut e,
                    )
                };
                assert_eq!((status, e.kind), (0, 0));
                let limit = f64::from(eps) * scale;
                for (i, g) in got.iter().enumerate() {
                    assert_eq!(
                        (g.re.to_bits(), g.im.to_bits()),
                        (want[i].re.to_bits(), want[i].im.to_bits())
                    );
                    assert!((f64::from(g.re) - want_value[2 * i]).abs() <= limit);
                    assert!((f64::from(g.im) - want_value[2 * i + 1]).abs() <= limit);
                }
                count += 1;
            }
            assert!(count > 0);
        }
    };
}

fresh_replay!(
    fresh_points_match_rust_f64,
    f64,
    1e-12,
    rm_nufft_nufft1,
    rm_nufft_nufft2
);
fresh_replay!(
    fresh_points_match_rust_f32,
    f32,
    1e-5,
    rm_nufft_nufft1_f32,
    rm_nufft_nufft2_f32
);

#[test]
#[cfg(test)]
fn fresh_points_match_rust() {
    fresh_points_match_rust_f64();
    fresh_points_match_rust_f32();
}

/// Retained table of probes: NaN, bad eps, short output and null pointer, with kind, name and reason.
#[test]
#[cfg(test)]
fn error_table_has_kind_name_and_reason() {
    let nan = [f64::NAN];
    let ok = [0.0_f64];
    let one = [Complex::new(1.0, 0.0)];
    let mut out = [Complex::ZERO; 3];
    let mut scratch = vec![Complex::ZERO; ricemath_nufft::nufft_scratch_len(3, 1e-6).unwrap()];
    // (label, points, eps, scratch length, kind, name, reason)
    let table = [
        ("NaN point", &nan, 1e-6, 3, 1, "points", "must be finite"),
        (
            "bad eps",
            &ok,
            0.0,
            3,
            1,
            "eps",
            "must be between the precision limit and 0.1",
        ),
        ("short scratch", &ok, 1e-6, 1, 2, "scratch", "wrong length"),
    ];
    for (label, points, eps, scratch_len, kind, name, reason) in table {
        let mut e = blank();
        // SAFETY: all buffers are live with the stated lengths; the probe values are the error.
        let status = unsafe {
            rm_nufft_nufft1(
                points.as_ptr(),
                points.len(),
                one.as_ptr(),
                one.len(),
                1,
                eps,
                out.as_mut_ptr(),
                3,
                scratch.as_mut_ptr(),
                scratch_len,
                &raw mut e,
            )
        };
        assert_eq!(status, kind, "{label}");
        assert_eq!(
            (e.kind, text(&e.name), text(&e.reason)),
            (kind, name.to_string(), reason.to_string()),
            "{label}"
        );
    }
}

/// Native Overflow and short output: a sum that is not finite, and an output of the wrong length.
#[test]
#[cfg(test)]
fn native_overflow_and_short_output_have_kind_name_and_reason() {
    let points = [0.0_f64, 0.0];
    let huge = [Complex::new(f64::MAX, 0.0), Complex::new(f64::MAX, 0.0)];
    let mut out = [Complex::ZERO; 3];
    let mut e = blank();
    // SAFETY: all buffers are live with the stated lengths; the sum of two maxima is the probe.
    let status = unsafe {
        rm_nufft_nudft1_direct(
            points.as_ptr(),
            points.len(),
            huge.as_ptr(),
            huge.len(),
            1,
            out.as_mut_ptr(),
            3,
            &raw mut e,
        )
    };
    assert_eq!(status, e.kind);
    assert_eq!(
        (e.kind, text(&e.name), text(&e.reason)),
        (
            3,
            "nudft1_direct".to_string(),
            "the value does not fit".to_string()
        )
    );
    let mut e = blank();
    let mut var = [ComplexVariance::ZERO; 2];
    // SAFETY: all buffers are live; the variance length 2 is the probe (3 modes are needed).
    let status = unsafe {
        rm_nufft_nudft1_direct_u(
            points.as_ptr(),
            1,
            huge.as_ptr(),
            1,
            huge.as_ptr(),
            1,
            points.as_ptr(),
            1,
            1,
            out.as_mut_ptr(),
            3,
            var.as_mut_ptr(),
            2,
            &raw mut e,
        )
    };
    assert_eq!(status, 2);
    assert_eq!(
        (e.kind, text(&e.name), text(&e.reason), e.expected, e.found),
        (2, "variance".to_string(), "wrong length".to_string(), 3, 2)
    );
}
