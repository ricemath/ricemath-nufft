//! Prints the fixture results of the Rust core, one line for each row of `tests/fixtures/values.tsv`.
//!
//! Run from the repository root:
//! `cargo run --offline --locked --quiet -p ricemath-nufft-wasm --example fixture_results`
//!
//! Format. The fields of a line are separated by tabs.
//!
//! ```text
//! R  type  number  name:case  arguments  results  status  detail
//! END <number of R lines>
//! ```
//!
//! - `type` is `f64`, `f32`, or `text` for a function with text or integers only.
//! - `number` is the position of the function name in the sorted list of the names in the fixture
//!   file, from 0.
//! - `name:case` is the function name and the case. A fixture row has no case name, so the case
//!   is the line number of the row in the fixture file, from 1.
//! - `arguments` and `results` are lists with commas. A floating-point number is its bits as 16
//!   (f64) or 8 (f32) hexadecimal digits. An integer is `i` and its decimal digits. A text is `t`
//!   and its UTF-8 bytes as hexadecimal digits. A complex number is two numbers. A slice
//!   argument is `n` and its length, then its elements. An empty list is `-`.
//! - `status` is the C status number. 0 is success.
//! - `detail` is the name of the argument that the error names (the `name` field that the C
//!   function sets), or `-` when the status is 0.
//!
//! Every row is run in f64 precision. The program checks each result against the fixture value
//! and ends with a failure status when one does not agree.
use core::fmt::Write as _;
use ricemath_nufft_wasm::{error_byte, push, release, run, value};
use std::io::{self, Write as _};
use std::process::ExitCode;

/// The text of the fixture file.
const FIXTURES: &str = include_str!("../../tests/fixtures/values.tsv");

/// The rows that no public Rust function can run: the exact `name:case` and the reason.
pub(crate) const EXCEPTIONS: &[(&str, &str)] = &[];

/// The epsilon of the fast transforms.
const EPS: f64 = 1e-12;

/// One row of the fixture file.
struct Row<'a> {
    name: &'a str,
    line: usize,
    args: Vec<&'a str>,
    error: &'a str,
    value: &'a str,
    scale: &'a str,
}

/// One call of the transport of the wasm package.
struct Call {
    op: u32,
    dim: u32,
    uncertainty: u32,
    slots: [Vec<f64>; 6],
    tolerance: Tolerance,
    skip: usize,
}

/// How a result must agree with the fixture value.
#[derive(Clone, Copy)]
enum Tolerance {
    Absolute(f64),
    Relative(f64),
}

/// The rows of the fixture file.
fn rows() -> Result<Vec<Row<'static>>, String> {
    let mut found = Vec::new();
    for (index, text) in FIXTURES.lines().enumerate().skip(2) {
        let c: Vec<&str> = text.split('\t').collect();
        let [name, args, error, value, scale] = c[..] else {
            return Err(format!("line {}: five fields needed", index + 1));
        };
        found.push(Row {
            name,
            line: index + 1,
            args: args.split(';').collect(),
            error,
            value,
            scale,
        });
    }
    Ok(found)
}

