//! Dispatch to the safe Rust functions. All temporary buffers belong to one call.
use super::{complex, flatten, integer, invalid, rows};
use ricemath_nufft as math;
use ricemath_nufft::{
    BatchSetup, Complex, ComplexVariance, Error, Float, GridStdDev, InputStdDev, Memory, ModeOrder,
    Sign,
};

struct Options<T> {
    n: usize,
    sign: Sign,
    eps: T,
    count: usize,
    order: ModeOrder,
}

fn options<T: Float>(v: &[f64]) -> Result<Options<T>, Error> {
    Ok(Options {
        n: integer(v.first().copied().unwrap_or(0.0), "size")?,
        sign: match v.get(1).copied().unwrap_or(-1.0) {
            -1.0 => Sign::Minus,
            1.0 => Sign::Plus,
            _ => return Err(invalid("sign", "must be -1 or 1")),
        },
        eps: T::from_f64(v.get(2).copied().unwrap_or(1e-6)),
        count: integer(v.get(3).copied().unwrap_or(1.0), "count")?,
        order: match v.get(4).copied().unwrap_or(0.0) {
            0.0 => ModeOrder::Rising,
            1.0 => ModeOrder::Fft,
            _ => return Err(invalid("mode_order", "must be rising or fft")),
        },
    })
}

fn buffer<T: Clone>(n: usize, zero: T) -> Result<Vec<T>, Error> {
    let mut v = Vec::new();
    v.try_reserve_exact(n)
        .map_err(|_| invalid("size", "buffer does not fit in memory"))?;
    v.resize(n, zero);
    Ok(v)
}

pub(super) fn execute<T: Float, const D: usize>(
    a: &[Vec<f64>; 6],
    op: u32,
    u: bool,
) -> Result<Vec<f64>, Error> {
    let o = options::<T>(a.get(5).map_or(&[], Vec::as_slice))?;
    if matches!(op, 4 | 5 | 11) {
        return match D {
            2 => grid2(a, op, u, &o),
            3 => grid3(a, op, u, &o),
            _ => Err(invalid("dimension", "a grid needs two or three axes")),
        };
    }
    if matches!(op, 6 | 12) {
        return targets::<T, D>(a, op, u, &o);
    }
    let points: Vec<T> = a
        .first()
        .into_iter()
        .flatten()
        .map(|&v| T::from_f64(v))
        .collect();
    let values = complex(a.get(1).map_or(&[], Vec::as_slice), "strengths")?;
    let sd_values = complex(a.get(3).map_or(&[], Vec::as_slice), "std_dev")?;
    let sd_points: Vec<T> = a
        .get(4)
        .into_iter()
        .flatten()
        .map(|&v| T::from_f64(v))
        .collect();
    let sd = InputStdDev {
        strengths: &sd_values,
        points: &sd_points,
    };
    if op == 9 {
        let v = values
            .first()
            .copied()
            .ok_or(invalid("value", "needs a complex pair"))?;
        let raw = a.get(2).map_or(&[][..], Vec::as_slice);
        if raw.len() != 3 {
            return Err(invalid("variance", "needs three components"));
        }
        let p = math::polar(
            v,
            ComplexVariance {
                re: T::from_f64(raw.first().copied().unwrap_or(0.0)),
                im: T::from_f64(raw.get(1).copied().unwrap_or(0.0)),
                covariance: T::from_f64(raw.get(2).copied().unwrap_or(0.0)),
            },
        )?;
        return Ok(vec![
            p.amplitude.to_f64(),
            p.amplitude_std_dev.to_f64(),
            p.phase.to_f64(),
            p.phase_std_dev.to_f64(),
        ]);
    }
    let modes = if matches!(op, 1 | 3) {
        values.len()
    } else {
        o.n
    };
    if op == 10 {
        return Ok(vec![f64::from(
            u32::try_from(math::nufft_scratch_len(modes, o.eps)?)
                .map_err(|_| invalid("size", "scratch exceeds wasm32"))?,
        )]);
    }
    let len = if matches!(op, 1 | 3 | 8) {
        points.len()
    } else {
        o.n
    };
    let total = len
        .checked_mul(if matches!(op, 7 | 8) { o.count } else { 1 })
        .ok_or(invalid("size", "output length overflow"))?;
    let mut out = buffer(total, Complex::ZERO)?;
    let mut variance = buffer(if u { len } else { 0 }, ComplexVariance::ZERO)?;
    if matches!(op, 0 | 1) {
        match (op, u) {
            (0, false) => math::nudft1_direct(&points, &values, o.sign, &mut out)?,
            (0, true) => {
                math::nudft1_direct_u(&points, &values, sd, o.sign, &mut out, &mut variance)?
            }
            (1, false) => math::nudft2_direct(&points, &values, o.sign, &mut out)?,
            _ => {
                return Err(invalid(
                    "std_dev",
                    "direct type 2 has no uncertainty function",
                ));
            }
        }
    } else {
        let work_modes = if u {
            modes
                .checked_mul(2)
                .and_then(|v| v.checked_add(1))
                .ok_or(invalid("size", "mode count overflow"))?
        } else {
            modes
        };
        let mut scratch = buffer(math::nufft_scratch_len(work_modes, o.eps)?, Complex::ZERO)?;
        let mut order = buffer(points.len(), 0_usize)?;
        match (op, u) {
            (2, false) => math::nufft1(&points, &values, o.sign, o.eps, &mut out, &mut scratch)?,
            (3, false) => math::nufft2(&points, &values, o.sign, o.eps, &mut out, &mut scratch)?,
            (2, true) => math::nufft1_u(
                &points,
                &values,
                sd,
                o.sign,
                o.eps,
                &mut out,
                &mut variance,
                &mut scratch,
            )?,
            (3, true) => math::nufft2_u(
                &points,
                &values,
                sd,
                o.sign,
                o.eps,
                &mut out,
                &mut variance,
                &mut scratch,
            )?,
            (7 | 8, _) => {
                let setup = BatchSetup {
                    count: o.count,
                    sign: o.sign,
                    eps: o.eps,
                    mode_order: o.order,
                };
                let memory = Memory {
                    order: &mut order,
                    scratch: &mut scratch,
                };
                match (op, u) {
                    (7, false) => math::nufft1_batch(&points, &values, setup, &mut out, memory)?,
                    (8, false) => math::nufft2_batch(&points, &values, setup, &mut out, memory)?,
                    (7, true) => math::nufft1_batch_u(
                        &points,
                        &values,
                        sd,
                        setup,
                        &mut out,
                        &mut variance,
                        memory,
                    )?,
                    _ => math::nufft2_batch_u(
                        &points,
                        &values,
                        sd,
                        setup,
                        &mut out,
                        &mut variance,
                        memory,
                    )?,
                }
            }
            _ => return Err(invalid("operation", "unknown operation")),
        }
    }
    Ok(flatten(&out, &variance))
}

