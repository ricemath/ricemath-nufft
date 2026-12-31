//! Adds up waves at points that are not evenly spaced, fast, to an accuracy that you choose. It can also tell you how uncertain each result is.
//!
//! # Details
//!
//! Non-uniform fast Fourier transform of types 1, 2 and 3 in one, two and three dimensions for f32 and f64, to an error that you choose, with uncertainties of the values and of the sample positions. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! Type 1 and type 2 sums in one dimension include direct reference sums and
//! independent input uncertainty propagation. `PLAN.md` lists the other functions.
//!
//! # Without the standard library
//!
//! For a system without the standard library, put this line in `Cargo.toml`:
//!
//! ```toml
//! ricemath-nufft = { version = "0.1.0", default-features = false }
//! ```
//!
//! The feature `std` is on by default. In this version no code in `src/` depends on it, so the crate is `no_std` with or without it.
//!
//! The crate has no other feature that you can select.
//!
//! # How it fits
//!
//! Start with [`nufft_scratch_len`] and [`nufft1`] (one dimension), [`nufft_grid_scratch_len`] and
//! [`nufft1_2d`] (more dimensions) or [`nufft3_scratch_len`] and [`nufft3`] (any targets). Check
//! a result with [`nudft1_direct`]. Add the `_u` ending to get variances, and use [`polar`] for
//! amplitude and phase. For many vectors with the same points use [`Plan1`] or [`nufft1_batch`].
#![no_std]
#![forbid(unsafe_code)]

mod complex;
mod error;
mod fft;
mod float;
mod grid;
mod line;
mod nudft;
mod number;
mod plan;
mod targets;
mod uncertainty;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use nudft::{InputStdDev, Sign, nudft1_direct, nudft1_direct_ratio, nudft1_direct_u};
pub use number::{ExactNumber, Fraction};
pub use uncertainty::{ComplexVariance, Polar, polar};

pub use line::{
    nudft2_direct, nudft2_direct_ratio, nufft_scratch_len, nufft_scratch_len_ratio, nufft1,
    nufft1_ratio, nufft1_u, nufft2, nufft2_ratio, nufft2_u,
};

pub use grid::{
    GridStdDev, nufft_grid_scratch_len, nufft1_2d, nufft1_2d_ratio, nufft1_2d_u, nufft1_3d,
    nufft1_3d_ratio, nufft1_3d_u, nufft2_2d, nufft2_2d_ratio, nufft2_2d_u, nufft2_3d,
    nufft2_3d_ratio, nufft2_3d_u,
};

pub use plan::{
    BatchSetup, Memory, ModeOrder, Plan1, nufft1_batch, nufft1_batch_ratio, nufft1_batch_u,
    nufft2_batch, nufft2_batch_ratio, nufft2_batch_u,
};
pub use targets::{nufft3, nufft3_scratch_len, nufft3_u};
