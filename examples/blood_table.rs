//! Input-only reference cases for the native Blood replay.
//! Columns: function, decimal case ordinal, comma-separated input bits, result bits or error text.
//! The ordinal distinguishes three independent calls of each zero constructor.
use ricemath_nufft::{
    Complex, ComplexVariance, Error, Float, GridStdDev, InputStdDev, ModeOrder, Plan1, Sign,
    nudft1_direct, nudft1_direct_u, nufft_grid_scratch_len, nufft_scratch_len, nufft1_2d,
    nufft1_2d_u, nufft1_3d, nufft1_3d_u, nufft2_2d, nufft2_2d_u, nufft2_3d, nufft2_3d_u, nufft3,
    nufft3_scratch_len, nufft3_u,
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

struct Grid1Case {
    sign: u8,
    shape: [usize; 2],
    points: Vec<f64>,
    strengths: Vec<f64>,
    eps64: f64,
    eps32: f32,
    out: usize,
    scratch: usize,
}

fn grid1_fixture_sets() -> Vec<(Vec<f64>, Vec<f64>)> {
    let p20 = vec![
        -2.689_453_125,
        -2.409_179_687_5,
        -2.462_890_625,
        -0.253_906_25,
        -1.789_062_5,
        2.746_093_75,
        2.215_820_312_5,
        -0.676_757_812_5,
        -1.129_882_812_5,
        1.705_078_125,
        -1.444_335_937_5,
        1.711_914_062_5,
        -2.856_445_312_5,
        1.507_812_5,
        2.307_617_187_5,
        -1.875,
        0.303_710_937_5,
        1.965_820_312_5,
        0.005_859_375,
        2.641_601_562_5,
        0.930_664_062_5,
        -0.166_015_625,
        1.210_937_5,
        0.416_992_187_5,
        0.874_023_437_5,
        -0.996_093_75,
        -2.854_492_187_5,
        -2.922_851_562_5,
        -0.229_492_187_5,
        0.577_148_437_5,
        -0.594_726_562_5,
        -0.101_562_5,
        0.247_070_312_5,
        1.063_476_562_5,
        -1.826_171_875,
        1.341_796_875,
        -1.722_656_25,
        -1.252_929_687_5,
        -1.296_875,
        -2.951_171_875,
    ];
    let s20 = vec![
        1.078_125, 1.359_375, -1.687_5, 0.062_5, 1.875, 1.234_375, 0.421_875, 1.812_5, 0.859_375,
        -0.265_625, -0.890_625, 0.25, -0.890_625, -1.25, 0.0, -0.828_125, 0.468_75, -1.218_75,
        -1.421_875, 0.640_625, 1.765_625, -1.203_125, 0.828_125, 1.468_75, 0.515_625, -0.375,
        1.812_5, 1.531_25, 0.078_125, -1.515_625, -1.890_625, -1.265_625, 1.187_5, -2.0, 1.937_5,
        0.656_25, -0.062_5, 0.593_75, -1.5, -0.484_375,
    ];
    let p1 = [-2.689_453_125, -2.409_179_687_5];
    let p5: Vec<f64> = (0..5).flat_map(|_| p1).collect();
    let s5 = vec![
        -0.937_5, -1.5, 0.031_25, -1.062_5, 1.953_125, 1.593_75, 1.765_625, 1.031_25, -0.328_125,
        -1.25,
    ];
    let p3 = [
        -2.689_453_125,
        -2.409_179_687_5,
        -2.462_890_625,
        -0.253_906_25,
        -1.789_062_5,
        2.746_093_75,
    ];
    let p6: Vec<f64> = (0..2).flat_map(|_| p3).collect();
    let s6 = vec![
        -1.562_5, -1.281_25, -1.328_125, 0.875, -0.656_25, 0.453_125, 0.0, -0.312_5, -1.718_75,
        -0.734_375, 1.437_5, 1.140_625,
    ];
    vec![
        (p20, s20),
        (p5, s5),
        (p6, s6),
        (p1.to_vec(), vec![-0.109_375, -0.968_75]),
        (Vec::new(), Vec::new()),
    ]
}

fn grid1_case(
    sign: u8,
    shape: [usize; 2],
    points: &[f64],
    strengths: &[f64],
    eps: (f64, f32),
    sizes: (usize, usize),
) -> Grid1Case {
    Grid1Case {
        sign,
        shape,
        points: points.to_vec(),
        strengths: strengths.to_vec(),
        eps64: eps.0,
        eps32: eps.1,
        out: sizes.0,
        scratch: sizes.1,
    }
}

fn grid1_extra_a() -> Vec<Grid1Case> {
    let big = f64::MAX;
    vec![
        grid1_case(
            1,
            [3, 4],
            &[0.1, -0.4],
            &[2.0, -1.0],
            (1e-9, 1e-5),
            (12, 2200),
        ),
        grid1_case(
            1,
            [1, 1],
            &[big, -big],
            &[2.0, 0.0],
            (1e-9, 1e-5),
            (1, 2200),
        ),
        grid1_case(1, [0, 1], &[0.1, 0.1], &[0.2, 0.3], (1e-6, 1e-5), (1, 1056)),
        grid1_case(
            1,
            [65536, 65536],
            &[0.1, 0.1],
            &[0.2, 0.3],
            (1e-6, 1e-5),
            (1, 1056),
        ),
        grid1_case(1, [1, 1], &[0.1, 0.1], &[], (1e-6, 1e-5), (1, 1056)),
        grid1_case(1, [1, 1], &[0.1, 0.1], &[0.2, 0.3], (1e-6, 1e-5), (0, 1056)),
    ]
}

fn grid1_extra_b() -> Vec<Grid1Case> {
    let big = f64::MAX;
    vec![
        grid1_case(
            1,
            [1, 1],
            &[f64::NAN, 0.1],
            &[0.2, 0.3],
            (1e-6, 1e-5),
            (1, 1056),
        ),
        grid1_case(
            1,
            [1, 1],
            &[0.1, 0.1],
            &[f64::INFINITY, 0.3],
            (1e-6, 1e-5),
            (1, 1056),
        ),
        grid1_case(
            1,
            [1, 1],
            &[0.1, 0.1],
            &[0.2, 0.3],
            (1e-15, 1e-7),
            (1, 1056),
        ),
        grid1_case(1, [1, 1], &[0.1, 0.1], &[0.2, 0.3], (1e-6, 1e-5), (1, 0)),
        grid1_case(
            1,
            [1, 1],
            &[0.0; 4],
            &[big, 0.0, big, 0.0],
            (1e-6, 1e-5),
            (1, 1056),
        ),
    ]
}

fn grid1_inputs() -> Vec<Grid1Case> {
    let mut cases = Vec::new();
    for (pts, strs) in grid1_fixture_sets() {
        for sign in [0, 1] {
            cases.push(grid1_case(
                sign,
                [3, 4],
                &pts,
                &strs,
                (1e-12, 1e-5),
                (12, 5000),
            ));
        }
    }
    cases.extend(grid1_extra_a());
    cases.extend(grid1_extra_b());
    cases
}

fn grid1_rows<T: Bits>(out: &mut impl Write, suffix: &str, single: bool) -> io::Result<()> {
    let flat = |v: &[f64]| list(&v.iter().map(|&x| make::<T>(x)).collect::<Vec<T>>());
    for (id, c) in grid1_inputs().iter().enumerate() {
        let eps = if single {
            T::from_f64(f64::from(c.eps32))
        } else {
            make::<T>(c.eps64)
        };
        let points = split::<T, 2>(&c.points);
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
        let mut buf = vec![Complex::<T>::ZERO; c.out];
        let mut work = vec![Complex::<T>::ZERO; c.scratch];
        let text = match nufft1_2d(&points, &strengths, c.shape, sign, eps, &mut buf, &mut work) {
            Ok(()) => pairs(&buf),
            Err(e) => e.to_string(),
        };
        writeln!(
            out,
            "nufft1_2d{suffix}\t{id}\t{};{},{};{};{};{};{};{}\t{text}",
            c.sign,
            c.shape[0],
            c.shape[1],
            flat(&c.points),
            flat(&c.strengths),
            eps.hex(),
            c.out,
            c.scratch
        )?;
    }
    Ok(())
}

struct Grid1UCase {
    sign: u8,
    shape: [usize; 2],
    points: Vec<f64>,
    strengths: Vec<f64>,
    s_dev: Vec<f64>,
    p_dev: Vec<f64>,
    eps64: f64,
    eps32: f32,
    out: usize,
    var: usize,
    scratch: usize,
}

fn grid1u_case(
    sign: u8,
    shape: [usize; 2],
    inputs: (&[f64], &[f64]),
    devs: (&[f64], &[f64]),
    sizes: (usize, usize, usize),
) -> Grid1UCase {
    Grid1UCase {
        sign,
        shape,
        points: inputs.0.to_vec(),
        strengths: inputs.1.to_vec(),
        s_dev: devs.0.to_vec(),
        p_dev: devs.1.to_vec(),
        eps64: 1e-9,
        eps32: 1e-5,
        out: sizes.0,
        var: sizes.1,
        scratch: sizes.2,
    }
}

fn grid1u_normal() -> Vec<Grid1UCase> {
    let big = f64::MAX;
    vec![
        grid1u_case(
            1,
            [3, 2],
            (
                &[0.0, 0.4, 0.3, 0.7, 0.6, 1.0],
                &[0.2, -0.3, 0.3, -0.3, 0.4, -0.3],
            ),
            (
                &[0.1, 0.2, 0.11, 0.2, 0.12, 0.2],
                &[0.001, 0.002, 0.002, 0.003, 0.003, 0.004],
            ),
            (6, 6, 2200),
        ),
        grid1u_case(
            0,
            [3, 2],
            (&[0.0, 0.4, 0.7, 0.9], &[0.7, -0.4, 0.7, -0.4]),
            (&[0.05, 0.1], &[0.0001, 0.0002]),
            (6, 6, 2200),
        ),
        grid1u_case(
            1,
            [1, 1],
            (&[0.2, -0.3], &[2.0, -1.0]),
            (&[0.0, 0.0], &[0.0, 0.0]),
            (1, 1, 2200),
        ),
        grid1u_case(0, [1, 1], (&[], &[]), (&[], &[]), (1, 1, 2200)),
        grid1u_case(
            1,
            [1, 1],
            (&[big, -big], &[2.0, 0.0]),
            (&[0.1, 0.2], &[0.0, 0.0]),
            (1, 1, 2200),
        ),
    ]
}

fn grid1u_errors_a() -> Vec<Grid1UCase> {
    let base = (&[0.1, 0.1][..], &[0.2, 0.3][..]);
    let dev = (&[0.1, 0.1][..], &[0.0, 0.0][..]);
    let mut bad_eps = grid1u_case(1, [1, 1], base, dev, (1, 1, 2200));
    bad_eps.eps64 = 1e-15;
    bad_eps.eps32 = 1e-7;
    vec![
        grid1u_case(1, [0, 1], base, dev, (1, 1, 2200)),
        grid1u_case(1, [1, 1], (&[0.1, 0.1], &[]), dev, (1, 1, 2200)),
        grid1u_case(1, [1, 1], base, dev, (0, 0, 2200)),
        grid1u_case(
            1,
            [1, 1],
            (&[f64::NAN, 0.1], &[0.2, 0.3]),
            dev,
            (1, 1, 2200),
        ),
        bad_eps,
        grid1u_case(1, [1, 1], base, dev, (1, 1, 0)),
    ]
}

fn grid1u_errors_b() -> Vec<Grid1UCase> {
    let base = (&[0.1, 0.1][..], &[0.2, 0.3][..]);
    let big = f64::MAX;
    vec![
        grid1u_case(1, [1, 1], base, (&[], &[0.0, 0.0]), (1, 1, 2200)),
        grid1u_case(1, [1, 1], base, (&[0.1, 0.1], &[]), (1, 1, 2200)),
        grid1u_case(1, [1, 1], base, (&[-0.1, 0.0], &[0.0, 0.0]), (1, 1, 2200)),
        grid1u_case(
            1,
            [1, 1],
            base,
            (&[0.0, f64::NAN], &[0.0, 0.0]),
            (1, 1, 2200),
        ),
        grid1u_case(1, [1, 1], base, (&[0.0, 0.0], &[0.0, -0.1]), (1, 1, 2200)),
        grid1u_case(1, [1, 1], base, (&[0.0, 0.0], &[0.0, 0.0]), (1, 0, 2200)),
        grid1u_case(1, [1, 1], base, (&[big, 0.0], &[0.0, 0.0]), (1, 1, 2200)),
    ]
}

fn grid1u_inputs() -> Vec<Grid1UCase> {
    let mut cases = grid1u_normal();
    cases.extend(grid1u_errors_a());
    cases.extend(grid1u_errors_b());
    cases
}

fn grid1u_rows<T: Bits>(out: &mut impl Write, suffix: &str, single: bool) -> io::Result<()> {
    let flat = |v: &[f64]| list(&v.iter().map(|&x| make::<T>(x)).collect::<Vec<T>>());
    let cx = |v: &[f64]| -> Vec<Complex<T>> {
        v.chunks(2)
            .map(|p| {
                Complex::new(
                    make::<T>(p.first().copied().unwrap_or(0.0)),
                    make::<T>(p.get(1).copied().unwrap_or(0.0)),
                )
            })
            .collect()
    };
    for (id, c) in grid1u_inputs().iter().enumerate() {
        let eps = if single {
            T::from_f64(f64::from(c.eps32))
        } else {
            make::<T>(c.eps64)
        };
        let points = split::<T, 2>(&c.points);
        let strengths = cx(&c.strengths);
        let s_dev = cx(&c.s_dev);
        let p_dev = split::<T, 2>(&c.p_dev);
        let sign = if c.sign == 0 { Sign::Minus } else { Sign::Plus };
        let mut buf = vec![Complex::<T>::ZERO; c.out];
        let mut var = vec![ComplexVariance::<T>::ZERO; c.var];
        let mut work = vec![Complex::<T>::ZERO; c.scratch];
        let sd = GridStdDev {
            strengths: &s_dev,
            points: &p_dev,
        };
        let text = match nufft1_2d_u(
            &points,
            &strengths,
            c.shape,
            sd,
            sign,
            eps,
            (&mut buf, &mut var),
            &mut work,
        ) {
            Ok(()) => format!("{};{}", pairs(&buf), triples(&var)),
            Err(e) => e.to_string(),
        };
        writeln!(
            out,
            "nufft1_2d_u{suffix}\t{id}\t{};{},{};{};{};{};{};{};{};{};{}\t{text}",
            c.sign,
            c.shape[0],
            c.shape[1],
            flat(&c.points),
            flat(&c.strengths),
            flat(&c.s_dev),
            flat(&c.p_dev),
            eps.hex(),
            c.out,
            c.var,
            c.scratch
        )?;
    }
    Ok(())
}

struct Case3U {
    d: usize,
    sign: u8,
    points: Vec<f64>,
    strengths: Vec<f64>,
    aims: Vec<f64>,
    s_dev: Vec<f64>,
    p_dev: Vec<f64>,
    eps64: f64,
    eps32: f32,
    out: usize,
    var: usize,
    scratch: usize,
}

fn case3u(
    header: (usize, u8),
    inputs: (&[f64], &[f64], &[f64]),
    devs: (&[f64], &[f64]),
    sizes: (usize, usize, usize),
) -> Case3U {
    Case3U {
        d: header.0,
        sign: header.1,
        points: inputs.0.to_vec(),
        strengths: inputs.1.to_vec(),
        aims: inputs.2.to_vec(),
        s_dev: devs.0.to_vec(),
        p_dev: devs.1.to_vec(),
        eps64: 1e-9,
        eps32: 1e-4,
        out: sizes.0,
        var: sizes.1,
        scratch: sizes.2,
    }
}

fn targets_u_normal() -> Vec<Case3U> {
    let fast = large(1, 1);
    vec![
        case3u(
            (1, 1),
            (&[0.5, -0.25], &[2.0, -0.5, 0.5, 1.0], &[0.0, 0.3]),
            (&[0.1, 0.2, 0.05, 0.15], &[0.01, 0.02]),
            (2, 2, 500),
        ),
        case3u(
            (2, 0),
            (
                &[0.3, -0.4, -0.8, 0.1],
                &[0.8, -0.2, -0.3, 0.6],
                &[0.7, -1.2],
            ),
            (&[0.05, 0.1], &[0.001, 0.002]),
            (1, 1, 5000),
        ),
        case3u(
            (3, 1),
            (&[0.1, 0.2, 0.3], &[1.0, -1.0], &[0.5, 0.25, 0.125]),
            (&[0.1, 0.2], &[0.01, 0.02, 0.03]),
            (1, 1, 300_000),
        ),
        case3u(
            (1, 1),
            (&[0.5], &[2.0, 0.0], &[0.3]),
            (&[0.0, 0.0], &[0.0]),
            (1, 1, 300),
        ),
        case3u((1, 1), (&[], &[], &[0.0]), (&[], &[]), (1, 1, 300)),
        Case3U {
            d: 1,
            sign: 1,
            points: fast.points,
            strengths: fast.strengths,
            aims: fast.aims,
            s_dev: vec![0.1, 0.05],
            p_dev: vec![0.001],
            eps64: 1e-4,
            eps32: 1e-4,
            out: 65,
            var: 65,
            scratch: 1000,
        },
    ]
}

fn targets_u_errors_a() -> Vec<Case3U> {
    let dev = (&[0.1, 0.1][..], &[0.0][..]);
    let mut bad_eps = case3u(
        (1, 1),
        (&[0.5], &[1.0, 0.0], &[0.3]),
        (&[0.1, 0.2], &[0.0]),
        (1, 1, 300),
    );
    bad_eps.eps64 = 0.5;
    bad_eps.eps32 = 0.5;
    vec![
        case3u((1, 1), (&[0.5, 1.0], &[1.0, 0.0], &[0.0]), dev, (1, 1, 300)),
        case3u((1, 1), (&[0.5], &[1.0, 0.0], &[0.0]), dev, (2, 2, 300)),
        case3u((1, 1), (&[f64::NAN], &[1.0, 0.0], &[0.0]), dev, (1, 1, 300)),
        case3u(
            (4, 1),
            (&[0.0; 4], &[1.0, 0.0], &[0.0; 4]),
            (&[0.1, 0.1], &[0.0; 4]),
            (1, 1, 300),
        ),
        bad_eps,
        case3u((1, 1), (&[0.5], &[1.0, 0.0], &[0.0]), dev, (1, 1, 1)),
    ]
}

fn targets_u_errors_b() -> Vec<Case3U> {
    let base = (&[0.5][..], &[1.0, 0.0][..], &[0.0][..]);
    let big = f64::MAX;
    vec![
        case3u((1, 1), base, (&[], &[0.0]), (1, 1, 300)),
        case3u((1, 1), base, (&[0.1, 0.1], &[]), (1, 1, 300)),
        case3u((1, 1), base, (&[-0.1, 0.0], &[0.0]), (1, 1, 300)),
        case3u((1, 1), base, (&[0.1, f64::NAN], &[0.0]), (1, 1, 300)),
        case3u((1, 1), base, (&[0.1, 0.1], &[-0.1]), (1, 1, 300)),
        case3u((1, 1), base, (&[0.1, 0.1], &[0.0]), (1, 0, 300)),
        case3u((1, 1), base, (&[big, 0.0], &[0.0]), (1, 1, 300)),
    ]
}

fn targets_u_inputs() -> Vec<Case3U> {
    let mut cases = targets_u_normal();
    cases.extend(targets_u_errors_a());
    cases.extend(targets_u_errors_b());
    cases
}

fn targets_u_text<T: Bits, const D: usize>(c: &Case3U, single: bool) -> String {
    let points = split::<T, D>(&c.points);
    let targets = split::<T, D>(&c.aims);
    let p_dev = split::<T, D>(&c.p_dev);
    let cx = |v: &[f64]| -> Vec<Complex<T>> {
        v.chunks(2)
            .map(|p| {
                Complex::new(
                    make::<T>(p.first().copied().unwrap_or(0.0)),
                    make::<T>(p.get(1).copied().unwrap_or(0.0)),
                )
            })
            .collect()
    };
    let strengths = cx(&c.strengths);
    let s_dev = cx(&c.s_dev);
    let eps = if single {
        T::from_f64(f64::from(c.eps32))
    } else {
        make::<T>(c.eps64)
    };
    let sign = if c.sign == 0 { Sign::Minus } else { Sign::Plus };
    let mut out = vec![Complex::<T>::ZERO; c.out];
    let mut var = vec![ComplexVariance::<T>::ZERO; c.var];
    let mut work = vec![Complex::<T>::ZERO; c.scratch];
    let sd = GridStdDev {
        strengths: &s_dev,
        points: &p_dev,
    };
    match nufft3_u(
        &points,
        &strengths,
        &targets,
        sd,
        sign,
        eps,
        (&mut out, &mut var),
        &mut work,
    ) {
        Ok(()) => format!("{};{}", pairs(&out), triples(&var)),
        Err(e) => e.to_string(),
    }
}

fn targets_u_rows<T: Bits>(out: &mut impl Write, suffix: &str, single: bool) -> io::Result<()> {
    let flat = |v: &[f64]| list(&v.iter().map(|&x| make::<T>(x)).collect::<Vec<T>>());
    for (id, c) in targets_u_inputs().iter().enumerate() {
        let eps = if single {
            T::from_f64(f64::from(c.eps32))
        } else {
            make::<T>(c.eps64)
        };
        let text = match c.d {
            1 => targets_u_text::<T, 1>(c, single),
            2 => targets_u_text::<T, 2>(c, single),
            3 => targets_u_text::<T, 3>(c, single),
            _ => targets_u_text::<T, 4>(c, single),
        };
        writeln!(
            out,
            "nufft3_u{suffix}\t{id}\t{};{};{};{};{};{};{};{};{};{};{}\t{text}",
            c.d,
            c.sign,
            flat(&c.points),
            flat(&c.strengths),
            flat(&c.aims),
            flat(&c.s_dev),
            flat(&c.p_dev),
            eps.hex(),
            c.out,
            c.var,
            c.scratch
        )?;
    }
    Ok(())
}

/// Exact test sequence shared with the Blood checker: ((i * 7) mod 11 - 5) / 8.
fn g2_seq(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| (f64::from(u32::try_from(i * 7 % 11).unwrap_or(0)) - 5.0) / 8.0)
        .collect()
}