fn targets<T: Float, const D: usize>(
    a: &[Vec<f64>; 6],
    op: u32,
    u: bool,
    o: &Options<T>,
) -> Result<Vec<f64>, Error> {
    let points = rows::<T, D>(a.first().map_or(&[], Vec::as_slice), "points")?;
    let targets = rows::<T, D>(a.get(2).map_or(&[], Vec::as_slice), "targets")?;
    let values = complex(a.get(1).map_or(&[], Vec::as_slice), "strengths")?;
    let n = math::nufft3_scratch_len(&points, &targets, o.eps)?;
    if op == 12 {
        return Ok(vec![f64::from(
            u32::try_from(n).map_err(|_| invalid("size", "scratch exceeds wasm32"))?,
        )]);
    }
    let mut out = buffer(targets.len(), Complex::ZERO)?;
    let mut variance = buffer(if u { targets.len() } else { 0 }, ComplexVariance::ZERO)?;
    let mut scratch = buffer(n, Complex::ZERO)?;
    if u {
        let strengths = complex(a.get(3).map_or(&[], Vec::as_slice), "std_dev")?;
        let deviations = rows::<T, D>(a.get(4).map_or(&[], Vec::as_slice), "point_std_dev")?;
        math::nufft3_u(
            &points,
            &values,
            &targets,
            GridStdDev {
                strengths: &strengths,
                points: &deviations,
            },
            o.sign,
            o.eps,
            (&mut out, &mut variance),
            &mut scratch,
        )?;
    } else {
        math::nufft3(
            &points,
            &values,
            &targets,
            o.sign,
            o.eps,
            &mut out,
            &mut scratch,
        )?;
    }
    Ok(flatten(&out, &variance))
}

