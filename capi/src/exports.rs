//! The exported functions. `tools/gen_capi.py` reads the `fn $name(` lines of each macro and
//! the macro calls at the end of this file. Keep one parameter on each line of a signature.
//! Each macro call is: type, number of axes (1 when it does not matter), then the names.

use crate::support::{Fail, RmNufftError, finish, order, read, read_shape, sign, write};
use ricemath_nufft::{
    BatchSetup, Complex, ComplexVariance, GridStdDev, InputStdDev, Memory, Polar,
};

macro_rules! rd {
    ($p:expr, $n:expr, $name:expr) => {
        // SAFETY: the C contract in the header: a non-null pointer has this many readable items.
        unsafe { read($p, $n, $name) }?
    };
}
macro_rules! wr {
    ($p:expr, $n:expr, $name:expr) => {
        // SAFETY: the C contract in the header: a non-null pointer has this many writable items.
        unsafe { write($p, $n, $name) }?
    };
}
macro_rules! done {
    ($r:expr, $error:expr) => {
        // SAFETY: the C contract in the header: `error` is null or writable.
        unsafe { finish($r, $error) }
    };
}

macro_rules! line_exports {
    ($t:ty, $dim:literal, $nudft1:ident, $nudft1_u:ident, $nudft2:ident, $scratch:ident,
     $nufft1:ident, $nufft2:ident, $nufft1_u:ident, $nufft2_u:ident, $polar:ident) => {
        /// Type 1 sum by its definition.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nudft1(
            points: *const $t,
            n_points: usize,
            strengths: *const Complex<$t>,
            n_strengths: usize,
            sign_flag: i32,
            out: *mut Complex<$t>,
            n_out: usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let points = rd!(points, n_points, "points");
                let strengths = rd!(strengths, n_strengths, "strengths");
                let out = wr!(out, n_out, "out");
                ricemath_nufft::nudft1_direct(points, strengths, sign(sign_flag)?, out)?;
                Ok(())
            })();
            done!(r, error)
        }

        /// Type 1 sum by its definition, with uncertainties.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nudft1_u(
            points: *const $t,
            n_points: usize,
            strengths: *const Complex<$t>,
            n_strengths: usize,
            std_strengths: *const Complex<$t>,
            n_std_strengths: usize,
            std_points: *const $t,
            n_std_points: usize,
            sign_flag: i32,
            out: *mut Complex<$t>,
            n_out: usize,
            variance: *mut ComplexVariance<$t>,
            n_variance: usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let points = rd!(points, n_points, "points");
                let strengths = rd!(strengths, n_strengths, "strengths");
                let sd = InputStdDev {
                    strengths: rd!(std_strengths, n_std_strengths, "std_dev"),
                    points: rd!(std_points, n_std_points, "point_std_dev"),
                };
                let out = wr!(out, n_out, "out");
                let variance = wr!(variance, n_variance, "variance");
                ricemath_nufft::nudft1_direct_u(
                    points,
                    strengths,
                    sd,
                    sign(sign_flag)?,
                    out,
                    variance,
                )?;
                Ok(())
            })();
            done!(r, error)
        }

        /// Type 2 sum by its definition.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nudft2(
            points: *const $t,
            n_points: usize,
            modes: *const Complex<$t>,
            n_modes: usize,
            sign_flag: i32,
            out: *mut Complex<$t>,
            n_out: usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let points = rd!(points, n_points, "points");
                let modes = rd!(modes, n_modes, "modes");
                let out = wr!(out, n_out, "out");
                ricemath_nufft::nudft2_direct(points, modes, sign(sign_flag)?, out)?;
                Ok(())
            })();
            done!(r, error)
        }

        /// The scratch length for `n` modes.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $scratch(
            n: usize,
            eps: $t,
            out_len: *mut usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let to = wr!(out_len, 1, "out_len");
                let v = ricemath_nufft::nufft_scratch_len(n, eps)?;
                for x in to {
                    *x = v;
                }
                Ok(())
            })();
            done!(r, error)
        }

        /// Fast type 1 transform.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nufft1(
            points: *const $t,
            n_points: usize,
            strengths: *const Complex<$t>,
            n_strengths: usize,
            sign_flag: i32,
            eps: $t,
            out: *mut Complex<$t>,
            n_out: usize,
            scratch: *mut Complex<$t>,
            n_scratch: usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let points = rd!(points, n_points, "points");
                let strengths = rd!(strengths, n_strengths, "strengths");
                let out = wr!(out, n_out, "out");
                let scratch = wr!(scratch, n_scratch, "scratch");
                ricemath_nufft::nufft1(points, strengths, sign(sign_flag)?, eps, out, scratch)?;
                Ok(())
            })();
            done!(r, error)
        }

        /// Fast type 2 transform.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nufft2(
            points: *const $t,
            n_points: usize,
            modes: *const Complex<$t>,
            n_modes: usize,
            sign_flag: i32,
            eps: $t,
            out: *mut Complex<$t>,
            n_out: usize,
            scratch: *mut Complex<$t>,
            n_scratch: usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let points = rd!(points, n_points, "points");
                let modes = rd!(modes, n_modes, "modes");
                let out = wr!(out, n_out, "out");
                let scratch = wr!(scratch, n_scratch, "scratch");
                ricemath_nufft::nufft2(points, modes, sign(sign_flag)?, eps, out, scratch)?;
                Ok(())
            })();
            done!(r, error)
        }

        /// Fast type 1 transform, with uncertainties.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nufft1_u(
            points: *const $t,
            n_points: usize,
            strengths: *const Complex<$t>,
            n_strengths: usize,
            std_strengths: *const Complex<$t>,
            n_std_strengths: usize,
            std_points: *const $t,
            n_std_points: usize,
            sign_flag: i32,
            eps: $t,
            out: *mut Complex<$t>,
            n_out: usize,
            variance: *mut ComplexVariance<$t>,
            n_variance: usize,
            scratch: *mut Complex<$t>,
            n_scratch: usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let points = rd!(points, n_points, "points");
                let strengths = rd!(strengths, n_strengths, "strengths");
                let sd = InputStdDev {
                    strengths: rd!(std_strengths, n_std_strengths, "std_dev"),
                    points: rd!(std_points, n_std_points, "point_std_dev"),
                };
                let out = wr!(out, n_out, "out");
                let variance = wr!(variance, n_variance, "variance");
                let scratch = wr!(scratch, n_scratch, "scratch");
                ricemath_nufft::nufft1_u(
                    points,
                    strengths,
                    sd,
                    sign(sign_flag)?,
                    eps,
                    out,
                    variance,
                    scratch,
                )?;
                Ok(())
            })();
            done!(r, error)
        }

        /// Fast type 2 transform, with uncertainties.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nufft2_u(
            points: *const $t,
            n_points: usize,
            modes: *const Complex<$t>,
            n_modes: usize,
            std_strengths: *const Complex<$t>,
            n_std_strengths: usize,
            std_points: *const $t,
            n_std_points: usize,
            sign_flag: i32,
            eps: $t,
            out: *mut Complex<$t>,
            n_out: usize,
            variance: *mut ComplexVariance<$t>,
            n_variance: usize,
            scratch: *mut Complex<$t>,
            n_scratch: usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let points = rd!(points, n_points, "points");
                let modes = rd!(modes, n_modes, "modes");
                let sd = InputStdDev {
                    strengths: rd!(std_strengths, n_std_strengths, "std_dev"),
                    points: rd!(std_points, n_std_points, "point_std_dev"),
                };
                let out = wr!(out, n_out, "out");
                let variance = wr!(variance, n_variance, "variance");
                let scratch = wr!(scratch, n_scratch, "scratch");
                ricemath_nufft::nufft2_u(
                    points,
                    modes,
                    sd,
                    sign(sign_flag)?,
                    eps,
                    out,
                    variance,
                    scratch,
                )?;
                Ok(())
            })();
            done!(r, error)
        }

        /// Amplitude and phase with their standard uncertainties.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $polar(
            value: Complex<$t>,
            variance: ComplexVariance<$t>,
            out: *mut Polar<$t>,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let to = wr!(out, 1, "out");
                let p = ricemath_nufft::polar(value, variance)?;
                for x in to {
                    *x = p;
                }
                Ok(())
            })();
            done!(r, error)
        }
    };
}

