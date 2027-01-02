//! Input-only reference cases for the native Blood replay.
//! Columns: function, decimal case ordinal, comma-separated input bits, result bits or error text.
//! The ordinal distinguishes three independent calls of each zero constructor.
use ricemath_nufft::{
    Complex, ComplexVariance, Error, Float, InputStdDev, ModeOrder, Plan1, Sign, nudft1_direct,
    nudft1_direct_u, nufft_grid_scratch_len, nufft_scratch_len, nufft3, nufft3_scratch_len,
};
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

/// One result of `nufft_grid_scratch_len` for a shape of one to four axes.
fn grid_result<T: Float>(shape: &[usize], eps: T) -> String {
    let result = match *shape {
        [a] => nufft_grid_scratch_len([a], eps),
        [a, b] => nufft_grid_scratch_len([a, b], eps),
        [a, b, c] => nufft_grid_scratch_len([a, b, c], eps),
        [a, b, c, d] => nufft_grid_scratch_len([a, b, c, d], eps),
        _ => return String::from("unsupported"),
    };
    match result {
        Ok(v) => v.to_string(),
        Err(e) => e.to_string(),
    }
}

fn shape_text(shape: &[usize]) -> String {
    let parts: Vec<String> = shape.iter().map(ToString::to_string).collect();
    parts.join(",")
}

