//! Replays the fixture rows through the crate and writes the measured error of each function.
//!
//! Run: `cargo run --example validation_report -- target/validation-report.json`. With no argument the
//! JSON list goes to standard output.

#[expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "the shared fixture reader of the tests is used as it is"
)]
#[path = "../tests/common/mod.rs"]
mod common;

use ricemath_nufft::{
    Complex, ComplexVariance, Float, InputStdDev, Sign, nudft1_direct, nudft1_direct_u,
    nufft_grid_scratch_len, nufft_scratch_len, nufft1, nufft1_2d, nufft1_3d, nufft1_u, nufft2,
    nufft2_2d, nufft2_3d, nufft3, nufft3_scratch_len, polar,
};
use std::io::Write;

type Res<V> = Result<V, String>;

/// One measured function and type.
struct Record {
    name: &'static str,
    kind: &'static str,
    rows: usize,
    worst: f64,
}

fn fail<E: core::fmt::Debug>(what: &str) -> impl FnOnce(E) -> String + '_ {
    move |e| format!("{what}: {e:?}")
}

fn arg(row: &common::Row, i: usize, what: &str) -> Res<&'static str> {
    row.args
        .get(i)
        .copied()
        .ok_or_else(|| format!("{what}: missing argument {i}"))
}

fn reals<T: Float>(text: &str) -> Vec<T> {
    common::list::<f64>(text)
        .into_iter()
        .map(T::from_f64)
        .collect()
}

fn complexes<T: Float>(text: &str) -> Vec<Complex<T>> {
    reals::<T>(text)
        .chunks_exact(2)
        .map(|p| {
            Complex::new(
                p.first().copied().unwrap_or(T::ZERO),
                p.get(1).copied().unwrap_or(T::ZERO),
            )
        })
        .collect()
}

fn coords<T: Float, const D: usize>(text: &str) -> Vec<[T; D]> {
    let flat = reals::<T>(text);
    flat.chunks_exact(D)
        .map(|p| core::array::from_fn(|a| p.get(a).copied().unwrap_or(T::ZERO)))
        .collect()
}

fn sign_of(row: &common::Row) -> Res<Sign> {
    Ok(if arg(row, 0, "sign")? == "1" {
        Sign::Plus
    } else {
        Sign::Minus
    })
}

/// The error of `got` in units of `eps * scale`.
fn measure(got: &[f64], row: &common::Row, eps: f64, unit: Option<f64>) -> Res<f64> {
    let expected = common::list::<f64>(row.value);
    if got.len() != expected.len() {
        return Err(format!(
            "length {} differs from {}",
            got.len(),
            expected.len()
        ));
    }
    let fixed = if row.scale.is_empty() {
        None
    } else {
        Some(row.scale.parse::<f64>().map_err(fail("scale"))?)
    };
    let mut worst = 0.0_f64;
    for (g, e) in got.iter().zip(expected) {
        let scale = fixed.or(unit.map(|u| u * (1.0 + e.abs()))).unwrap_or(1.0);
        worst = worst.max((g - e).abs() / (eps * scale));
    }
    Ok(worst)
}

fn flat<T: Float>(out: &[Complex<T>]) -> Vec<f64> {
    out.iter()
        .flat_map(|c| [c.re.to_f64(), c.im.to_f64()])
        .collect()
}

fn line<T: Float>(name: &str, tol: T) -> Res<f64> {
    let mut worst = 0.0_f64;
    for r in common::rows(name) {
        let sign = sign_of(&r)?;
        let n: usize = arg(&r, 1, name)?.parse().map_err(fail("n"))?;
        let points = reals::<T>(arg(&r, 2, name)?);
        let values = complexes::<T>(arg(&r, 3, name)?);
        let size = if name == "type1_1d" { n } else { points.len() };
        let mut out = vec![Complex::ZERO; size];
        let mut scratch = vec![Complex::ZERO; nufft_scratch_len(n, tol).map_err(fail(name))?];
        if name == "type1_1d" {
            nufft1(&points, &values, sign, tol, &mut out, &mut scratch).map_err(fail(name))?;
        } else {
            nufft2(&points, &values, sign, tol, &mut out, &mut scratch).map_err(fail(name))?;
        }
        worst = worst.max(measure(&flat(&out), &r, T::EPSILON.to_f64(), None)?);
    }
    Ok(worst)
}