fn grid2<T: Float>(a: &[Vec<f64>; 6], op: u32, u: bool, o: &Options<T>) -> Result<Vec<f64>, Error> {
    let raw_shape = a.get(2).map_or(&[][..], Vec::as_slice);
    if raw_shape.len() != 2 {
        return Err(invalid("shape", "axis count must fit the dimension"));
    }
    let mut shape = [0; 2];
    for (to, &v) in shape.iter_mut().zip(raw_shape) {
        *to = integer(v, "shape")?;
    }
    let n = math::nufft_grid_scratch_len::<T, 2>(shape, o.eps)?;
    if op == 11 {
        return Ok(vec![f64::from(
            u32::try_from(n).map_err(|_| invalid("size", "scratch exceeds wasm32"))?,
        )]);
    }
    let points = rows::<T, 2>(a.first().map_or(&[], Vec::as_slice), "points")?;
    let values = complex(a.get(1).map_or(&[], Vec::as_slice), "strengths")?;
    let len = if op == 4 {
        shape
            .iter()
            .try_fold(1_usize, |n, &v| n.checked_mul(v))
            .ok_or(invalid("shape", "size overflow"))?
    } else {
        points.len()
    };
    let mut out = buffer(len, Complex::ZERO)?;
    let mut variance = buffer(if u { len } else { 0 }, ComplexVariance::ZERO)?;
    let mut scratch = buffer(n, Complex::ZERO)?;
    let strengths = complex(a.get(3).map_or(&[], Vec::as_slice), "std_dev")?;
    let deviations = rows::<T, 2>(a.get(4).map_or(&[], Vec::as_slice), "point_std_dev")?;
    let sd = GridStdDev {
        strengths: &strengths,
        points: &deviations,
    };
    match (op, u) {
        (4, false) => math::nufft1_2d(
            &points,
            &values,
            shape,
            o.sign,
            o.eps,
            &mut out,
            &mut scratch,
        )?,
        (5, false) => math::nufft2_2d(
            &points,
            &values,
            shape,
            o.sign,
            o.eps,
            &mut out,
            &mut scratch,
        )?,
        (4, true) => math::nufft1_2d_u(
            &points,
            &values,
            shape,
            sd,
            o.sign,
            o.eps,
            (&mut out, &mut variance),
            &mut scratch,
        )?,
        _ => math::nufft2_2d_u(
            &points,
            &values,
            shape,
            sd,
            o.sign,
            o.eps,
            (&mut out, &mut variance),
            &mut scratch,
        )?,
    }
    Ok(flatten(&out, &variance))
}

fn grid3<T: Float>(a: &[Vec<f64>; 6], op: u32, u: bool, o: &Options<T>) -> Result<Vec<f64>, Error> {
    let raw_shape = a.get(2).map_or(&[][..], Vec::as_slice);
    if raw_shape.len() != 3 {
        return Err(invalid("shape", "axis count must fit the dimension"));
    }
    let mut shape = [0; 3];
    for (to, &v) in shape.iter_mut().zip(raw_shape) {
        *to = integer(v, "shape")?;
    }
    let n = math::nufft_grid_scratch_len::<T, 3>(shape, o.eps)?;
    if op == 11 {
        return Ok(vec![f64::from(
            u32::try_from(n).map_err(|_| invalid("size", "scratch exceeds wasm32"))?,
        )]);
    }
    let points = rows::<T, 3>(a.first().map_or(&[], Vec::as_slice), "points")?;
    let values = complex(a.get(1).map_or(&[], Vec::as_slice), "strengths")?;
    let len = if op == 4 {
        shape
            .iter()
            .try_fold(1_usize, |n, &v| n.checked_mul(v))
            .ok_or(invalid("shape", "size overflow"))?
    } else {
        points.len()
    };
    let mut out = buffer(len, Complex::ZERO)?;
    let mut variance = buffer(if u { len } else { 0 }, ComplexVariance::ZERO)?;
    let mut scratch = buffer(n, Complex::ZERO)?;
    let strengths = complex(a.get(3).map_or(&[], Vec::as_slice), "std_dev")?;
    let deviations = rows::<T, 3>(a.get(4).map_or(&[], Vec::as_slice), "point_std_dev")?;
    let sd = GridStdDev {
        strengths: &strengths,
        points: &deviations,
    };
    match (op, u) {
        (4, false) => math::nufft1_3d(
            &points,
            &values,
            shape,
            o.sign,
            o.eps,
            &mut out,
            &mut scratch,
        )?,
        (5, false) => math::nufft2_3d(
            &points,
            &values,
            shape,
            o.sign,
            o.eps,
            &mut out,
            &mut scratch,
        )?,
        (4, true) => math::nufft1_3d_u(
            &points,
            &values,
            shape,
            sd,
            o.sign,
            o.eps,
            (&mut out, &mut variance),
            &mut scratch,
        )?,
        _ => math::nufft2_3d_u(
            &points,
            &values,
            shape,
            sd,
            o.sign,
            o.eps,
            (&mut out, &mut variance),
            &mut scratch,
        )?,
    }
    Ok(flatten(&out, &variance))
}