/// Exact non-negative deviations shared with the Blood checker: (i mod 5) / 32.
fn g2_dev(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| f64::from(u32::try_from(i % 5).unwrap_or(0)) / 32.0)
        .collect()
}

fn grid2_inputs() -> Vec<Grid1Case> {
    let big = f64::MAX;
    let pts3 = [0.3, -0.2, 1.1, 2.5, -3.0, 0.7];
    let one = [0.2, -0.3];
    let mk = |sign, shape, points: &[f64], modes: &[f64], eps: (f64, f32), sizes| {
        grid1_case(sign, shape, points, modes, eps, sizes)
    };
    let e = (1e-9, 1e-5);
    vec![
        mk(1, [3, 4], &pts3, &g2_seq(24), e, (3, 2200)),
        mk(0, [3, 4], &pts3, &g2_seq(24), e, (3, 2200)),
        mk(1, [1, 1], &one, &[2.0, -1.0], e, (1, 2200)),
        mk(0, [1, 1], &[], &[1.0, 0.0], e, (0, 2200)),
        mk(1, [2, 3], &pts3[..4], &g2_seq(12), (1e-12, 1e-5), (2, 5000)),
        mk(1, [0, 1], &one, &[2.0, 0.0], e, (1, 2200)),
        mk(1, [1, 1], &one, &[], e, (1, 2200)),
        mk(1, [1, 1], &one, &[2.0, 0.0], e, (0, 2200)),
        mk(1, [1, 1], &[f64::NAN, 0.1], &[2.0, 0.0], e, (1, 2200)),
        mk(1, [1, 1], &one, &[f64::INFINITY, 0.0], e, (1, 2200)),
        mk(1, [1, 1], &one, &[2.0, 0.0], (1e-15, 1e-7), (1, 2200)),
        mk(1, [1, 1], &one, &[2.0, 0.0], e, (1, 0)),
        mk(1, [1, 1], &[big, -big], &[2.0, 0.0], e, (1, 2200)),
        mk(1, [1, 1], &[0.0, 0.0], &[big, 0.0], e, (1, 2200)),
    ]
}

