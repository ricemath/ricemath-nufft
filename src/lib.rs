//! Non-uniform fast Fourier transform of types 1, 2 and 3 in one, two and three dimensions for f32 and f64, to an error that you choose, with uncertainties of the values and of the sample positions. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! The seed has `nudft1_direct`, `nudft1_direct_u`, `polar`, types `Complex`, `ComplexVariance`, `InputStdDev` and `Sign`. `PLAN.md` lists the functions that follow.
#![no_std]
#![forbid(unsafe_code)]

mod complex;
mod error;
mod fft;
mod float;
mod line;
mod nudft;
mod uncertainty;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use nudft::{InputStdDev, Sign, nudft1_direct, nudft1_direct_u};
pub use uncertainty::{ComplexVariance, Polar, polar};

pub use line::{nudft2_direct, nufft_scratch_len, nufft1, nufft1_u, nufft2, nufft2_u};