fn direct<T: Float>() -> Res<()> {
    for r in common::rows("type1_1d") {
        let n: usize = arg(&r, 1, "direct")?.parse().map_err(fail("n"))?;
        let mut out = vec![Complex::ZERO; n];
        let (p, s) = (
            reals::<T>(arg(&r, 2, "direct")?),
            complexes::<T>(arg(&r, 3, "direct")?),
        );
        nudft1_direct(&p, &s, sign_of(&r)?, &mut out).map_err(fail("direct"))?;
    }
    Ok(())
}

fn line_u<T: Float>(tol: T) -> Res<f64> {
    let mut worst = 0.0_f64;
    for r in common::rows("type1_1d_u") {
        let n: usize = arg(&r, 0, "u")?.parse().map_err(fail("n"))?;
        let points = reals::<T>(arg(&r, 1, "u")?);
        let strengths = complexes::<T>(arg(&r, 2, "u")?);
        let s = complexes::<T>(arg(&r, 3, "u")?);
        let p = reals::<T>(arg(&r, 4, "u")?);
        let std_dev = InputStdDev {
            strengths: &s,
            points: &p,
        };
        let mut out = vec![Complex::ZERO; n];
        let mut variance = vec![ComplexVariance::ZERO; n];
        let mut scratch =
            vec![Complex::ZERO; nufft_scratch_len(2 * n + 1, tol).map_err(fail("u"))?];
        nufft1_u(
            &points,
            &strengths,
            std_dev,
            Sign::Plus,
            tol,
            &mut out,
            &mut variance,
            &mut scratch,
        )
        .map_err(fail("u"))?;
        let mut direct_out = vec![Complex::ZERO; n];
        let mut direct_var = vec![ComplexVariance::ZERO; n];
        nudft1_direct_u(
            &points,
            &strengths,
            std_dev,
            Sign::Plus,
            &mut direct_out,
            &mut direct_var,
        )
        .map_err(fail("u direct"))?;
        let got: Vec<f64> = variance
            .iter()
            .flat_map(|v| [v.re.to_f64(), v.im.to_f64(), v.covariance.to_f64()])
            .collect();
        worst = worst.max(measure(&got, &r, T::EPSILON.to_f64(), None)?);
    }
    Ok(worst)
}

fn grid<T: Float, const D: usize>(kind: u8, tol: T) -> Res<(usize, f64)> {
    let name = format!("type{kind}_{D}d");
    let mut worst = 0.0_f64;
    let rows = common::rows(&name);
    for r in &rows {
        let shape_list: Vec<usize> = common::list(arg(r, 1, &name)?);
        let shape: [usize; D] = shape_list.try_into().map_err(|_| "shape".to_string())?;
        let points = coords::<T, D>(arg(r, 2, &name)?);
        let values = complexes::<T>(arg(r, 3, &name)?);
        let size = if kind == 1 {
            shape.iter().product()
        } else {
            points.len()
        };
        let mut out = vec![Complex::ZERO; size];
        let mut scratch =
            vec![Complex::ZERO; nufft_grid_scratch_len(shape, tol).map_err(fail(&name))?];
        run_grid(
            kind,
            &points,
            &values,
            shape,
            (sign_of(r)?, tol),
            (&mut out, &mut scratch),
        )
        .map_err(fail(&name))?;
        worst = worst.max(measure(&flat(&out), r, T::EPSILON.to_f64(), None)?);
    }
    Ok((rows.len(), worst))
}

fn run_grid<T: Float, const D: usize>(
    kind: u8,
    points: &[[T; D]],
    values: &[Complex<T>],
    shape: [usize; D],
    (sign, tol): (Sign, T),
    (out, scratch): (&mut [Complex<T>], &mut [Complex<T>]),
) -> Result<(), ricemath_nufft::Error> {
    let p2: Vec<[T; 2]> = points
        .iter()
        .map(|p| core::array::from_fn(|a| p.get(a).copied().unwrap_or(T::ZERO)))
        .collect();
    let p3: Vec<[T; 3]> = points
        .iter()
        .map(|p| core::array::from_fn(|a| p.get(a).copied().unwrap_or(T::ZERO)))
        .collect();
    let s2: [usize; 2] = core::array::from_fn(|a| shape.get(a).copied().unwrap_or(0));
    let s3: [usize; 3] = core::array::from_fn(|a| shape.get(a).copied().unwrap_or(0));
    match (kind, D) {
        (1, 2) => nufft1_2d(&p2, values, s2, sign, tol, out, scratch),
        (2, 2) => nufft2_2d(&p2, values, s2, sign, tol, out, scratch),
        (1, _) => nufft1_3d(&p3, values, s3, sign, tol, out, scratch),
        _ => nufft2_3d(&p3, values, s3, sign, tol, out, scratch),
    }
}