fn grid2_rows<T: Bits>(out: &mut impl Write, suffix: &str, single: bool) -> io::Result<()> {
    let flat = |v: &[f64]| list(&v.iter().map(|&x| make::<T>(x)).collect::<Vec<T>>());
    for (id, c) in grid2_inputs().iter().enumerate() {
        let eps = if single {
            T::from_f64(f64::from(c.eps32))
        } else {
            make::<T>(c.eps64)
        };
        let points = split::<T, 2>(&c.points);
        let modes = cx_list::<T>(&c.strengths);
        let sign = if c.sign == 0 { Sign::Minus } else { Sign::Plus };
        let mut buf = vec![Complex::<T>::ZERO; c.out];
        let mut work = vec![Complex::<T>::ZERO; c.scratch];
        let text = match nufft2_2d(&points, &modes, c.shape, sign, eps, &mut buf, &mut work) {
            Ok(()) => pairs(&buf),
            Err(e) => e.to_string(),
        };
        writeln!(
            out,
            "nufft2_2d{suffix}\t{id}\t{};{},{};{};{};{};{};{}\t{text}",
            c.sign,
            c.shape[0],
            c.shape[1],
            flat(&c.points),
            flat(&c.strengths),
            eps.hex(),
            c.out,
            c.scratch
        )?;
    }
    Ok(())
}

