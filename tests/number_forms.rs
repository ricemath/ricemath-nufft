//! Number-form metadata and output checks for generated transform wrappers.

use ricemath_nufft::{
    BatchSetup, Complex, Memory, ModeOrder, Sign, nudft1_direct, nudft1_direct_ratio,
    nudft2_direct, nudft2_direct_ratio, nufft_scratch_len, nufft_scratch_len_ratio, nufft1,
    nufft1_2d, nufft1_2d_ratio, nufft1_3d, nufft1_3d_ratio, nufft1_batch, nufft1_batch_ratio,
    nufft1_ratio, nufft2, nufft2_2d, nufft2_2d_ratio, nufft2_3d, nufft2_3d_ratio, nufft2_batch,
    nufft2_batch_ratio, nufft2_ratio,
};

use ricemath_nufft::{ExactNumber, Fraction};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn an_integer_that_f64_cannot_hold_is_refused() {
    let limit = 9_007_199_254_740_992_i64;
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

#[cfg(test)]
fn tool(root: &Path, args: &[&str]) -> (bool, String) {
    let path = root.join("tools/gen_number_forms.py");
    let run = Command::new("python3")
        .arg("-I")
        .arg(path)
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

#[test]
fn the_check_finds_a_new_function_and_an_open_cell() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|x| x.status.success())
        || !here.join("tools").is_dir()
    {
        eprintln!("Number-form tool is absent from the packaged crate; skip checker test.");
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::copy(
        here.join("tools/gen_number_forms.py"),
        root.join("tools/gen_number_forms.py"),
    )
    .unwrap();
    let source = root.join("src/a.rs");
    let one =
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n";
    fs::write(&source, one).unwrap();
    assert!(tool(&root, &["--write", "a"]).0);
    assert_eq!(
        tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );

    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(tool(&root, &["--write", "a"]).0);
    let (ok, message) = tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[cfg(test)]
fn assert_bits(left: &[Complex<f64>], right: &[Complex<f64>]) {
    assert_eq!(left.len(), right.len());
    for (a, b) in left.iter().zip(right) {
        assert_eq!(a.re.to_bits(), b.re.to_bits());
        assert_eq!(a.im.to_bits(), b.im.to_bits());
    }
}

#[test]
fn each_number_form_is_present_or_explained() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        return;
    }
    for module in ["grid", "line", "nudft", "plan", "targets", "uncertainty"] {
        let text =
            fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        for row in text.lines().skip(1).filter(|row| !row.starts_with('#')) {
            let cells: Vec<_> = row.split('\t').collect();
            assert_eq!(cells.len(), 9, "{row}");
            assert!(cells.iter().all(|cell| *cell != "?"), "{row}");
            for form in &cells[1..6] {
                assert!(!form.is_empty(), "{row}");
                if *form == "-" {
                    assert!(!cells[8].is_empty(), "{row}");
                }
            }
        }
    }
}

#[test]
fn direct_ratio_outputs_match_plain_bits() {
    let strengths = [Complex::new(1.0, -0.5), Complex::new(-0.25, 2.0)];
    let mut plain = [Complex::ZERO; 2];
    let mut ratio = plain;
    nudft1_direct(&[0.25, -0.5], &strengths, Sign::Minus, &mut plain).unwrap();
    nudft1_direct_ratio(
        &[(1, 4), (-1, 2)],
        &strengths,
        Sign::Minus,
        &mut ratio,
        &mut [0.0; 2],
    )
    .unwrap();
    assert_bits(&plain, &ratio);
    nudft2_direct(&[0.25, -0.5], &strengths, Sign::Plus, &mut plain).unwrap();
    nudft2_direct_ratio(
        &[(1, 4), (-1, 2)],
        &strengths,
        Sign::Plus,
        &mut ratio,
        &mut [0.0; 2],
    )
    .unwrap();
    assert_bits(&plain, &ratio);
}

