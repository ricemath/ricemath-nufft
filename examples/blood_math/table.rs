// Private reference harness. The build tool includes the locked libm sources above this code.
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let special = [0, 1, 0x000fffffffffffff, 0x0010000000000000,
        0x3fe921fb54442d18, 0x7fefffffffffffff, 0x7ff0000000000000,
        0x7ff8000000000000];
    let mut inputs = Vec::new();
    for bits in special {
        for sign in [0, 1u64 << 63] { inputs.push(bits | sign); }
    }
    // Consecutive boundary neighbours, followed by a fixed integer sequence.
    for boundary in [0x3e40000000000000u64, 0x3fe921fb54442d18] {
        for bits in boundary - 1..=boundary + 1 {
            inputs.push(bits); inputs.push(bits | (1 << 63));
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
            writeln!(out, "k_cos\t{}\t{bits:016x},{tail:016x}\t{:016x}", id * 3 + usize::from(tail != 0) + usize::from(tail >> 63 != 0), k_cos(x,y).to_bits())?;
            for iy in [0, 1] {
                writeln!(out, "k_sin\t{}\t{bits:016x},{tail:016x},{iy}\t{:016x}", id * 6 + (usize::from(tail != 0) + usize::from(tail >> 63 != 0)) * 2 + iy as usize, k_sin(x,y,iy).to_bits())?;
            }
        }
        writeln!(out,"k_cosf\t{id}\t{bits:016x}\t{:08x}",k_cosf(x).to_bits())?;
        writeln!(out,"k_sinf\t{id}\t{bits:016x}\t{:08x}",k_sinf(x).to_bits())?;
    }
    out.flush()
}
