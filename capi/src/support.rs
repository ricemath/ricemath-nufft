//! Status codes, the detail struct, and the checked reads of pointers.

use core::ffi::c_char;
use ricemath_nufft::{Error, ModeOrder, Sign};

/// Status: success.
pub const RM_NUFFT_OK: i32 = 0;
/// Status: an argument breaks an input rule.
pub const RM_NUFFT_INVALID_INPUT: i32 = 1;
/// Status: a length is wrong.
pub const RM_NUFFT_LENGTH: i32 = 2;
/// Status: a value does not fit.
pub const RM_NUFFT_OVERFLOW: i32 = 3;
/// Status: a required pointer is null.
pub const RM_NUFFT_NULL_POINTER: i32 = 4;
/// Status: any other error.
pub const RM_NUFFT_INTERNAL: i32 = 5;

/// The detail of an error: the kind, the argument name and the reason.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct RmNufftError {
    /// The status code, the same as the return value.
    pub kind: i32,
    /// The name of the argument, as a C string.
    pub name: [c_char; 32],
    /// The reason, as a C string.
    pub reason: [c_char; 64],
    /// For a length error: the smallest correct length.
    pub expected: u64,
    /// For a length error: the length that was given.
    pub found: u64,
}

/// An error before or inside a call of the Rust library.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Fail {
    Rust(Error),
    Null(&'static str),
    Invalid(&'static str, &'static str),
}

impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        Self::Rust(e)
    }
}

fn put<const N: usize>(to: &mut [c_char; N], text: &str) {
    let bytes = text.as_bytes();
    for (i, d) in to.iter_mut().enumerate() {
        let b = if i + 1 < N {
            bytes.get(i).copied().unwrap_or(0)
        } else {
            0
        };
        *d = c_char::from_ne_bytes([b]);
    }
}

fn detail(fail: Fail) -> RmNufftError {
    let mut d = RmNufftError {
        kind: RM_NUFFT_INTERNAL,
        name: [0; 32],
        reason: [0; 64],
        expected: 0,
        found: 0,
    };
    match fail {
        Fail::Rust(Error::InvalidInput { name, reason }) | Fail::Invalid(name, reason) => {
            d.kind = RM_NUFFT_INVALID_INPUT;
            put(&mut d.name, name);
            put(&mut d.reason, reason);
        }
        Fail::Rust(Error::Length {
            name,
            expected,
            found,
        }) => {
            d.kind = RM_NUFFT_LENGTH;
            put(&mut d.name, name);
            put(&mut d.reason, "wrong length");
            d.expected = u64::try_from(expected).unwrap_or(u64::MAX);
            d.found = u64::try_from(found).unwrap_or(u64::MAX);
        }
        Fail::Rust(Error::Overflow { function }) => {
            d.kind = RM_NUFFT_OVERFLOW;
            put(&mut d.name, function);
            put(&mut d.reason, "the value does not fit");
        }
        Fail::Null(name) => {
            d.kind = RM_NUFFT_NULL_POINTER;
            put(&mut d.name, name);
            put(&mut d.reason, "must not be null");
        }
        Fail::Rust(_) => put(&mut d.reason, "internal error"),
    }
    d
}

/// Turn a result into a status. Write the detail when the caller gave a place for it.
///
/// # Safety
/// `error` is null or points to a writable `RmNufftError`.
pub(crate) unsafe fn finish(result: Result<(), Fail>, error: *mut RmNufftError) -> i32 {
    let d = match result {
        Ok(()) => RmNufftError {
            kind: RM_NUFFT_OK,
            name: [0; 32],
            reason: [0; 64],
            expected: 0,
            found: 0,
        },
        Err(f) => detail(f),
    };
    if !error.is_null() {
        // SAFETY: the caller promises that a non-null `error` is writable.
        unsafe { error.write(d) };
    }
    d.kind
}

/// Read a pointer and a length as a slice. A null pointer with length 0 is an empty slice.
///
/// # Safety
/// A non-null `p` points to `n` readable items that nobody writes during the call.
pub(crate) unsafe fn read<'a, X>(
    p: *const X,
    n: usize,
    name: &'static str,
) -> Result<&'a [X], Fail> {
    if n == 0 {
        return Ok(&[]);
    }
    if p.is_null() {
        return Err(Fail::Null(name));
    }
    // SAFETY: not null, and the caller promises `n` readable items.
    Ok(unsafe { core::slice::from_raw_parts(p, n) })
}

/// Read a pointer and a length as a mutable slice.
///
/// # Safety
/// A non-null `p` points to `n` writable items that nobody else uses during the call.
pub(crate) unsafe fn write<'a, X>(
    p: *mut X,
    n: usize,
    name: &'static str,
) -> Result<&'a mut [X], Fail> {
    if n == 0 {
        return Ok(&mut []);
    }
    if p.is_null() {
        return Err(Fail::Null(name));
    }
    // SAFETY: not null, and the caller promises `n` writable items.
    Ok(unsafe { core::slice::from_raw_parts_mut(p, n) })
}

/// A shape of `D` axes from a pointer.
///
/// # Safety
/// A non-null `p` points to `D` readable `usize`.
pub(crate) unsafe fn read_shape<const D: usize>(p: *const usize) -> Result<[usize; D], Fail> {
    // SAFETY: the same promise as `read`.
    let s = unsafe { read(p, D, "shape") }?;
    let mut out = [0; D];
    for (to, from) in out.iter_mut().zip(s) {
        *to = *from;
    }
    Ok(out)
}

/// The sign of the exponent: 0 is minus, 1 is plus.
pub(crate) fn sign(v: i32) -> Result<Sign, Fail> {
    match v {
        0 => Ok(Sign::Minus),
        1 => Ok(Sign::Plus),
        _ => Err(Fail::Invalid("sign", "must be 0 (minus) or 1 (plus)")),
    }
}

/// The order of the modes: 0 is rising, 1 is FFT order.
pub(crate) fn order(v: i32) -> Result<ModeOrder, Fail> {
    match v {
        0 => Ok(ModeOrder::Rising),
        1 => Ok(ModeOrder::Fft),
        _ => Err(Fail::Invalid("mode_order", "must be 0 (rising) or 1 (fft)")),
    }
}
