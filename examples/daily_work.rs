//! The examples of `docs/pages/examples.md`. The gate runs this program and compares its output
//! with the page.

use std::io::Write;

use ricemath_nufft::{
    Complex, ComplexVariance, InputStdDev, Sign, nufft_scratch_len, nufft1, nufft1_u, nufft2, polar,
};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut o = std::io::stdout().lock();
    let eps = 1e-9;
    let mut scratch = vec![Complex::ZERO; nufft_scratch_len::<f64>(7, eps)?];

    // Example 1: a sensor read at uneven times. A point is a time in radians of the cycle.
    writeln!(o, "example 1: readings at uneven times")?;
    let times = [0.4_f64, 1.1, 2.3, 3.0, 4.6, 5.5];
    let volts = [
        Complex::new(1.2, 0.0),
        Complex::new(0.8, 0.0),
        Complex::new(-0.3, 0.0),
        Complex::new(-1.0, 0.0),
        Complex::new(0.1, 0.0),
        Complex::new(1.1, 0.0),
    ];
    let mut modes = [Complex::ZERO; 3];
    nufft1(&times, &volts, Sign::Minus, eps, &mut modes, &mut scratch)?;
    for (k, m) in modes.iter().enumerate() {
        writeln!(o, "  mode {k}: {:.4} {:+.4}i volt", m.re, m.im)?;
    }

    // Example 2: from three modes back to the wave at scattered times.
    writeln!(o, "example 2: wave value at chosen times")?;
    let wanted = [0.0_f64, 1.0, 2.0];
    let mut wave = [Complex::ZERO; 3];
    nufft2(&wanted, &modes, Sign::Plus, eps, &mut wave, &mut scratch)?;
    for (t, w) in wanted.iter().zip(&wave) {
        writeln!(o, "  t = {t:.1} rad: {:.4} {:+.4}i volt", w.re, w.im)?;
    }

    // Example 3: the same readings, each known to 0.05 volt. Amplitude and phase of mode 1.
    writeln!(o, "example 3: amplitude and phase with uncertainty")?;
    let std_dev = InputStdDev {
        strengths: &[Complex::new(0.05, 0.05)],
        points: &[0.0],
    };
    let mut values = [Complex::ZERO; 3];
    let mut var = [ComplexVariance::ZERO; 3];
    nufft1_u(
        &times,
        &volts,
        std_dev,
        Sign::Minus,
        eps,
        &mut values,
        &mut var,
        &mut scratch,
    )?;
    let p = polar(values[1], var[1])?;
    writeln!(
        o,
        "  amplitude {:.4} +/- {:.4} volt, phase {:.4} +/- {:.4} rad",
        p.amplitude, p.amplitude_std_dev, p.phase, p.phase_std_dev
    )?;
    Ok(())
}
