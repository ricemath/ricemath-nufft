//! C number forms preserve exact inputs and reject invalid conversions.

use core::ptr::null_mut;
use ricemath_nufft_capi::number_forms::{
    RmRatio, rm_nufft_scratch_len_i64, rm_nufft_scratch_len_ratio,
};

#[test]
fn documented_example_matches_c_replay() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let page = std::fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    for (fence, path) in [
        ("```c\n", "capi/tests/example.c"),
        ("```text\n", "capi/tests/example.out"),
    ] {
        let block = page
            .split_once(fence)
            .unwrap()
            .1
            .split_once("```")
            .unwrap()
            .0;
        assert_eq!(
            block,
            std::fs::read_to_string(root.join(path)).unwrap(),
            "the first {fence:?} block must match {path} for the C gate"
        );
    }
}

#[test]
fn ratio_example_matches_plain() {
    let mut out = RmRatio { num: -1, den: 1 };
    // SAFETY: out is writable; the optional error pointer is null.
    let status = unsafe {
        rm_nufft_scratch_len_ratio(
            16,
            RmRatio {
                num: 1,
                den: 1_000_000_000,
            },
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(
        out.num,
        i64::try_from(ricemath_nufft::nufft_scratch_len(16, 1e-9).unwrap()).unwrap()
    );
    assert_eq!(out.den, 1);
}

#[test]
fn rounded_forms_reject_large_integers_and_zero_denominators() {
    let mut out = RmRatio { num: -1, den: 1 };
    let mut error = ricemath_nufft_capi::support::RmNufftError {
        kind: 0,
        name: [0; 32],
        reason: [0; 64],
        expected: 0,
        found: 0,
    };
    for eps in [
        RmRatio {
            num: 9_007_199_254_740_993,
            den: 1,
        },
        RmRatio {
            num: -9_007_199_254_740_993,
            den: -1,
        },
        RmRatio { num: 1, den: 0 },
    ] {
        // SAFETY: out is writable; the optional error pointer is null.
        assert_eq!(
            // SAFETY: out is writable and the error pointer is optional.
            unsafe { rm_nufft_scratch_len_ratio(16, eps, &raw mut out, &raw mut error) },
            1
        );
        assert_eq!(out.num, -1);
        let reason: Vec<_> = error
            .reason
            .iter()
            .map(|c| c.to_ne_bytes()[0])
            .take_while(|c| *c != 0)
            .collect();
        assert_eq!(reason, b"invalid denominator or lossy integer");
    }
    for eps in [9_007_199_254_740_993_i64, i64::from(i32::MAX), 1] {
        // SAFETY: out is writable; the optional error pointer is null.
        assert_eq!(
            // SAFETY: out is writable and the error pointer is optional.
            unsafe { rm_nufft_scratch_len_i64(16, eps, &raw mut out, null_mut()) },
            1
        );
        assert_eq!(out.num, -1);
    }
}

#[test]
fn null_output_and_f32_range_are_errors() {
    // SAFETY: null outputs are checked by the C boundary; the error pointer is optional.
    assert_eq!(
        // SAFETY: the outputs are writable or null for pointer validation.
        unsafe {
            rm_nufft_scratch_len_ratio(16, RmRatio { num: 1, den: 10 }, null_mut(), null_mut())
        },
        4
    );
    let mut out = 0;
    // SAFETY: out is writable; the optional error pointer is null.
    assert_eq!(
        // SAFETY: the outputs are writable or null for pointer validation.
        unsafe {
            ricemath_nufft_capi::exports::rm_nufft_scratch_len_f32(
                16,
                f32::INFINITY,
                &raw mut out,
                null_mut(),
            )
        },
        1
    );
}

#[test]
fn shared_list_has_exports_or_documented_reasons() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let list = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_nufft.h")).unwrap();
    let replay = std::fs::read_to_string(root.join("capi/tests/number_forms.c")).unwrap();
    for declaration in header
        .lines()
        .filter_map(|line| line.strip_prefix("int32_t "))
    {
        let name = declaration.trim_end_matches('(');
        if name.ends_with("_f32") {
            assert!(
                replay.contains(&format!("{name}(")),
                "{name} lacks a paired replay"
            );
        }
    }
    let page = std::fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    for line in list.lines().skip(1) {
        let cells: Vec<_> = line.split('\t').collect();
        let function = cells[1];
        let c_names = match function {
            "nufft_scratch_len" => vec!["scratch_len".to_owned()],
            "nufft_grid_scratch_len" => vec![
                "grid_scratch_len_2d".to_owned(),
                "grid_scratch_len_3d".to_owned(),
            ],
            "nufft3_scratch_len" => (1..=3)
                .map(|d| format!("nufft3_scratch_len_{d}d"))
                .collect(),
            "nufft3" => (1..=3).map(|d| format!("nufft3_{d}d")).collect(),
            other => vec![other.to_owned()],
        };
        for name in c_names {
            if cells[3] != "-" {
                assert!(
                    header.contains(&format!("int32_t rm_nufft_{name}_f32(")),
                    "{function} lacks f32"
                );
            }
            for (column, suffix) in [(5, "ratio"), (6, "i64")] {
                let present = header.contains(&format!("int32_t rm_nufft_{name}_{suffix}("));
                if cells[column] == "-" {
                    assert!(!present, "{function} must not have {suffix}");
                } else if !present {
                    assert!(
                        page.lines().any(|row| row.starts_with('|')
                            && row.contains(&format!("`{function}`"))
                            && row.contains("No conversion buffer")),
                        "{function} lacks {suffix} and a reason"
                    );
                }
            }
        }
    }
}

#[test]
fn f32_scratch_examples_match_native_precision() {
    use ricemath_nufft_capi::exports::{
        rm_nufft_grid_scratch_len_2d_f32, rm_nufft_nufft3_scratch_len_1d_f32,
        rm_nufft_scratch_len_f32,
    };
    let mut length = 0;
    let native = ricemath_nufft::nufft_scratch_len(16, 1e-9_f32);
    // SAFETY: length is writable; the optional error pointer is null.
    let status = unsafe { rm_nufft_scratch_len_f32(16, 1e-9, &raw mut length, null_mut()) };
    assert_eq!(status == 0, native.is_ok());
    if let Ok(expected) = native {
        assert_eq!(length, expected);
    }
    let shape = [3, 4];
    let native = ricemath_nufft::nufft_grid_scratch_len(shape, 1e-9_f32);
    // SAFETY: shape has two readable items; length is writable and the error is optional.
    let status = unsafe {
        rm_nufft_grid_scratch_len_2d_f32(shape.as_ptr(), 1e-9, &raw mut length, null_mut())
    };
    assert_eq!(status == 0, native.is_ok());
    if let Ok(expected) = native {
        assert_eq!(length, expected);
    }
    let points = [0.0_f32];
    let targets = [1.0_f32];
    let native = ricemath_nufft::nufft3_scratch_len(&[[0.0_f32]], &[[1.0]], 1e-6);
    // SAFETY: each input has one readable item; length is writable and the error is optional.
    let status = unsafe {
        rm_nufft_nufft3_scratch_len_1d_f32(
            points.as_ptr(),
            1,
            targets.as_ptr(),
            1,
            1e-6,
            &raw mut length,
            null_mut(),
        )
    };
    assert_eq!(status == 0, native.is_ok());
    if let Ok(expected) = native {
        assert_eq!(length, expected);
    }
}