fn cx_list<T: Bits>(v: &[f64]) -> Vec<Complex<T>> {
    v.chunks(2)
        .map(|p| {
            Complex::new(
                make::<T>(p.first().copied().unwrap_or(0.0)),
                make::<T>(p.get(1).copied().unwrap_or(0.0)),
            )
        })
        .collect()
}

fn grid2u_inputs() -> Vec<Grid1UCase> {
    let big = f64::MAX;
    let pts3 = [0.3, -0.2, 1.1, 2.5, -3.0, 0.7];
    let one = (&[0.2, -0.3][..], &[2.0, -1.0][..]);
    let z = (&[0.0, 0.0][..], &[0.0, 0.0][..]);
    let mut bad_eps = grid1u_case(1, [1, 1], one, z, (1, 1, 2200));
    bad_eps.eps64 = 1e-15;
    bad_eps.eps32 = 1e-7;
    let seq = g2_seq(24);
    let dev = g2_dev(24);
    vec![
        grid1u_case(
            1,
            [3, 4],
            (&pts3, &seq),
            (&dev, &[0.001, 0.002, 0.002, 0.003, 0.003, 0.004]),
            (3, 3, 2200),
        ),
        grid1u_case(
            0,
            [3, 4],
            (&pts3, &seq),
            (&[0.05, 0.1], &[0.0001, 0.0002]),
            (3, 3, 2200),
        ),
        grid1u_case(1, [1, 1], one, z, (1, 1, 2200)),
        grid1u_case(
            0,
            [1, 1],
            (&[], &[1.0, 0.0]),
            (&[0.1, 0.1], &[]),
            (0, 0, 2200),
        ),
        grid1u_case(1, [0, 1], one, z, (1, 1, 2200)),
        grid1u_case(1, [1, 1], (&[0.2, -0.3], &[]), z, (1, 1, 2200)),
        grid1u_case(1, [1, 1], one, z, (0, 0, 2200)),
        grid1u_case(1, [1, 1], (&[f64::NAN, 0.1], &[2.0, 0.0]), z, (1, 1, 2200)),
        bad_eps,
        grid1u_case(1, [1, 1], one, z, (1, 1, 0)),
        grid1u_case(1, [1, 1], one, (&[], &[0.0, 0.0]), (1, 1, 2200)),
        grid1u_case(1, [1, 1], one, (&[0.1, 0.1], &[]), (1, 1, 2200)),
        grid1u_case(1, [1, 1], one, (&[-0.1, 0.0], &[0.0, 0.0]), (1, 1, 2200)),
        grid1u_case(
            1,
            [1, 1],
            one,
            (&[0.0, f64::NAN], &[0.0, 0.0]),
            (1, 1, 2200),
        ),
        grid1u_case(1, [1, 1], one, (&[0.0, 0.0], &[0.0, -0.1]), (1, 1, 2200)),
        grid1u_case(1, [1, 1], one, z, (1, 0, 2200)),
        grid1u_case(1, [1, 1], one, (&[big, 0.0], &[0.0, 0.0]), (1, 1, 2200)),
    ]
}

