//! The example of `docs/guide/numbers-with-an-uncertainty.md`. The gate runs it and
//! compares its output with the page.

use std::io::Write;

use ricemath_nufft::{
    Complex, ComplexVariance, InputStdDev, Sign, nufft_scratch_len, nufft1, nufft1_u,
};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut o = std::io::stdout().lock();
    // Three readings of a signal at three times (radians), and three modes out.
    let points = [0.5_f64, 1.5, 2.5];
    let strengths = [
        Complex::new(1.0, 0.0),
        Complex::new(2.0, 0.0),
        Complex::new(3.0, 0.0),
    ];
    let eps = 1e-9;
    let mut scratch = vec![Complex::ZERO; nufft_scratch_len::<f64>(7, eps)?];

    // Plain call.
    let mut out = [Complex::ZERO; 3];
    nufft1(
        &points,
        &strengths,
        Sign::Minus,
        eps,
        &mut out,
        &mut scratch,
    )?;
    writeln!(o, "plain:")?;
    for (k, v) in out.iter().enumerate() {
        writeln!(o, "  mode {k}: {:.4} {:+.4}i", v.re, v.im)?;
    }

    // The same call with std_dev 0 for every input: an exact number.
    let zero = InputStdDev {
        strengths: &[Complex::ZERO],
        points: &[0.0],
    };
    let mut same = [Complex::ZERO; 3];
    let mut var = [ComplexVariance::ZERO; 3];
    nufft1_u(
        &points,
        &strengths,
        zero,
        Sign::Minus,
        eps,
        &mut same,
        &mut var,
        &mut scratch,
    )?;
    writeln!(o, "same values with std_dev 0: {}", same == out)?;
    writeln!(
        o,
        "variance with std_dev 0: {}",
        var.iter().all(|v| v.re == 0.0 && v.im == 0.0)
    )?;

    // Each strength is known to 0.1 in both parts. Positions are exact.
    let std_dev = InputStdDev {
        strengths: &[Complex::new(0.1, 0.1)],
        points: &[0.0],
    };
    nufft1_u(
        &points,
        &strengths,
        std_dev,
        Sign::Minus,
        eps,
        &mut same,
        &mut var,
        &mut scratch,
    )?;
    writeln!(o, "with uncertainty:")?;
    for (k, (v, w)) in same.iter().zip(&var).enumerate() {
        writeln!(
            o,
            "  mode {k}: {:.4} {:+.4}i, std_dev {:.4} and {:.4}",
            v.re,
            v.im,
            w.re.sqrt(),
            w.im.sqrt()
        )?;
    }
    Ok(())
}
