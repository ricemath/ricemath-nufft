//! C interface of `ricemath-nufft`. Each function `rm_nufft_<name>` is for `f64` and
//! `rm_nufft_<name>_f32` is for `f32`. The header `include/ricemath_nufft.h` is made by
//! `tools/gen_capi.py` from the macro bodies and the macro calls in `exports.rs`.
//!
//! `unsafe` is only at the C boundary. Each use has a `// SAFETY:` comment.
//! No state, no allocation, no panic path: a function returns a status.

pub mod exports;
pub mod support;

/// Generated scalar number forms.
pub mod number_forms;
