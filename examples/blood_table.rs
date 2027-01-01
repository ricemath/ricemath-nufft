//! Input-only reference cases for the native Blood replay.
//! Columns: function, decimal case ordinal, comma-separated input bits, result bits or error text.
//! The ordinal distinguishes three independent calls of each zero constructor.
use ricemath_nufft::{Complex, Error};
use std::io::{self, Write};

fn cases_64(out: &mut impl Write) -> io::Result<()> {
    let cases: [[u64; 4]; 10] = [
        [
            0x3ff0000000000000,
            0x4000000000000000,
            0x4008000000000000,
            0xc010000000000000,
        ],
        [
            0x0000000000000000,
            0x3ff0000000000000,
            0x0000000000000000,
            0x3ff0000000000000,
        ],
        [
            0x3ff8000000000000,
            0xc000000000000000,
            0x3ff0000000000000,
            0x0000000000000000,
        ],
        [
            0x0000000000000000,
            0x8000000000000000,
            0x8000000000000000,
            0x0000000000000000,
        ],
        [
            0x0000000000000001,
            0x8000000000000001,
            0x3fe0000000000000,
            0x0000000000000000,
        ],
        [
            0x0010000000000000,
            0x0000000000000000,
            0x3fe0000000000000,
            0x0000000000000000,
        ],
        [
            0x7fefffffffffffff,
            0x3ff0000000000000,
            0x4000000000000000,
            0x0000000000000000,
        ],
        [
            0x7ff0000000000000,
            0x0000000000000000,
            0x3ff0000000000000,
            0x0000000000000000,
        ],
        [
            0x7ff8000000000000,
            0x0000000000000000,
            0x3ff0000000000000,
            0x0000000000000000,
        ],
        [
            0x3ff0000000000001,
            0x3ff0000000000000,
            0x3fefffffffffffff,
            0xbff0000000000000,
        ],
    ];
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

fn cases_32(out: &mut impl Write) -> io::Result<()> {
    let cases: [[u32; 4]; 10] = [
        [0x3f800000, 0x40000000, 0x40400000, 0xc0800000],
        [0x00000000, 0x3f800000, 0x00000000, 0x3f800000],
        [0x3fc00000, 0xc0000000, 0x3f800000, 0x00000000],
        [0x00000000, 0x80000000, 0x80000000, 0x00000000],
        [0x00000001, 0x80000001, 0x3f000000, 0x00000000],
        [0x00800000, 0x00000000, 0x3f000000, 0x00000000],
        [0x7f7fffff, 0x3f800000, 0x40000000, 0x00000000],
        [0x7f800000, 0x00000000, 0x3f800000, 0x00000000],
        [0x7fc00000, 0x00000000, 0x3f800000, 0x00000000],
        [0x3f800001, 0x3f800000, 0x3f7fffff, 0xbf800000],
    ];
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

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    cases_64(&mut out)?;
    cases_32(&mut out)?;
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
    out.flush()
}