#[test]
fn nufft1_ratio_matches_plain_bits() {
    let values = [Complex::new(1.0, -0.5), Complex::new(-0.25, 2.0)];
    let mut plain = [Complex::ZERO; 2];
    let mut ratio = plain;
    let mut scratch = [Complex::ZERO; 128];

    nufft1(
        &[0.25, -0.5],
        &values,
        Sign::Minus,
        1e-6,
        &mut plain,
        &mut scratch,
    )
    .unwrap();
    nufft1_ratio(
        &[(1, 4), (-1, 2)],
        &values,
        Sign::Minus,
        (1, 1_000_000),
        &mut ratio,
        &mut scratch,
        &mut [0.0; 2],
    )
    .unwrap();
    assert_bits(&plain, &ratio);

    assert_eq!(
        nufft_scratch_len_ratio(2, (1, 1_000_000)),
        nufft_scratch_len(2, 1e-6)
    );
}

#[test]
fn nufft2_ratio_matches_plain_bits() {
    let values = [Complex::new(1.0, -0.5), Complex::new(-0.25, 2.0)];
    let mut plain = [Complex::ZERO; 2];
    let mut ratio = plain;
    let mut scratch = [Complex::ZERO; 128];

    nufft2(
        &[0.25, -0.5],
        &values,
        Sign::Minus,
        1e-6,
        &mut plain,
        &mut scratch,
    )
    .unwrap();
    nufft2_ratio(
        &[(1, 4), (-1, 2)],
        &values,
        Sign::Minus,
        (1, 1_000_000),
        &mut ratio,
        &mut scratch,
        &mut [0.0; 2],
    )
    .unwrap();
    assert_bits(&plain, &ratio);
}

#[test]
fn nufft1_2d_ratio_matches_plain_bits() {
    let values = [Complex::new(1.0, -0.5), Complex::new(-0.25, 2.0)];
    let mut plain = [Complex::ZERO; 2];
    let mut ratio = plain;
    let mut scratch =
        vec![Complex::ZERO; ricemath_nufft::nufft_grid_scratch_len([2, 1, 1], 1e-6).unwrap()];

    let points = [[0.25, -0.5], [0.5, 0.25]];
    nufft1_2d(
        &points,
        &values,
        [2, 1],
        Sign::Plus,
        1e-6,
        &mut plain,
        &mut scratch,
    )
    .unwrap();
    nufft1_2d_ratio(
        &points,
        &values,
        [2, 1],
        Sign::Plus,
        (1, 1_000_000),
        &mut ratio,
        &mut scratch,
    )
    .unwrap();
    assert_bits(&plain, &ratio);
}

#[test]
fn nufft2_2d_ratio_matches_plain_bits() {
    let values = [Complex::new(1.0, -0.5), Complex::new(-0.25, 2.0)];
    let mut plain = [Complex::ZERO; 2];
    let mut ratio = plain;
    let mut scratch =
        vec![Complex::ZERO; ricemath_nufft::nufft_grid_scratch_len([2, 1, 1], 1e-6).unwrap()];

    let points = [[0.25, -0.5], [0.5, 0.25]];
    nufft2_2d(
        &points,
        &values,
        [2, 1],
        Sign::Plus,
        1e-6,
        &mut plain,
        &mut scratch,
    )
    .unwrap();
    nufft2_2d_ratio(
        &points,
        &values,
        [2, 1],
        Sign::Plus,
        (1, 1_000_000),
        &mut ratio,
        &mut scratch,
    )
    .unwrap();
    assert_bits(&plain, &ratio);
}

#[test]
fn nufft1_3d_ratio_matches_plain_bits() {
    let values = [Complex::new(1.0, -0.5), Complex::new(-0.25, 2.0)];
    let mut plain = [Complex::ZERO; 2];
    let mut ratio = plain;
    let mut scratch =
        vec![Complex::ZERO; ricemath_nufft::nufft_grid_scratch_len([2, 1, 1], 1e-6).unwrap()];

    let points = [[0.25, -0.5, 0.0], [0.5, 0.25, -0.25]];
    nufft1_3d(
        &points,
        &values,
        [2, 1, 1],
        Sign::Minus,
        1e-6,
        &mut plain,
        &mut scratch,
    )
    .unwrap();
    nufft1_3d_ratio(
        &points,
        &values,
        [2, 1, 1],
        Sign::Minus,
        (1, 1_000_000),
        &mut ratio,
        &mut scratch,
    )
    .unwrap();
    assert_bits(&plain, &ratio);
}