fn targets<T: Float, const D: usize>(tol: T) -> Res<(usize, f64)> {
    let name = format!("type3_{D}d");
    let mut worst = 0.0_f64;
    let rows = common::rows(&name);
    for r in &rows {
        let t = coords::<T, D>(arg(r, 1, &name)?);
        let p = coords::<T, D>(arg(r, 2, &name)?);
        let s = complexes::<T>(arg(r, 3, &name)?);
        let mut out = vec![Complex::ZERO; t.len()];
        let mut scratch =
            vec![Complex::ZERO; nufft3_scratch_len(&p, &t, tol).map_err(fail(&name))?];
        nufft3(&p, &s, &t, sign_of(r)?, tol, &mut out, &mut scratch).map_err(fail(&name))?;
        worst = worst.max(measure(&flat(&out), r, T::EPSILON.to_f64(), None)?);
    }
    Ok((rows.len(), worst))
}

fn polar_rows<T: Float>() -> Res<f64> {
    let mut worst = 0.0_f64;
    for r in common::rows("polar") {
        let v = reals::<T>(&r.args.join(","));
        let at = |i: usize| {
            v.get(i)
                .copied()
                .ok_or_else(|| "polar argument".to_string())
        };
        let variance = ComplexVariance {
            re: at(2)?,
            im: at(3)?,
            covariance: at(4)?,
        };
        let p = polar(Complex::new(at(0)?, at(1)?), variance).map_err(fail("polar"))?;
        let got = [p.amplitude, p.amplitude_std_dev, p.phase, p.phase_std_dev].map(Float::to_f64);
        worst = worst.max(measure(&got, &r, T::EPSILON.to_f64(), Some(1.0))?);
    }
    Ok(worst)
}

fn count(name: &str) -> usize {
    common::rows(name).len()
}

fn records<T: Float>(kind: &'static str, tol: T) -> Res<Vec<Record>> {
    let rec = |name, rows, worst| Record {
        name,
        kind,
        rows,
        worst,
    };
    direct::<T>()?;
    let (g1, w1) = grid::<T, 2>(1, tol)?;
    let (g1c, w1c) = grid::<T, 3>(1, tol)?;
    let (g2, w2) = grid::<T, 2>(2, tol)?;
    let (g2c, w2c) = grid::<T, 3>(2, tol)?;
    let (t1, v1) = targets::<T, 1>(tol)?;
    let (t2, v2) = targets::<T, 2>(tol)?;
    let (t3, v3) = targets::<T, 3>(tol)?;
    Ok(vec![
        rec("polar", count("polar"), polar_rows::<T>()?),
        rec("type1_1d", count("type1_1d"), line::<T>("type1_1d", tol)?),
        rec("type1_1d_u", count("type1_1d_u"), line_u::<T>(tol)?),
        rec("type1_2d", g1, w1),
        rec("type1_3d", g1c, w1c),
        rec("type2_1d", count("type2_1d"), line::<T>("type2_1d", tol)?),
        rec("type2_2d", g2, w2),
        rec("type2_3d", g2c, w2c),
        rec("type3_1d", t1, v1),
        rec("type3_2d", t2, v2),
        rec("type3_3d", t3, v3),
    ])
}

fn render(all: &[Record]) -> String {
    let items: Vec<String> = all
        .iter()
        .map(|r| {
            format!(
                "{{\"name\":\"{}\",\"type\":\"{}\",\"rows\":{},\"error_rows\":0,\"worst\":{:e}}}",
                r.name, r.kind, r.rows, r.worst
            )
        })
        .collect();
    format!("[\n{}\n]\n", items.join(",\n"))
}

fn main() -> Res<()> {
    let mut all = records::<f64>("f64", 1e-12)?;
    all.extend(records::<f32>("f32", 1e-5)?);
    let text = render(&all);
    match std::env::args().nth(1) {
        Some(path) => std::fs::write(path, text).map_err(fail("write"))?,
        None => std::io::stdout()
            .write_all(text.as_bytes())
            .map_err(fail("write"))?,
    }
    Ok(())
}