fn grid_cases(out: &mut impl Write) -> io::Result<()> {
    // Inputs: the axis sizes, then the bits of eps. Normal, three axes, one and four axes,
    // a zero axis, eps out of range, a product above 2^32 - 1, and a size that overflows.
    let shapes: [&[usize]; 9] = [
        &[3, 4],
        &[1, 1],
        &[2, 3, 4],
        &[3],
        &[3, 0],
        &[3, 4],
        &[65536, 65536],
        &[usize::MAX, 1],
        &[1, 1, 1, 1],
    ];
    let eps64 = [1e-9_f64, 1e-6, 1e-3, 1e-9, 1e-9, 0.5, 1e-9, 1e-9, 1e-9];
    for (id, (shape, eps)) in shapes.into_iter().zip(eps64).enumerate() {
        writeln!(
            out,
            "nufft_grid_scratch_len\t{id}\t{};{:016x}\t{}",
            shape_text(shape),
            eps.to_bits(),
            grid_result(shape, eps)
        )?;
    }
    let eps32 = [1e-3_f32, 1e-5, 1e-3, 1e-3, 1e-3, 0.5, 1e-3, 1e-3, 1e-7];
    for (id, (shape, eps)) in shapes.into_iter().zip(eps32).enumerate() {
        writeln!(
            out,
            "nufft_grid_scratch_len_f32\t{id}\t{};{:08x}\t{}",
            shape_text(shape),
            eps.to_bits(),
            grid_result(shape, eps)
        )?;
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

fn plan_cases(out: &mut impl Write) -> io::Result<()> {
    // Inputs: n, the bits of eps, the sign, the mode order and the scratch length.
    // Cases: normal, exact scratch, too short scratch, each error, and the order of checks.
    let sign_text = |s: Sign| if s == Sign::Plus { "Plus" } else { "Minus" };
    let order_text = |m: ModeOrder| {
        if m == ModeOrder::Rising {
            "Rising"
        } else {
            "Fft"
        }
    };
    let cases_64 = [
        (3_usize, 1e-6_f64, Sign::Plus, ModeOrder::Fft, 64_usize),
        (16, 1e-9, Sign::Minus, ModeOrder::Rising, 32),
        (3, 1e-12, Sign::Plus, ModeOrder::Rising, 63),
        (0, 1e-9, Sign::Plus, ModeOrder::Rising, 64),
        (4, 0.5, Sign::Plus, ModeOrder::Rising, 64),
        (0, 0.5, Sign::Plus, ModeOrder::Rising, 0),
        (4, f64::NAN, Sign::Minus, ModeOrder::Fft, 64),
        (4_294_967_295, 1e-9, Sign::Plus, ModeOrder::Rising, 0),
    ];
    for (id, (n, eps, sign, mode, len)) in cases_64.into_iter().enumerate() {
        let mut order = [0_usize; 1];
        let mut scratch = vec![Complex::<f64>::ZERO; len];
        let result = match Plan1::new(n, eps, sign, mode, &mut order, &mut scratch) {
            Ok(_) => "ok".to_string(),
            Err(e) => e.to_string(),
        };
        writeln!(
            out,
            "Plan1.new\t{id}\t{n},{:016x},{},{},{len}\t{result}",
            eps.to_bits(),
            sign_text(sign),
            order_text(mode)
        )?;
    }
    let cases_32 = [
        (3_usize, 1e-5_f32, Sign::Minus, ModeOrder::Rising, 64_usize),
        (16, 1e-3, Sign::Plus, ModeOrder::Fft, 32),
        (16, 1e-3, Sign::Plus, ModeOrder::Rising, 31),
        (0, 1e-3, Sign::Plus, ModeOrder::Rising, 64),
        (4, 1e-7, Sign::Plus, ModeOrder::Rising, 64),
        (4, 0.5, Sign::Minus, ModeOrder::Fft, 64),
    ];
    for (id, (n, eps, sign, mode, len)) in cases_32.into_iter().enumerate() {
        let mut order = [0_usize; 1];
        let mut scratch = vec![Complex::<f32>::ZERO; len];
        let result = match Plan1::new(n, eps, sign, mode, &mut order, &mut scratch) {
            Ok(_) => "ok".to_string(),
            Err(e) => e.to_string(),
        };
        writeln!(
            out,
            "Plan1_f32.new\t{id}\t{n},{:08x},{},{},{len}\t{result}",
            eps.to_bits(),
            sign_text(sign),
            order_text(mode)
        )?;
    }
    Ok(())
}

/// Hexadecimal bits of a float of the table: 16 digits for f64, 8 for f32.
trait Bits: Float {
    fn hex(self) -> String;
}

/// The input value as T; a finite value too large for f32 becomes the largest f32.
fn make<T: Bits>(v: f64) -> T {
    let r = T::from_f64(v);
    if r.is_finite() || !v.is_finite() {
        r
    } else {
        T::from_f64(f64::from(f32::MAX).copysign(v))
    }
}

impl Bits for f64 {
    fn hex(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}

impl Bits for f32 {
    fn hex(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}

fn list<T: Bits>(values: &[T]) -> String {
    if values.is_empty() {
        return "-".to_string();
    }
    let parts: Vec<String> = values.iter().map(|v| v.hex()).collect();
    parts.join(",")
}

fn pairs<T: Bits>(values: &[Complex<T>]) -> String {
    let flat: Vec<T> = values.iter().flat_map(|c| [c.re, c.im]).collect();
    list(&flat)
}

fn triples<T: Bits>(values: &[ComplexVariance<T>]) -> String {
    let flat: Vec<T> = values
        .iter()
        .flat_map(|c| [c.re, c.im, c.covariance])
        .collect();
    list(&flat)
}

fn sign_number(sign: Sign) -> u8 {
    match sign {
        Sign::Minus => 0,
        Sign::Plus => 1,
    }
}

type Direct = (Sign, Vec<f64>, Vec<[f64; 2]>, usize);

fn direct_inputs() -> Vec<Direct> {
    let big = f64::MAX;
    vec![
        (Sign::Plus, vec![0.0, 0.5], vec![[1.0, 0.0], [1.0, 0.0]], 3),
        (
            Sign::Minus,
            vec![0.25, -1.0, 2.0],
            vec![[1.0, 2.0], [-0.5, 0.25], [3.0, -1.0]],
            4,
        ),
        (Sign::Plus, vec![], vec![], 5),
        (Sign::Plus, vec![0.0, 1.0], vec![[1.0, 0.0]], 3),
        (Sign::Minus, vec![0.5], vec![[1.0, 0.0]], 0),
        (Sign::Plus, vec![f64::NAN], vec![[1.0, 0.0]], 2),
        (Sign::Plus, vec![0.5], vec![[f64::INFINITY, 0.0]], 2),
        (Sign::Plus, vec![0.0, 0.0], vec![[big, 0.0], [big, 0.0]], 1),
        (Sign::Minus, vec![3.0], vec![[2.0, -1.0]], 1),
        (
            Sign::Minus,
            vec![1.0e6, 1.5],
            vec![[1.0, 1.0], [0.5, -2.0]],
            6,
        ),
    ]
}

fn direct_rows<T: Bits>(out: &mut impl Write, name: &str) -> io::Result<()> {
    for (id, (sign, points, strengths, n)) in direct_inputs().into_iter().enumerate() {
        let points: Vec<T> = points.into_iter().map(make::<T>).collect();
        let strengths: Vec<Complex<T>> = strengths
            .into_iter()
            .map(|[re, im]| Complex::new(make::<T>(re), make::<T>(im)))
            .collect();
        let mut result = vec![Complex::ZERO; n];
        let text = match nudft1_direct(&points, &strengths, sign, &mut result) {
            Ok(()) => pairs(&result),
            Err(e) => e.to_string(),
        };
        writeln!(
            out,
            "{name}\t{id}\t{};{};{};{n}\t{text}",
            sign_number(sign),
            list(&points),
            pairs(&strengths)
        )?;
    }
    Ok(())
}

/// A case of the uncertainty form: sign, points, strengths, strength and point std devs, sizes.
struct Uncertain {
    sign: Sign,
    points: Vec<f64>,
    strengths: Vec<[f64; 2]>,
    s_dev: Vec<[f64; 2]>,
    p_dev: Vec<f64>,
    n: usize,
    v: usize,
}

fn uncertain_inputs() -> Vec<Uncertain> {
    let case =
        |sign, points: &[f64], strengths: &[[f64; 2]], s_dev: &[[f64; 2]], p_dev: &[f64], n, v| {
            Uncertain {
                sign,
                points: points.to_vec(),
                strengths: strengths.to_vec(),
                s_dev: s_dev.to_vec(),
                p_dev: p_dev.to_vec(),
                n,
                v,
            }
        };
    let one = [[1.0, 0.0], [1.0, 0.0]];
    vec![
        case(Sign::Plus, &[0.0, 0.5], &one, &[[0.5, 0.0]], &[0.0], 3, 3),
        case(
            Sign::Minus,
            &[0.25, -1.0, 2.0],
            &[[1.0, 2.0], [-0.5, 0.25], [3.0, -1.0]],
            &[[0.1, 0.2], [0.0, 0.5], [0.25, 0.125]],
            &[0.01, 0.0, 0.5],
            4,
            4,
        ),
        case(Sign::Plus, &[], &[], &[[0.5, 0.5]], &[0.0], 2, 2),
        case(
            Sign::Plus,
            &[0.0, 0.5, 1.0],
            &[[1.0, 0.0]; 3],
            &[[0.5, 0.0]; 2],
            &[0.0],
            3,
            3,
        ),
        case(Sign::Plus, &[0.0, 0.5], &one, &[[0.5, 0.0]], &[-0.5], 3, 3),
        case(
            Sign::Plus,
            &[0.0, 0.5],
            &one,
            &[[0.5, f64::NAN]],
            &[0.0],
            3,
            3,
        ),
        case(
            Sign::Plus,
            &[0.0, 0.5],
            &one,
            &[[0.5, 0.0]],
            &[0.0, 0.0, 0.0],
            3,
            3,
        ),
        case(Sign::Plus, &[0.0, 0.5], &one, &[[0.5, 0.0]], &[0.0], 3, 2),
    ]
}

fn uncertain_inputs_more() -> Vec<Uncertain> {
    let case =
        |sign, points: &[f64], strengths: &[[f64; 2]], s_dev: &[[f64; 2]], p_dev: &[f64], n, v| {
            Uncertain {
                sign,
                points: points.to_vec(),
                strengths: strengths.to_vec(),
                s_dev: s_dev.to_vec(),
                p_dev: p_dev.to_vec(),
                n,
                v,
            }
        };
    vec![
        case(
            Sign::Plus,
            &[0.0, 0.5],
            &[[1.0, 0.0]],
            &[[0.5, 0.0]],
            &[0.0],
            3,
            3,
        ),
        case(
            Sign::Plus,
            &[0.0, 0.5],
            &[[f64::INFINITY, 0.0]; 2],
            &[[0.5, 0.0]],
            &[0.0],
            3,
            3,
        ),
        case(
            Sign::Plus,
            &[0.5],
            &[[1.0, 0.0]],
            &[[f64::MAX, 0.0]],
            &[0.0],
            3,
            3,
        ),
        case(
            Sign::Minus,
            &[1.0e6, 1.5],
            &[[1.0, 1.0], [0.5, -2.0]],
            &[[0.5, 0.25]],
            &[1.0e-6],
            6,
            6,
        ),
    ]
}

fn uncertain_rows<T: Bits>(out: &mut impl Write, name: &str) -> io::Result<()> {
    for (id, c) in uncertain_inputs()
        .into_iter()
        .chain(uncertain_inputs_more())
        .enumerate()
    {
        let points: Vec<T> = c.points.iter().map(|&v| make::<T>(v)).collect();
        let cx =
            |[re, im]: &[f64; 2]| Complex::new(make::<T>(re.to_owned()), make::<T>(im.to_owned()));
        let strengths: Vec<Complex<T>> = c.strengths.iter().map(cx).collect();
        let s_dev: Vec<Complex<T>> = c.s_dev.iter().map(cx).collect();
        let p_dev: Vec<T> = c.p_dev.iter().map(|&v| make::<T>(v)).collect();
        let mut result = vec![Complex::ZERO; c.n];
        let mut variance = vec![ComplexVariance::ZERO; c.v];
        let std_dev = InputStdDev {
            strengths: &s_dev,
            points: &p_dev,
        };
        let done = nudft1_direct_u(
            &points,
            &strengths,
            std_dev,
            c.sign,
            &mut result,
            &mut variance,
        );
        let text = match done {
            Ok(()) => format!("{};{}", pairs(&result), triples(&variance)),
            Err(e) => e.to_string(),
        };
        writeln!(
            out,
            "{name}\t{id}\t{};{};{};{};{};{};{}\t{text}",
            sign_number(c.sign),
            list(&points),
            pairs(&strengths),
            pairs(&s_dev),
            list(&p_dev),
            c.n,
            c.v
        )?;
    }
    Ok(())
}

fn nudft_rows(out: &mut impl Write) -> io::Result<()> {
    direct_rows::<f64>(out, "nudft1_direct")?;
    direct_rows::<f32>(out, "nudft1_direct_f32")?;
    uncertain_rows::<f64>(out, "nudft1_direct_u")?;
    uncertain_rows::<f32>(out, "nudft1_direct_u_f32")
}

/// One input of the targets functions: the inputs are flat lists of coordinates and real and imaginary parts.
struct Case {
    d: usize,
    sign: u8,
    points: Vec<f64>,
    strengths: Vec<f64>,
    aims: Vec<f64>,
    eps: f64,
    out: usize,
    scratch: usize,
}

/// A grid of exact values for the fast path: more than 4096 point and target pairs.
fn large(d: usize, sign: u8) -> Case {
    let n = 65_u32;
    let axis = |i: u32, a: usize| -> f64 {
        match a {
            0 => f64::from(i) * 0.125,
            1 => f64::from(i % 9) * 0.25,
            _ => f64::from(i % 4) * 0.5,
        }
    };
    Case {
        d,
        sign,
        points: (0..n)
            .flat_map(|i| (0..d).map(move |a| axis(i, a)))
            .collect(),
        strengths: (0..n)
            .flat_map(|i| [f64::from(i % 7) - 3.0, f64::from(i % 5) * 0.5])
            .collect(),
        aims: (0..n)
            .flat_map(|j| (0..d).map(move |a| axis(j, a) * 0.5 - 2.0))
            .collect(),
        eps: 1e-4,
        out: 65,
        scratch: match d {
            1 => 1_000,
            2 => 10_000,
            _ => 600_000,
        },
    }
}

fn targets_inputs() -> Vec<Case> {
    let plain = |d, sign, points: &[f64], strengths: &[f64], targets: &[f64], out| Case {
        d,
        sign,
        points: points.to_vec(),
        strengths: strengths.to_vec(),
        aims: targets.to_vec(),
        eps: 1e-9,
        out,
        scratch: 300_000,
    };
    let mut cases = vec![
        plain(1, 1, &[0.5], &[2.0, 0.0], &[0.0, 0.3], 2),
        plain(
            2,
            0,
            &[0.0, 0.5, 1.0, -1.0],
            &[1.0, 0.5, -2.0, 0.25],
            &[0.25, 0.75, -0.5, 1.5],
            2,
        ),
        plain(
            3,
            1,
            &[0.1, 0.2, 0.3],
            &[1.0, -1.0],
            &[1.0, 2.0, 3.0, 0.5, 0.25, 0.125],
            2,
        ),
        plain(1, 1, &[0.5, 1.0], &[1.0, 0.0], &[0.0], 1),
        plain(1, 1, &[0.5], &[1.0, 0.0], &[0.0, 1.0], 3),
        plain(1, 1, &[0.5], &[f64::NAN, 0.0], &[0.0], 1),
        plain(1, 1, &[f64::NAN], &[1.0, 0.0], &[0.0], 1),
        plain(
            1,
            1,
            &[0.5, 1.0],
            &[1.0, 0.0, f64::INFINITY, 0.0],
            &[0.0],
            2,
        ),
        plain(1, 1, &[f64::INFINITY], &[1.0, 0.0], &[f64::NAN], 1),
        plain(1, 1, &[0.5], &[f64::MAX, 0.0], &[0.0, 0.0], 2),
        plain(
            1,
            1,
            &[0.5, 1.5],
            &[f64::MAX, 0.0, f64::MAX, 0.0],
            &[0.0],
            1,
        ),
    ];
    let mut short = plain(1, 1, &[0.5], &[1.0, 0.0], &[0.0, 1.0], 2);
    short.scratch = 1;
    cases.push(short);
    let mut loose = plain(1, 1, &[0.5], &[1.0, 0.0], &[0.0, 1.0], 2);
    loose.eps = 0.5;
    cases.push(loose);
    cases.push(plain(
        4,
        1,
        &[0.0, 0.0, 0.0, 0.0],
        &[1.0, 0.0],
        &[0.0, 0.0, 0.0, 0.0],
        1,
    ));
    cases.push(large(1, 1));
    cases.push(large(2, 0));
    cases
}

/// The scratch length inputs: dimension, points, targets and eps.
fn targets_scratch_inputs() -> Vec<Case> {
    let make = |d, points: &[f64], targets: &[f64], eps| Case {
        d,
        sign: 1,
        points: points.to_vec(),
        strengths: Vec::new(),
        aims: targets.to_vec(),
        eps,
        out: 0,
        scratch: 0,
    };
    vec![
        make(1, &[0.5], &[1.0], 1e-6),
        make(2, &[0.0, 0.0, 1.0, 2.0], &[0.5, 0.25, -1.0, 3.0], 1e-9),
        make(3, &[0.0, 1.0, 2.0], &[0.5, 0.25, 0.125], 1e-3),
        make(4, &[0.0, 0.0, 0.0, 0.0], &[0.0, 0.0, 0.0, 0.0], 1e-6),
        make(1, &[0.5], &[1.0], 0.5),
        make(1, &[f64::NAN], &[1.0], 1e-6),
        make(1, &[0.5], &[f64::INFINITY], 1e-6),
        make(1, &[1e300], &[1e300], 1e-6),
        make(1, &[], &[], 1e-6),
        make(2, &[0.0, 0.0, 1e6, 1e6], &[0.0, 0.0, 1.0, 1.0], 1e-6),
    ]
}

fn split<T: Bits, const D: usize>(flat: &[f64]) -> Vec<[T; D]> {
    flat.chunks(D)
        .map(|c| core::array::from_fn(|a| make::<T>(c.get(a).copied().unwrap_or(0.0))))
        .collect()
}

fn targets_text<T: Bits, const D: usize>(c: &Case, scratch_only: bool) -> String {
    let points = split::<T, D>(&c.points);
    let targets = split::<T, D>(&c.aims);
    let eps = make::<T>(c.eps);
    if scratch_only {
        return match nufft3_scratch_len(&points, &targets, eps) {
            Ok(v) => v.to_string(),
            Err(e) => e.to_string(),
        };
    }
    let strengths: Vec<Complex<T>> = c
        .strengths
        .chunks(2)
        .map(|p| {
            Complex::new(
                make::<T>(p.first().copied().unwrap_or(0.0)),
                make::<T>(p.get(1).copied().unwrap_or(0.0)),
            )
        })
        .collect();
    let sign = if c.sign == 0 { Sign::Minus } else { Sign::Plus };
    let mut out = vec![Complex::<T>::ZERO; c.out];
    let mut work = vec![Complex::<T>::ZERO; c.scratch];
    match nufft3(
        &points, &strengths, &targets, sign, eps, &mut out, &mut work,
    ) {
        Ok(()) => pairs(&out),
        Err(e) => e.to_string(),
    }
}

fn targets_result<T: Bits>(c: &Case, scratch_only: bool) -> String {
    match c.d {
        1 => targets_text::<T, 1>(c, scratch_only),
        2 => targets_text::<T, 2>(c, scratch_only),
        3 => targets_text::<T, 3>(c, scratch_only),
        _ => targets_text::<T, 4>(c, scratch_only),
    }
}

fn targets_rows<T: Bits>(out: &mut impl Write, suffix: &str) -> io::Result<()> {
    let flat = |v: &[f64]| list(&v.iter().map(|&x| make::<T>(x)).collect::<Vec<T>>());
    for (id, c) in targets_scratch_inputs().iter().enumerate() {
        let input = format!(
            "{};{};{};{}",
            c.d,
            flat(&c.points),
            flat(&c.aims),
            make::<T>(c.eps).hex()
        );
        writeln!(
            out,
            "nufft3_scratch_len{suffix}\t{id}\t{input}\t{}",
            targets_result::<T>(c, true)
        )?;
    }
    for (id, c) in targets_inputs().iter().enumerate() {
        let input = format!(
            "{};{};{};{};{};{};{};{}",
            c.d,
            c.sign,
            flat(&c.points),
            flat(&c.strengths),
            flat(&c.aims),
            make::<T>(c.eps).hex(),
            c.out,
            c.scratch
        );
        writeln!(
            out,
            "nufft3{suffix}\t{id}\t{input}\t{}",
            targets_result::<T>(c, false)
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
    grid_cases(&mut out)?;
    plan_cases(&mut out)?;
    nudft_rows(&mut out)?;
    targets_rows::<f64>(&mut out, "")?;
    targets_rows::<f32>(&mut out, "_f32")?;
    out.flush()?;
    Ok(())
}