#[test]
fn nufft2_3d_ratio_matches_plain_bits() {
    let values = [Complex::new(1.0, -0.5), Complex::new(-0.25, 2.0)];
    let mut plain = [Complex::ZERO; 2];
    let mut ratio = plain;
    let mut scratch =
        vec![Complex::ZERO; ricemath_nufft::nufft_grid_scratch_len([2, 1, 1], 1e-6).unwrap()];

    let points = [[0.25, -0.5, 0.0], [0.5, 0.25, -0.25]];
    nufft2_3d(
        &points,
        &values,
        [2, 1, 1],
        Sign::Minus,
        1e-6,
        &mut plain,
        &mut scratch,
    )
    .unwrap();
    nufft2_3d_ratio(
        &points,
        &values,
        [2, 1, 1],
        Sign::Minus,
        (1, 1_000_000),
        &mut ratio,
        &mut scratch,
    )
    .unwrap();
    assert_bits(&plain, &ratio);
}

#[test]
fn nufft1_batch_ratio_matches_plain_bits() {
    let values = [Complex::new(1.0, -0.5), Complex::new(-0.25, 2.0)];
    let mut plain = [Complex::ZERO; 2];
    let mut ratio = plain;
    let mut scratch = [Complex::ZERO; 128];

    let setup = BatchSetup {
        count: 1,
        sign: Sign::Minus,
        eps: 1e-6,
        mode_order: ModeOrder::Fft,
    };
    nufft1_batch(
        &[0.25, -0.5],
        &values,
        setup,
        &mut plain,
        Memory {
            order: &mut [0; 2],
            scratch: &mut scratch,
        },
    )
    .unwrap();
    nufft1_batch_ratio(
        &[(1, 4), (-1, 2)],
        &values,
        setup,
        &mut ratio,
        Memory {
            order: &mut [0; 2],
            scratch: &mut scratch,
        },
        &mut [0.0; 2],
    )
    .unwrap();
    assert_bits(&plain, &ratio);
}

#[test]
fn nufft2_batch_ratio_matches_plain_bits() {
    let values = [Complex::new(1.0, -0.5), Complex::new(-0.25, 2.0)];
    let mut plain = [Complex::ZERO; 2];
    let mut ratio = plain;
    let mut scratch = [Complex::ZERO; 128];

    let setup = BatchSetup {
        count: 1,
        sign: Sign::Minus,
        eps: 1e-6,
        mode_order: ModeOrder::Fft,
    };
    nufft2_batch(
        &[0.25, -0.5],
        &values,
        setup,
        &mut plain,
        Memory {
            order: &mut [0; 2],
            scratch: &mut scratch,
        },
    )
    .unwrap();
    nufft2_batch_ratio(
        &[(1, 4), (-1, 2)],
        &values,
        setup,
        &mut ratio,
        Memory {
            order: &mut [0; 2],
            scratch: &mut scratch,
        },
        &mut [0.0; 2],
    )
    .unwrap();
    assert_bits(&plain, &ratio);
}

#[test]
fn integers_and_invalid_ratios_follow_conversion_rules() {
    for size in [1, 2, 16] {
        assert_eq!(
            nufft_scratch_len_ratio(size, (1_i64, 1_000_000_i64)),
            nufft_scratch_len(size, 1e-6)
        );
    }
    assert!(nufft_scratch_len_ratio(2, (1_i64, 0_i64)).is_err());
    assert!(nufft_scratch_len_ratio(2, 9_007_199_254_740_993_i64).is_err());
    for integer in [0_i32, 1_i32] {
        let mut plain = [Complex::ZERO; 3];
        let mut ratio = plain;
        nudft1_direct(
            &[f64::from(integer)],
            &[Complex::new(1.0, 0.5)],
            Sign::Plus,
            &mut plain,
        )
        .unwrap();
        nudft1_direct_ratio(
            &[integer],
            &[Complex::new(1.0, 0.5)],
            Sign::Plus,
            &mut ratio,
            &mut [0.0],
        )
        .unwrap();
        assert_bits(&plain, &ratio);
        nudft1_direct_ratio(
            &[i64::from(integer)],
            &[Complex::new(1.0, 0.5)],
            Sign::Plus,
            &mut ratio,
            &mut [0.0],
        )
        .unwrap();
        assert_bits(&plain, &ratio);
    }
}
