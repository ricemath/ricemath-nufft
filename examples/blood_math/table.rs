// Private reference harness. The build tool includes the locked libm sources above this code.
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let special = [
        0,
        1,
        0x000fffffffffffff,
        0x0010000000000000,
        0x3fe921fb54442d18,
        0x7fefffffffffffff,
        0x7ff0000000000000,
        0x7ff8000000000000,
    ];
    let mut inputs = Vec::new();
    for bits in special {
        for sign in [0, 1u64 << 63] {
            inputs.push(bits | sign);
        }
    }
    // Consecutive boundary neighbours, followed by a fixed integer sequence.
    for boundary in [0x3e40000000000000u64, 0x3fe921fb54442d18] {
        for bits in boundary - 1..=boundary + 1 {
            inputs.push(bits);
            inputs.push(bits | (1 << 63));
        }
    }
    for bits in [
        0u32, 1, 0x007fffff, 0x00800000, 0x7f7fffff, 0x7f800000, 0x7fc00000,
    ] {
        for sign in [0, 1u32 << 31] {
            inputs.push((f32::from_bits(bits | sign) as f64).to_bits());
        }
    }
    for i in 0..2048u64 {
        let bits = i.wrapping_mul(0x9e3779b97f4a7c15);
        // The kernels take reduced arguments. Also exercise all raw special values above.
        inputs.push((bits & 0x800fffffffffffff) | ((i % 1023) << 52));
    }
    for (id, bits) in inputs.into_iter().enumerate() {
        let x = f64::from_bits(bits);
        for tail in [0u64, 0x3c80000000000000, 0xbc80000000000000] {
            let y = f64::from_bits(tail);
            writeln!(
                out,
                "k_cos\t{}\t{bits:016x},{tail:016x}\t{:016x}",
                id * 3 + usize::from(tail != 0) + usize::from(tail >> 63 != 0),
                k_cos(x, y).to_bits()
            )?;
            for iy in [0, 1] {
                writeln!(
                    out,
                    "k_sin\t{}\t{bits:016x},{tail:016x},{iy}\t{:016x}",
                    id * 6
                        + (usize::from(tail != 0) + usize::from(tail >> 63 != 0)) * 2
                        + iy as usize,
                    k_sin(x, y, iy).to_bits()
                )?;
            }
        }
        writeln!(
            out,
            "k_cosf\t{id}\t{bits:016x}\t{:08x}",
            k_cosf(x).to_bits()
        )?;
        writeln!(
            out,
            "k_sinf\t{id}\t{bits:016x}\t{:08x}",
            k_sinf(x).to_bits()
        )?;
    }
    let mut reduction = vec![
        0u64,
        1,
        0x000fffffffffffff,
        0x7fefffffffffffff,
        0x7ff0000000000000,
        0x7ff8000000000000,
    ];
    for high in [
        0x3fe921fbu64,
        0x400f6a7a,
        0x4002d97c,
        0x401c463b,
        0x4015fdbc,
        0x4012d97c,
        0x401921fb,
        0x413921fb,
    ] {
        for edge in [high << 32, (high << 32) | 0xffffffff] {
            for bits in edge - 1..=edge + 1 {
                reduction.push(bits);
            }
        }
    }
    // The source's split pi/2 constants give cancellation cases for its 16/49-bit tests.
    let pio2 = 1.57079632673412561417e+00 + 6.07710050650619224932e-11;
    for multiple in 1..=4 {
        for lost in [16, 17, 49, 50] {
            for factor in [0.5, 1.0, 1.5] {
                let x = multiple as f64 * pio2 + factor * f64::from_bits((1023 - lost) << 52);
                for bits in x.to_bits() - 1..=x.to_bits() + 1 {
                    reduction.push(bits);
                }
            }
        }
        for bits in (multiple as f64 * pio2).to_bits() - 1..=(multiple as f64 * pio2).to_bits() + 1
        {
            reduction.push(bits);
        }
    }
    for i in 0..2048u64 {
        reduction.push(i.wrapping_mul(0x9e3779b97f4a7c15) & 0x7fefffffffffffff);
    }
    for (id, bits) in reduction.into_iter().enumerate() {
        for (sign_id, sign) in [0, 1u64 << 63].into_iter().enumerate() {
            let bits = bits | sign;
            let (n, a, b) = rem_pio2(f64::from_bits(bits));
            writeln!(
                out,
                "rem_pio2\t{}\t{bits:016x}\t{n},{:016x},{:016x}",
                id * 2 + sign_id,
                a.to_bits(),
                b.to_bits()
            )?;
        }
    }
    let mut small = vec![0u32, 1, 0x007fffff, 0x7f7fffff, 0x7f800000, 0x7fc00000];
    for boundary in [0x4dc90fdbu32, 0x7f800000] {
        for bits in boundary - 1..=boundary + 1 {
            small.push(bits);
        }
    }
    for i in 0..2048u32 {
        small.push(i.wrapping_mul(0x9e3779b9) & 0x7f7fffff);
    }
    for (id, bits) in small.into_iter().enumerate() {
        for (sign_id, sign) in [0, 1u32 << 31].into_iter().enumerate() {
            let bits = bits | sign;
            let (n, a) = rem_pio2f(f32::from_bits(bits));
            writeln!(
                out,
                "rem_pio2f\t{}\t{bits:08x}\t{n},{:016x}",
                id * 2 + sign_id,
                a.to_bits()
            )?;
        }
    }
    // The large reducer requires nonzero positive 24-bit integer chunks, not IEEE specials.
    for i in 0..2048u64 {
        let word = i.wrapping_mul(0x9e3779b97f4a7c15);
        let chunks = [
            ((word & 0xffffff) | 0x800000) as f64,
            ((word >> 24) & 0xffffff) as f64,
            ((word >> 48) & 0xffff) as f64,
        ];
        let edges = [-23, 0, 2, 3, 23, 24, 25, 26, 27, 971, 16360];
        let e = if (i as usize) < edges.len() {
            edges[i as usize]
        } else {
            (i % 995) as i32 - 23
        };
        for nx in 1..=3 {
            for prec in 0..4 {
                let mut y = [0.0; 3];
                let n = rem_pio2_large(&chunks[..nx], &mut y, e, prec);
                writeln!(
                    out,
                    "rem_pio2_large\t{}\t{:016x},{:016x},{:016x},{e},{prec},{nx}\t{n},{:016x},{:016x},{:016x}",
                    i * 12 + (nx as u64 - 1) * 4 + prec as u64,
                    chunks[0].to_bits(),
                    chunks[1].to_bits(),
                    chunks[2].to_bits(),
                    y[0].to_bits(),
                    y[1].to_bits(),
                    y[2].to_bits()
                )?;
            }
        }
    }
    out.flush()
}