fn grid2u_rows<T: Bits>(out: &mut impl Write, suffix: &str, single: bool) -> io::Result<()> {
    let flat = |v: &[f64]| list(&v.iter().map(|&x| make::<T>(x)).collect::<Vec<T>>());
    for (id, c) in grid2u_inputs().iter().enumerate() {
        let eps = if single {
            T::from_f64(f64::from(c.eps32))
        } else {
            make::<T>(c.eps64)
        };
        let points = split::<T, 2>(&c.points);
        let modes = cx_list::<T>(&c.strengths);
        let s_dev = cx_list::<T>(&c.s_dev);
        let p_dev = split::<T, 2>(&c.p_dev);
        let sign = if c.sign == 0 { Sign::Minus } else { Sign::Plus };
        let mut buf = vec![Complex::<T>::ZERO; c.out];
        let mut var = vec![ComplexVariance::<T>::ZERO; c.var];
        let mut work = vec![Complex::<T>::ZERO; c.scratch];
        let sd = GridStdDev {
            strengths: &s_dev,
            points: &p_dev,
        };
        let text = match nufft2_2d_u(
            &points,
            &modes,
            c.shape,
            sd,
            sign,
            eps,
            (&mut buf, &mut var),
            &mut work,
        ) {
            Ok(()) => format!("{};{}", pairs(&buf), triples(&var)),
            Err(e) => e.to_string(),
        };
        writeln!(
            out,
            "nufft2_2d_u{suffix}\t{id}\t{};{},{};{};{};{};{};{};{};{};{}\t{text}",
            c.sign,
            c.shape[0],
            c.shape[1],
            flat(&c.points),
            flat(&c.strengths),
            flat(&c.s_dev),
            flat(&c.p_dev),
            eps.hex(),
            c.out,
            c.var,
            c.scratch
        )?;
    }
    Ok(())
}