/// The sorted list of the function names.
fn names(rows: &[Row<'_>]) -> Vec<String> {
    let mut all: Vec<String> = rows.iter().map(|r| r.name.to_owned()).collect();
    all.sort();
    all.dedup();
    all
}

/// The numbers of a list with commas.
fn floats(text: &str) -> Result<Vec<f64>, String> {
    let items = text.split(',').filter(|t| !t.is_empty());
    items
        .map(|t| t.parse::<f64>().map_err(|e| format!("{t}: {e}")))
        .collect()
}

/// The kind of argument `index` of a function: (integer, scalar).
fn kind(name: &str, index: usize) -> (bool, bool) {
    match (name, index) {
        ("polar", _) => (false, true),
        (_, 0) | ("type1_1d" | "type2_1d", 1) => (true, true),
        ("type1_2d" | "type1_3d" | "type2_2d" | "type2_3d", 1) => (true, false),
        _ => (false, false),
    }
}

/// An argument as text of the results file.
fn argument(name: &str, index: usize, text: &str) -> Result<String, String> {
    let (integer, scalar) = kind(name, index);
    let items: Vec<&str> = text.split(',').filter(|t| !t.is_empty()).collect();
    let one = |t: &str| -> Result<String, String> {
        if integer {
            t.parse::<i64>()
                .map(|v| format!("i{v}"))
                .map_err(|e| format!("{t}: {e}"))
        } else {
            t.parse::<f64>()
                .map(|v| format!("{:016x}", v.to_bits()))
                .map_err(|e| format!("{t}: {e}"))
        }
    };
    let parts: Result<Vec<String>, String> = items.iter().map(|t| one(t)).collect();
    let mut parts = parts?;
    if !scalar {
        parts.insert(0, format!("n{}", items.len()));
    }
    Ok(parts.join(","))
}

/// The first number of a text.
fn first(text: &str) -> Result<f64, String> {
    floats(text)?
        .first()
        .copied()
        .ok_or_else(|| format!("{text}: a number is needed"))
}

/// The call for a `polar` row.
fn polar_call(row: &Row<'_>) -> Result<Call, String> {
    let mut slots: [Vec<f64>; 6] = Default::default();
    let mut v = Vec::new();
    for a in &row.args {
        v.extend(floats(a)?);
    }
    slots[1] = v.get(..2).unwrap_or(&[]).to_vec();
    slots[2] = v.get(2..).unwrap_or(&[]).to_vec();
    Ok(Call {
        op: 9,
        dim: 1,
        uncertainty: 0,
        slots,
        tolerance: Tolerance::Relative(1e-14),
        skip: 0,
    })
}

/// The call of the transport for a row.
fn call(row: &Row<'_>) -> Result<Call, String> {
    let arg = |i: usize| {
        row.args
            .get(i)
            .copied()
            .ok_or(format!("{}: missing argument", row.name))
    };
    let mut slots: [Vec<f64>; 6] = Default::default();
    if row.name == "polar" {
        return polar_call(row);
    }
    if row.name == "type1_1d_u" {
        let n: usize = arg(0)?.parse().map_err(|e| format!("size: {e}"))?;
        slots[0] = floats(arg(1)?)?;
        slots[1] = floats(arg(2)?)?;
        slots[3] = floats(arg(3)?)?;
        slots[4] = floats(arg(4)?)?;
        slots[5] = vec![
            f64::from(u32::try_from(n).map_err(|e| e.to_string())?),
            1.0,
            EPS,
            1.0,
            0.0,
        ];
        return Ok(Call {
            op: 0,
            dim: 1,
            uncertainty: 1,
            slots,
            tolerance: Tolerance::Absolute(8.0 * f64::EPSILON * first(row.scale)?),
            skip: 2 * n,
        });
    }
    let digits: Vec<u32> = row.name.chars().filter_map(|c| c.to_digit(10)).collect();
    let [kind, dim] = digits[..] else {
        return Err(format!("{}: unknown function", row.name));
    };
    let sign = first(arg(0)?)?;
    let extra = floats(arg(1)?)?;
    let points = floats(arg(2)?)?;
    slots[1] = floats(arg(3)?)?;
    let d = f64::from(dim);
    let count = |v: &[f64]| {
        u32::try_from(v.len())
            .map(f64::from)
            .map_err(|e| e.to_string())
    };
    let n = match kind {
        1 => extra.iter().product::<f64>(),
        2 => count(&points)? / d,
        _ => count(&extra)? / d,
    };
    slots[0] = points;
    if dim > 1 || kind == 3 {
        slots[2] = extra;
    }
    slots[5] = vec![n, sign, EPS, 1.0, 0.0];
    let op = match (kind, dim) {
        (1, 1) => 2,
        (2, 1) => 3,
        (1, _) => 4,
        (2, _) => 5,
        _ => 6,
    };
    Ok(Call {
        op,
        dim,
        uncertainty: 0,
        slots,
        tolerance: Tolerance::Absolute(12.0 * EPS * first(row.scale)?),
        skip: 0,
    })
}

/// The status number of the C interface for an error kind.
fn status(kind: &str) -> u32 {
    match kind {
        "InvalidInput" => 1,
        "Length" => 2,
        "Overflow" => 3,
        _ => 5,
    }
}

/// The error text of the last call of the transport.
fn error_text() -> String {
    let bytes: Vec<u8> = (0..4096)
        .map(|i| error_byte(i))
        .take_while(|b| *b != 0)
        .filter_map(|b| u8::try_from(b).ok())
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The list of bits of the results.
fn bits_list(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".to_owned();
    }
    let parts: Vec<String> = values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect();
    parts.join(",")
}

/// Runs one row. Gives the result bits, the status and the detail.
fn execute(row: &Row<'_>) -> Result<(String, u32, String), String> {
    let c = call(row)?;
    release();
    for (slot, list) in c.slots.iter().enumerate() {
        for v in list {
            push(slot, *v);
        }
    }
    let n = run(c.op, c.dim, 64, c.uncertainty);
    if n < 0 {
        let text = error_text();
        release();
        let mut fields = text.split('\t');
        let (kind, detail) = (fields.next().unwrap_or(""), fields.next().unwrap_or("-"));
        if row.error.is_empty() {
            return Err(format!("line {}: the call failed: {text}", row.line));
        }
        return Ok(("-".to_owned(), status(kind), detail.to_owned()));
    }
    let length = usize::try_from(n).map_err(|e| e.to_string())?;
    let got: Vec<f64> = (0..length).map(|i| value(i)).collect();
    release();
    if !row.error.is_empty() {
        return Err(format!("line {}: an error was expected", row.line));
    }
    let expected = floats(row.value)?;
    let part = got.get(c.skip..).unwrap_or(&[]);
    if part.len() != expected.len() {
        let (have, want) = (part.len(), expected.len());
        return Err(format!(
            "line {}: {have} results, {want} expected",
            row.line
        ));
    }
    for (g, e) in part.iter().zip(&expected) {
        let limit = match c.tolerance {
            Tolerance::Absolute(l) => l,
            Tolerance::Relative(f) => f * (1.0 + e.abs()),
        };
        if (g - e).abs() > limit || g.is_nan() {
            let line = row.line;
            return Err(format!("line {line}: {g} differs from {e} (limit {limit})"));
        }
    }
    Ok((bits_list(&got), 0, "-".to_owned()))
}

/// The whole text of the results file.
pub(crate) fn render() -> Result<String, String> {
    let all = rows()?;
    let list = names(&all);
    let mut text = String::new();
    let mut count = 0_usize;
    for row in &all {
        let case = format!("{}:{}", row.name, row.line);
        if EXCEPTIONS.iter().any(|(name, _)| *name == case) {
            continue;
        }
        let number = list
            .iter()
            .position(|n| n == row.name)
            .ok_or("unknown name")?;
        let mut args = Vec::new();
        for (i, a) in row.args.iter().enumerate() {
            args.push(argument(row.name, i, a)?);
        }
        let args = args.join(",");
        let (results, code, detail) = execute(row)?;
        let fields = format!("{number}\t{case}\t{args}\t{results}\t{code}\t{detail}");
        writeln!(text, "R\tf64\t{fields}").map_err(|e| e.to_string())?;
        count += 1;
    }
    writeln!(text, "END {count}").map_err(|e| e.to_string())?;
    Ok(text)
}

pub(crate) fn main() -> ExitCode {
    match render() {
        Ok(text) => match io::stdout().lock().write_all(text.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        },
        Err(message) => {
            // A failed write to standard error cannot be reported anywhere else.
            drop(writeln!(io::stderr(), "fixture_results: {message}"));
            ExitCode::FAILURE
        }
    }
}
