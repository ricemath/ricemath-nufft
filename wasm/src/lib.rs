//! Safe scalar transport for the JavaScript package. No raw pointers cross this interface.
//! Slots hold points, values, shape or targets, sample deviations, position deviations,
//! and options. `release` drops all call storage, including error text.
use core::cell::RefCell;
use ricemath_nufft::{Complex, ComplexVariance, Error, Float};

mod transform;

#[derive(Default)]
struct State {
    inputs: [Vec<f64>; 6],
    output: Vec<f64>,
    error: String,
}

std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// Drop all call buffers. This operation cannot fail.
/// ```
/// ricemath_nufft_wasm::release();
/// assert_eq!(ricemath_nufft_wasm::retained(), 0);
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn release() {
    STATE.with(|state| *state.borrow_mut() = State::default());
}

/// Append a scalar to an input slot. An unknown slot is ignored.
/// ```
/// ricemath_nufft_wasm::push(0, 0.0);
/// ricemath_nufft_wasm::release();
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn push(slot: usize, value: f64) {
    STATE.with(|state| {
        if let Some(to) = state.borrow_mut().inputs.get_mut(slot) {
            to.push(value);
        }
    });
}

/// Number of retained scalar slots and error bytes. This operation cannot fail.
/// ```
/// ricemath_nufft_wasm::release();
/// assert_eq!(ricemath_nufft_wasm::retained(), 0);
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn retained() -> usize {
    STATE.with(|state| {
        let state = state.borrow();
        state.inputs.iter().map(Vec::capacity).sum::<usize>()
            + state.output.capacity()
            + state.error.capacity()
    })
}

/// Read a result scalar. An index outside the result gives NaN.
/// ```
/// ricemath_nufft_wasm::release();
/// assert!(ricemath_nufft_wasm::value(0).is_nan());
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn value(index: usize) -> f64 {
    STATE.with(|state| {
        state
            .borrow()
            .output
            .get(index)
            .copied()
            .unwrap_or(f64::NAN)
    })
}

/// Read an error byte. An index outside the text gives zero.
/// ```
/// ricemath_nufft_wasm::release();
/// assert_eq!(ricemath_nufft_wasm::error_byte(0), 0);
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn error_byte(index: usize) -> u32 {
    STATE.with(|state| {
        u32::from(
            state
                .borrow()
                .error
                .as_bytes()
                .get(index)
                .copied()
                .unwrap_or(0),
        )
    })
}

/// Run an operation. Returns the output length, or -1 with tab-separated error fields.
/// Operation numbers and slots are private to the ES module. Invalid options give an error.
/// ```
/// ricemath_nufft_wasm::release();
/// assert_eq!(ricemath_nufft_wasm::run(99, 1, 64, 0), -1);
/// ricemath_nufft_wasm::release();
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn run(op: u32, dim: u32, precision: u32, uncertainty: u32) -> i32 {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let result = match (precision, dim) {
            (32, 1) => transform::execute::<f32, 1>(&state.inputs, op, uncertainty != 0),
            (32, 2) => transform::execute::<f32, 2>(&state.inputs, op, uncertainty != 0),
            (32, 3) => transform::execute::<f32, 3>(&state.inputs, op, uncertainty != 0),
            (64, 1) => transform::execute::<f64, 1>(&state.inputs, op, uncertainty != 0),
            (64, 2) => transform::execute::<f64, 2>(&state.inputs, op, uncertainty != 0),
            (64, 3) => transform::execute::<f64, 3>(&state.inputs, op, uncertainty != 0),
            _ => Err(invalid("options", "invalid precision or dimension")),
        };
        match result {
            Ok(output) => {
                state.error.clear();
                state.output = output;
                i32::try_from(state.output.len()).unwrap_or(-1)
            }
            Err(error) => {
                state.output.clear();
                state.error = match error {
                    Error::InvalidInput { name, reason } => {
                        format!("InvalidInput\t{name}\t{reason}")
                    }
                    Error::Length {
                        name,
                        expected,
                        found,
                    } => format!("Length\t{name}\tlength {found}, expected {expected}"),
                    Error::Overflow { function } => {
                        format!("Overflow\t{function}\tthe value does not fit")
                    }
                    _ => "Internal\toperation\tthe operation failed".to_owned(),
                };
                -1
            }
        }
    })
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn integer(value: f64, name: &'static str) -> Result<usize, Error> {
    if !value.is_finite() || value < 0.0 || value > f64::from(u32::MAX) || value.fract() != 0.0 {
        return Err(invalid(
            name,
            "must be an integer from 0 through 4294967295",
        ));
    }
    value
        .to_string()
        .parse()
        .map_err(|_| invalid(name, "invalid integer"))
}

fn complex<T: Float>(values: &[f64], name: &'static str) -> Result<Vec<Complex<T>>, Error> {
    if values.len() % 2 != 0 {
        return Err(invalid(name, "needs real and imaginary pairs"));
    }
    Ok(values
        .chunks_exact(2)
        .map(|v| {
            Complex::new(
                T::from_f64(v.first().copied().unwrap_or(0.0)),
                T::from_f64(v.get(1).copied().unwrap_or(0.0)),
            )
        })
        .collect())
}

fn rows<T: Float, const D: usize>(
    values: &[f64],
    name: &'static str,
) -> Result<Vec<[T; D]>, Error> {
    if values.len() % D != 0 {
        return Err(invalid(name, "coordinate count must fit the dimension"));
    }
    Ok(values
        .chunks_exact(D)
        .map(|v| core::array::from_fn(|i| T::from_f64(v.get(i).copied().unwrap_or(0.0))))
        .collect())
}

fn flatten<T: Float>(out: &[Complex<T>], variance: &[ComplexVariance<T>]) -> Vec<f64> {
    out.iter()
        .flat_map(|c| [c.re.to_f64(), c.im.to_f64()])
        .chain(
            variance
                .iter()
                .flat_map(|v| [v.re.to_f64(), v.im.to_f64(), v.covariance.to_f64()]),
        )
        .collect()
}