struct Grid3Case {
    sign: u8,
    shape: [usize; 3],
    points: Vec<f64>,
    strengths: Vec<f64>,
    out: usize,
    scratch: usize,
}

/// Cases for `nufft1_3d` (strengths) and `nufft2_3d` (modes, one per cell).
fn grid3_inputs(two: bool) -> Vec<Grid3Case> {
    let big = f64::MAX;
    let mk = |sign, shape, points: &[f64], strengths: &[f64], out, scratch| Grid3Case {
        sign,
        shape,
        points: points.to_vec(),
        strengths: strengths.to_vec(),
        out,
        scratch,
    };
    let pts3 = [0.3, -0.2, 1.1, 2.5, -3.0, 0.7, -1.4, 0.9, 2.2];
    let one = [0.2, -0.3, 0.1];
    let big_s = 300_000;
    let main_n = if two { 12 } else { 6 };
    let empty_vals: &[f64] = if two { &[1.0, 0.0] } else { &[] };
    vec![
        mk(1, [2, 1, 3], &pts3, &g2_seq(main_n), 6, big_s),
        mk(0, [2, 1, 3], &pts3, &g2_seq(main_n), 6, big_s),
        mk(1, [1, 1, 1], &one, &[2.0, -1.0], 1, big_s),
        mk(0, [1, 1, 1], &[], empty_vals, usize::from(!two), big_s),
        mk(1, [0, 1, 1], &one, &[2.0, 0.0], 1, big_s),
        mk(1, [1, 1, 1], &one, &[], 1, big_s),
        mk(1, [1, 1, 1], &one, &[2.0, 0.0], 0, big_s),
        mk(1, [1, 1, 1], &[f64::NAN, 0.1, 0.2], &[2.0, 0.0], 1, big_s),
        mk(1, [1, 1, 1], &one, &[f64::INFINITY, 0.0], 1, big_s),
        mk(1, [1, 1, 1], &one, &[2.0, 0.0], 1, 0),
        mk(1, [1, 1, 1], &[big, -big, big], &[2.0, 0.0], 1, big_s),
        mk(1, [1, 1, 1], &[0.0; 6], &[big, 0.0, big, 0.0], 1, big_s),
    ]
}

