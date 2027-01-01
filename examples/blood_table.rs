//! Input-only reference cases for the native Blood replay.
//! Columns: function, decimal case ordinal, comma-separated input bits, result bits or error text.
//! The ordinal distinguishes three independent calls of each zero constructor.
use ricemath_nufft::{Complex, ComplexVariance, Error, nufft_scratch_len};
use std::io::{self, Write};

const CASES_64: [[u64; 4]; 10] = [
    [
        0x3ff0_0000_0000_0000,
        0x4000_0000_0000_0000,
        0x4008_0000_0000_0000,
        0xc010_0000_0000_0000,
    ],
    [
        0x0000_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x3ff0_0000_0000_0000,
    ],
    [
        0x3ff8_0000_0000_0000,
        0xc000_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x0000_0000_0000_0000,
    ],
    [
        0x0000_0000_0000_0000,
        0x8000_0000_0000_0000,
        0x8000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ],
    [
        0x0000_0000_0000_0001,
        0x8000_0000_0000_0001,
        0x3fe0_0000_0000_0000,
        0x0000_0000_0000_0000,
    ],
    [
        0x0010_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x3fe0_0000_0000_0000,
        0x0000_0000_0000_0000,
    ],
    [
        0x7fef_ffff_ffff_ffff,
        0x3ff0_0000_0000_0000,
        0x4000_0000_0000_0000,
        0x0000_0000_0000_0000,
    ],
    [
        0x7ff0_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x0000_0000_0000_0000,
    ],
    [
        0x7ff8_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x0000_0000_0000_0000,
    ],
    [
        0x3ff0_0000_0000_0001,
        0x3ff0_0000_0000_0000,
        0x3fef_ffff_ffff_ffff,
        0xbff0_0000_0000_0000,
    ],
];

fn cases_64(out: &mut impl Write) -> io::Result<()> {
    let cases = CASES_64;
    for id in 0..3 {
        let z = Complex::<f64>::ZERO;
        writeln!(
            out,
            "Complex.zero\t{id}\t-\t{:016x},{:016x}",
            z.re.to_bits(),
            z.im.to_bits()
        )?;
    }
    for (id, bits) in cases.into_iter().enumerate() {
        let [ar, ai, br, bi] = bits;
        let a = Complex::new(f64::from_bits(ar), f64::from_bits(ai));
        let b = Complex::new(f64::from_bits(br), f64::from_bits(bi));
        writeln!(
            out,
            "Complex.new\t{id}\t{ar:016x},{ai:016x}\t{:016x},{:016x}",
            a.re.to_bits(),
            a.im.to_bits()
        )?;
        for (name, value) in [("add", a + b), ("sub", a - b), ("mul", a * b)] {
            writeln!(
                out,
                "Complex.{name}\t{id}\t{ar:016x},{ai:016x},{br:016x},{bi:016x}\t{:016x},{:016x}",
                value.re.to_bits(),
                value.im.to_bits()
            )?;
        }
    }
    Ok(())
}

const CASES_32: [[u32; 4]; 10] = [
    [0x3f80_0000, 0x4000_0000, 0x4040_0000, 0xc080_0000],
    [0x0000_0000, 0x3f80_0000, 0x0000_0000, 0x3f80_0000],
    [0x3fc0_0000, 0xc000_0000, 0x3f80_0000, 0x0000_0000],
    [0x0000_0000, 0x8000_0000, 0x8000_0000, 0x0000_0000],
    [0x0000_0001, 0x8000_0001, 0x3f00_0000, 0x0000_0000],
    [0x0080_0000, 0x0000_0000, 0x3f00_0000, 0x0000_0000],
    [0x7f7f_ffff, 0x3f80_0000, 0x4000_0000, 0x0000_0000],
    [0x7f80_0000, 0x0000_0000, 0x3f80_0000, 0x0000_0000],
    [0x7fc0_0000, 0x0000_0000, 0x3f80_0000, 0x0000_0000],
    [0x3f80_0001, 0x3f80_0000, 0x3f7f_ffff, 0xbf80_0000],
];

