//! Native Rust reference for the Node bit comparison. Reads call packets from standard input.
use ricemath_nufft_wasm::{error_byte, push, release, run, value};
use std::io::{self, BufRead, Write};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut output = io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        let line = line?;
        let mut parts = line.split('|');
        let header: Vec<u32> = parts
            .next()
            .unwrap_or("")
            .split(',')
            .map(str::parse)
            .collect::<Result<_, _>>()?;
        release();
        for (slot, part) in parts.enumerate() {
            for scalar in part.split(',').filter(|s| !s.is_empty()) {
                push(slot, scalar.parse()?);
            }
        }
        let n = run(
            header.first().copied().unwrap_or(99),
            header.get(1).copied().unwrap_or(1),
            header.get(2).copied().unwrap_or(64),
            header.get(3).copied().unwrap_or(0),
        );
        if n < 0 {
            for i in 0.. {
                let b = error_byte(i);
                if b == 0 {
                    break;
                }
                write!(output, "{}", char::from_u32(b).unwrap_or('?'))?;
            }
        } else {
            for i in 0..usize::try_from(n)? {
                if i != 0 {
                    write!(output, ",")?;
                }
                write!(output, "{:016x}", value(i).to_bits())?;
            }
        }
        writeln!(output)?;
        release();
    }
    Ok(())
}