fn grid3_rows<T: Bits>(
    out: &mut impl Write,
    suffix: &str,
    single: bool,
    two: bool,
) -> io::Result<()> {
    let name = if two { "nufft2_3d" } else { "nufft1_3d" };
    let flat = |v: &[f64]| list(&v.iter().map(|&x| make::<T>(x)).collect::<Vec<T>>());
    let eps_f64 = if single { 1e-5 } else { 1e-6 };
    for (id, c) in grid3_inputs(two).iter().enumerate() {
        let eps = make::<T>(eps_f64);
        let points = split::<T, 3>(&c.points);
        let strengths = cx_list::<T>(&c.strengths);
        let sign = if c.sign == 0 { Sign::Minus } else { Sign::Plus };
        let mut buf = vec![Complex::<T>::ZERO; c.out];
        let mut work = vec![Complex::<T>::ZERO; c.scratch];
        let run = if two { nufft2_3d } else { nufft1_3d };
        let text = match run(&points, &strengths, c.shape, sign, eps, &mut buf, &mut work) {
            Ok(()) => pairs(&buf),
            Err(e) => e.to_string(),
        };
        writeln!(
            out,
            "{name}{suffix}\t{id}\t{};{},{},{};{};{};{};{};{}\t{text}",
            c.sign,
            c.shape[0],
            c.shape[1],
            c.shape[2],
            flat(&c.points),
            flat(&c.strengths),
            eps.hex(),
            c.out,
            c.scratch
        )?;
    }
    Ok(())
}

struct Grid3UCase {
    sign: u8,
    shape: [usize; 3],
    points: Vec<f64>,
    strengths: Vec<f64>,
    s_dev: Vec<f64>,
    p_dev: Vec<f64>,
    eps64: f64,
    eps32: f32,
    sizes: (usize, usize, usize),
}

/// Cases for `nufft1_3d_u` (strengths) and `nufft2_3d_u` (modes, one per cell).
fn grid3u_inputs(two: bool) -> Vec<Grid3UCase> {
    let mk = |sign, shape, inputs: (&[f64], &[f64]), devs: (&[f64], &[f64]), sizes| Grid3UCase {
        sign,
        shape,
        points: inputs.0.to_vec(),
        strengths: inputs.1.to_vec(),
        s_dev: devs.0.to_vec(),
        p_dev: devs.1.to_vec(),
        eps64: 1e-6,
        eps32: 1e-5,
        sizes,
    };
    let big = f64::MAX;
    let s = 300_000;
    let pts3 = [0.3, -0.2, 1.1, 2.5, -3.0, 0.7, -1.4, 0.9, 2.2];
    let one = (&[0.2, -0.3, 0.1][..], &[2.0, -1.0][..]);
    let z = (&[0.0, 0.0][..], &[0.0, 0.0, 0.0][..]);
    let n = if two { 12 } else { 6 };
    let seq = g2_seq(n);
    let dev = g2_dev(n / 2);
    let pdev = g2_dev(9);
    let mut bad_eps = mk(1, [1, 1, 1], one, z, (1, 1, s));
    bad_eps.eps64 = 1e-15;
    bad_eps.eps32 = 1e-7;
    vec![
        mk(1, [2, 1, 3], (&pts3, &seq), (&dev, &pdev), (3, 3, s)),
        mk(0, [2, 1, 3], (&pts3, &seq), (&dev, &pdev), (3, 3, s)),
        mk(1, [1, 1, 1], one, z, (1, 1, s)),
        mk(0, [0, 1, 1], one, z, (1, 1, s)),
        mk(1, [1, 1, 1], (&[0.2, -0.3, 0.1], &[]), z, (1, 1, s)),
        mk(1, [1, 1, 1], one, z, (0, 0, s)),
        mk(
            1,
            [1, 1, 1],
            (&[f64::NAN, 0.1, 0.2], &[2.0, 0.0]),
            z,
            (1, 1, s),
        ),
        bad_eps,
        mk(1, [1, 1, 1], one, z, (1, 1, 0)),
        mk(1, [1, 1, 1], one, (&[], &[0.0, 0.0, 0.0]), (1, 1, s)),
        mk(1, [1, 1, 1], one, (&[0.1, 0.1], &[]), (1, 1, s)),
        mk(1, [1, 1, 1], one, (&[-0.1, 0.0], &[0.0; 3]), (1, 1, s)),
        mk(
            1,
            [1, 1, 1],
            one,
            (&[0.0; 2], &[0.0, f64::NAN, 0.0]),
            (1, 1, s),
        ),
        mk(1, [1, 1, 1], one, z, (1, 0, s)),
        mk(1, [1, 1, 1], one, (&[big, 0.0], &[0.0; 3]), (1, 1, s)),
    ]
}