fn cases_32(out: &mut impl Write) -> io::Result<()> {
    let cases = CASES_32;
    for id in 0..3 {
        let z = Complex::<f32>::ZERO;
        writeln!(
            out,
            "Complex_f32.zero\t{id}\t-\t{:08x},{:08x}",
            z.re.to_bits(),
            z.im.to_bits()
        )?;
    }
    for (id, bits) in cases.into_iter().enumerate() {
        let [ar, ai, br, bi] = bits;
        let a = Complex::new(f32::from_bits(ar), f32::from_bits(ai));
        let b = Complex::new(f32::from_bits(br), f32::from_bits(bi));
        writeln!(
            out,
            "Complex_f32.new\t{id}\t{ar:08x},{ai:08x}\t{:08x},{:08x}",
            a.re.to_bits(),
            a.im.to_bits()
        )?;
        for (name, value) in [("add", a + b), ("sub", a - b), ("mul", a * b)] {
            writeln!(
                out,
                "Complex_f32.{name}\t{id}\t{ar:08x},{ai:08x},{br:08x},{bi:08x}\t{:08x},{:08x}",
                value.re.to_bits(),
                value.im.to_bits()
            )?;
        }
    }
    Ok(())
}

fn scratch_cases(out: &mut impl Write) -> io::Result<()> {
    // Inputs: mode count and the bits of eps. Both precisions: normal, width above n, and each error.
    for (id, (n, eps)) in [
        (16_usize, 1e-9_f64),
        (3, 1e-12),
        (1, 0.1),
        (0, 1e-9),
        (4, 0.5),
        (4, f64::NAN),
        (usize::MAX, 1e-9),
    ]
    .into_iter()
    .enumerate()
    {
        let result = match nufft_scratch_len(n, eps) {
            Ok(v) => v.to_string(),
            Err(e) => e.to_string(),
        };
        writeln!(
            out,
            "nufft_scratch_len\t{id}\t{n},{:016x}\t{result}",
            eps.to_bits()
        )?;
    }
    for (id, (n, eps)) in [
        (16_usize, 1e-3_f32),
        (3, 1e-5),
        (1, 0.1),
        (0, 1e-3),
        (4, 1e-7),
        (4, 0.5),
        (usize::MAX, 1e-3),
    ]
    .into_iter()
    .enumerate()
    {
        let result = match nufft_scratch_len(n, eps) {
            Ok(v) => v.to_string(),
            Err(e) => e.to_string(),
        };
        writeln!(
            out,
            "nufft_scratch_len_f32\t{id}\t{n},{:08x}\t{result}",
            eps.to_bits()
        )?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    if std::env::args().any(|arg| arg == "--math") {
        let status = std::process::Command::new("python3")
            .args(["-I", "tools/blood_math_reference.py"])
            .status()?;
        if !status.success() {
            return Err(io::Error::other("private libm reference failed"));
        }
        return Ok(());
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    cases_64(&mut out)?;
    cases_32(&mut out)?;
    for id in 0..3 {
        let v = ComplexVariance::<f64>::ZERO;
        writeln!(
            out,
            "ComplexVariance.zero\t{id}\t-\t{:016x},{:016x},{:016x}",
            v.re.to_bits(),
            v.im.to_bits(),
            v.covariance.to_bits()
        )?;
        let v = ComplexVariance::<f32>::ZERO;
        writeln!(
            out,
            "ComplexVariance_f32.zero\t{id}\t-\t{:08x},{:08x},{:08x}",
            v.re.to_bits(),
            v.im.to_bits(),
            v.covariance.to_bits()
        )?;
    }
    for (id, (name, reason)) in [
        ("n", "must be positive"),
        ("points", "must be finite"),
        ("", ""),
    ]
    .into_iter()
    .enumerate()
    {
        writeln!(
            out,
            "Error.InvalidInput\t{id}\t{name},{reason}\t{}",
            Error::InvalidInput { name, reason }
        )?;
    }
    for (id, (name, expected, found)) in [("out", 8, 3), ("", 0, 0), ("scratch", usize::MAX, 0)]
        .into_iter()
        .enumerate()
    {
        writeln!(
            out,
            "Error.Length\t{id}\t{name},{expected},{found}\t{}",
            Error::Length {
                name,
                expected,
                found
            }
        )?;
    }
    for (id, function) in ["plan", "a", ""].into_iter().enumerate() {
        writeln!(
            out,
            "Error.Overflow\t{id}\t{function}\t{}",
            Error::Overflow { function }
        )?;
    }
    scratch_cases(&mut out)?;
    out.flush()?;
    Ok(())
}