macro_rules! grid_exports {
    ($t:ty, $d:literal, $scratch:ident, $nufft1:ident, $nufft2:ident, $nufft1_u:ident,
     $nufft2_u:ident,
     $f1:ident, $f2:ident, $f1_u:ident, $f2_u:ident) => {
        /// The scratch length of a grid transform. `shape` has the axis sizes.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $scratch(
            shape: *const usize,
            eps: $t,
            out_len: *mut usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                // SAFETY: the C contract: `shape` has the axis sizes.
                let shape = unsafe { read_shape::<$d>(shape) }?;
                let to = wr!(out_len, 1, "out_len");
                let v = ricemath_nufft::nufft_grid_scratch_len(shape, eps)?;
                for x in to {
                    *x = v;
                }
                Ok(())
            })();
            done!(r, error)
        }

        /// Grid type 1 transform. `points` has `n_points` rows of one value for each axis.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nufft1(
            points: *const $t,
            n_points: usize,
            strengths: *const Complex<$t>,
            n_strengths: usize,
            shape: *const usize,
            sign_flag: i32,
            eps: $t,
            out: *mut Complex<$t>,
            n_out: usize,
            scratch: *mut Complex<$t>,
            n_scratch: usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let points = rd!(points.cast::<[$t; $d]>(), n_points, "points");
                let strengths = rd!(strengths, n_strengths, "strengths");
                // SAFETY: the C contract: `shape` has the axis sizes.
                let shape = unsafe { read_shape::<$d>(shape) }?;
                let out = wr!(out, n_out, "out");
                let scratch = wr!(scratch, n_scratch, "scratch");
                let s = sign(sign_flag)?;
                ricemath_nufft::$f1(points, strengths, shape, s, eps, out, scratch)?;
                Ok(())
            })();
            done!(r, error)
        }

        /// Grid type 2 transform.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nufft2(
            points: *const $t,
            n_points: usize,
            modes: *const Complex<$t>,
            n_modes: usize,
            shape: *const usize,
            sign_flag: i32,
            eps: $t,
            out: *mut Complex<$t>,
            n_out: usize,
            scratch: *mut Complex<$t>,
            n_scratch: usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let points = rd!(points.cast::<[$t; $d]>(), n_points, "points");
                let modes = rd!(modes, n_modes, "modes");
                // SAFETY: the C contract: `shape` has the axis sizes.
                let shape = unsafe { read_shape::<$d>(shape) }?;
                let out = wr!(out, n_out, "out");
                let scratch = wr!(scratch, n_scratch, "scratch");
                let s = sign(sign_flag)?;
                ricemath_nufft::$f2(points, modes, shape, s, eps, out, scratch)?;
                Ok(())
            })();
            done!(r, error)
        }

        /// Grid type 1 transform with uncertainties.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nufft1_u(
            points: *const $t,
            n_points: usize,
            strengths: *const Complex<$t>,
            n_strengths: usize,
            std_strengths: *const Complex<$t>,
            n_std_strengths: usize,
            std_points: *const $t,
            n_std_points: usize,
            shape: *const usize,
            sign_flag: i32,
            eps: $t,
            out: *mut Complex<$t>,
            n_out: usize,
            variance: *mut ComplexVariance<$t>,
            n_variance: usize,
            scratch: *mut Complex<$t>,
            n_scratch: usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let points = rd!(points.cast::<[$t; $d]>(), n_points, "points");
                let strengths = rd!(strengths, n_strengths, "strengths");
                let sd = GridStdDev {
                    strengths: rd!(std_strengths, n_std_strengths, "std_dev"),
                    points: rd!(std_points.cast::<[$t; $d]>(), n_std_points, "point_std_dev"),
                };
                // SAFETY: the C contract: `shape` has the axis sizes.
                let shape = unsafe { read_shape::<$d>(shape) }?;
                let out = wr!(out, n_out, "out");
                let variance = wr!(variance, n_variance, "variance");
                let scratch = wr!(scratch, n_scratch, "scratch");
                let s = sign(sign_flag)?;
                ricemath_nufft::$f1_u(
                    points,
                    strengths,
                    shape,
                    sd,
                    s,
                    eps,
                    (out, variance),
                    scratch,
                )?;
                Ok(())
            })();
            done!(r, error)
        }

        /// Grid type 2 transform with uncertainties.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nufft2_u(
            points: *const $t,
            n_points: usize,
            modes: *const Complex<$t>,
            n_modes: usize,
            std_strengths: *const Complex<$t>,
            n_std_strengths: usize,
            std_points: *const $t,
            n_std_points: usize,
            shape: *const usize,
            sign_flag: i32,
            eps: $t,
            out: *mut Complex<$t>,
            n_out: usize,
            variance: *mut ComplexVariance<$t>,
            n_variance: usize,
            scratch: *mut Complex<$t>,
            n_scratch: usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let points = rd!(points.cast::<[$t; $d]>(), n_points, "points");
                let modes = rd!(modes, n_modes, "modes");
                let sd = GridStdDev {
                    strengths: rd!(std_strengths, n_std_strengths, "std_dev"),
                    points: rd!(std_points.cast::<[$t; $d]>(), n_std_points, "point_std_dev"),
                };
                // SAFETY: the C contract: `shape` has the axis sizes.
                let shape = unsafe { read_shape::<$d>(shape) }?;
                let out = wr!(out, n_out, "out");
                let variance = wr!(variance, n_variance, "variance");
                let scratch = wr!(scratch, n_scratch, "scratch");
                let s = sign(sign_flag)?;
                ricemath_nufft::$f2_u(
                    points,
                    modes,
                    shape,
                    sd,
                    s,
                    eps,
                    (out, variance),
                    scratch,
                )?;
                Ok(())
            })();
            done!(r, error)
        }
    };
}