fn grid3u_rows<T: Bits>(
    out: &mut impl Write,
    suffix: &str,
    single: bool,
    two: bool,
) -> io::Result<()> {
    let name = if two { "nufft2_3d_u" } else { "nufft1_3d_u" };
    let flat = |v: &[f64]| list(&v.iter().map(|&x| make::<T>(x)).collect::<Vec<T>>());
    for (id, c) in grid3u_inputs(two).iter().enumerate() {
        let eps = if single {
            T::from_f64(f64::from(c.eps32))
        } else {
            make::<T>(c.eps64)
        };
        let points = split::<T, 3>(&c.points);
        let values = cx_list::<T>(&c.strengths);
        let s_dev = cx_list::<T>(&c.s_dev);
        let p_dev = split::<T, 3>(&c.p_dev);
        let sign = if c.sign == 0 { Sign::Minus } else { Sign::Plus };
        let mut buf = vec![Complex::<T>::ZERO; c.sizes.0];
        let mut var = vec![ComplexVariance::<T>::ZERO; c.sizes.1];
        let mut work = vec![Complex::<T>::ZERO; c.sizes.2];
        let sd = GridStdDev {
            strengths: &s_dev,
            points: &p_dev,
        };
        let run = if two { nufft2_3d_u } else { nufft1_3d_u };
        let text = match run(
            &points,
            &values,
            c.shape,
            sd,
            sign,
            eps,
            (&mut buf, &mut var),
            &mut work,
        ) {
            Ok(()) => format!("{};{}", pairs(&buf), triples(&var)),
            Err(e) => e.to_string(),
        };
        writeln!(
            out,
            "{name}{suffix}\t{id}\t{};{},{},{};{};{};{};{};{};{};{};{}\t{text}",
            c.sign,
            c.shape[0],
            c.shape[1],
            c.shape[2],
            flat(&c.points),
            flat(&c.strengths),
            flat(&c.s_dev),
            flat(&c.p_dev),
            eps.hex(),
            c.sizes.0,
            c.sizes.1,
            c.sizes.2
        )?;
    }
    Ok(())
}

/// Rows for grid declarations four to six.
fn middle_grid_rows(out: &mut impl Write) -> io::Result<()> {
    grid2_rows::<f64>(out, "", false)?;
    grid2_rows::<f32>(out, "_f32", true)?;
    grid2u_rows::<f64>(out, "", false)?;
    grid2u_rows::<f32>(out, "_f32", true)?;
    grid3_rows::<f64>(out, "", false, false)?;
    grid3_rows::<f32>(out, "_f32", true, false)?;
    last_grid_rows(out)
}

/// Rows for grid declarations seven to nine.
fn last_grid_rows(out: &mut impl Write) -> io::Result<()> {
    grid3u_rows::<f64>(out, "", false, false)?;
    grid3u_rows::<f32>(out, "_f32", true, false)?;
    grid3_rows::<f64>(out, "", false, true)?;
    grid3_rows::<f32>(out, "_f32", true, true)?;
    grid3u_rows::<f64>(out, "", false, true)?;
    grid3u_rows::<f32>(out, "_f32", true, true)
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
    grid1_rows::<f64>(&mut out, "", false)?;
    grid1_rows::<f32>(&mut out, "_f32", true)?;
    grid1u_rows::<f64>(&mut out, "", false)?;
    grid1u_rows::<f32>(&mut out, "_f32", true)?;
    middle_grid_rows(&mut out)?;
    plan_cases(&mut out)?;
    nudft_rows(&mut out)?;
    targets_rows::<f64>(&mut out, "")?;
    targets_rows::<f32>(&mut out, "_f32")?;
    targets_u_rows::<f64>(&mut out, "", false)?;
    targets_u_rows::<f32>(&mut out, "_f32", true)?;
    out.flush()?;
    Ok(())
}
