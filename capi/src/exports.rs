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
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
                ricemath_nufft::$f2_u(points, modes, shape, sd, s, eps, (out, variance), scratch)?;
                Ok(())
            })();
            done!(r, error)
        }
    };
}

macro_rules! targets_exports {
    ($t:ty, $d:literal, $scratch:ident, $nufft3:ident, $nufft3_u:ident) => {
        /// The scratch length of a type 3 transform.
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $scratch(
            points: *const $t,
            n_points: usize,
            targets: *const $t,
            n_targets: usize,
            eps: $t,
            out_len: *mut usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let points = rd!(points.cast::<[$t; $d]>(), n_points, "points");
                let targets = rd!(targets.cast::<[$t; $d]>(), n_targets, "targets");
                let to = wr!(out_len, 1, "out_len");
                let v = ricemath_nufft::nufft3_scratch_len(points, targets, eps)?;
                for x in to {
                    *x = v;
                }
                Ok(())
            })();
            done!(r, error)
        }

        /// Type 3 transform: from points to any target frequencies.
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nufft3(
            points: *const $t,
            n_points: usize,
            strengths: *const Complex<$t>,
            n_strengths: usize,
            targets: *const $t,
            n_targets: usize,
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
                let targets = rd!(targets.cast::<[$t; $d]>(), n_targets, "targets");
                let out = wr!(out, n_out, "out");
                let scratch = wr!(scratch, n_scratch, "scratch");
                let s = sign(sign_flag)?;
                ricemath_nufft::nufft3(points, strengths, targets, s, eps, out, scratch)?;
                Ok(())
            })();
            done!(r, error)
        }

        /// Type 3 transform with uncertainties.
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nufft3_u(
            points: *const $t,
            n_points: usize,
            strengths: *const Complex<$t>,
            n_strengths: usize,
            std_strengths: *const Complex<$t>,
            n_std_strengths: usize,
            std_points: *const $t,
            n_std_points: usize,
            targets: *const $t,
            n_targets: usize,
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
                let targets = rd!(targets.cast::<[$t; $d]>(), n_targets, "targets");
                let sd = GridStdDev {
                    strengths: rd!(std_strengths, n_std_strengths, "std_dev"),
                    points: rd!(std_points.cast::<[$t; $d]>(), n_std_points, "point_std_dev"),
                };
                let out = wr!(out, n_out, "out");
                let variance = wr!(variance, n_variance, "variance");
                let scratch = wr!(scratch, n_scratch, "scratch");
                let s = sign(sign_flag)?;
                ricemath_nufft::nufft3_u(
                    points,
                    strengths,
                    targets,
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

macro_rules! batch_exports {
    ($t:ty, $dim:literal, $nufft1:ident, $nufft2:ident, $nufft1_u:ident, $nufft2_u:ident) => {
        /// Type 1 transform of `count` vectors of strengths for the same points.
        /// `mode_order` is 0 (rising) or 1 (FFT order).
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nufft1(
            points: *const $t,
            n_points: usize,
            strengths: *const Complex<$t>,
            n_strengths: usize,
            count: usize,
            sign_flag: i32,
            eps: $t,
            mode_order: i32,
            out: *mut Complex<$t>,
            n_out: usize,
            order_buf: *mut usize,
            n_order: usize,
            scratch: *mut Complex<$t>,
            n_scratch: usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let points = rd!(points, n_points, "points");
                let strengths = rd!(strengths, n_strengths, "strengths");
                let setup = BatchSetup {
                    count,
                    sign: sign(sign_flag)?,
                    eps,
                    mode_order: order(mode_order)?,
                };
                let out = wr!(out, n_out, "out");
                let memory = Memory {
                    order: wr!(order_buf, n_order, "order"),
                    scratch: wr!(scratch, n_scratch, "scratch"),
                };
                ricemath_nufft::nufft1_batch(points, strengths, setup, out, memory)?;
                Ok(())
            })();
            done!(r, error)
        }

        /// Type 2 transform of `count` vectors of modes for the same points.
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $nufft2(
            points: *const $t,
            n_points: usize,
            modes: *const Complex<$t>,
            n_modes: usize,
            count: usize,
            sign_flag: i32,
            eps: $t,
            mode_order: i32,
            out: *mut Complex<$t>,
            n_out: usize,
            order_buf: *mut usize,
            n_order: usize,
            scratch: *mut Complex<$t>,
            n_scratch: usize,
            error: *mut RmNufftError,
        ) -> i32 {
            let r = (|| -> Result<(), Fail> {
                let points = rd!(points, n_points, "points");
                let modes = rd!(modes, n_modes, "modes");
                let setup = BatchSetup {
                    count,
                    sign: sign(sign_flag)?,
                    eps,
                    mode_order: order(mode_order)?,
                };
                let out = wr!(out, n_out, "out");
                let memory = Memory {
                    order: wr!(order_buf, n_order, "order"),
                    scratch: wr!(scratch, n_scratch, "scratch"),
                };
                ricemath_nufft::nufft2_batch(points, modes, setup, out, memory)?;
                Ok(())
            })();
            done!(r, error)
        }

        /// Type 1 batch with uncertainties.
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
            count: usize,
            sign_flag: i32,
            eps: $t,
            mode_order: i32,
            out: *mut Complex<$t>,
            n_out: usize,
            variance: *mut ComplexVariance<$t>,
            n_variance: usize,
            order_buf: *mut usize,
            n_order: usize,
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
                let setup = BatchSetup {
                    count,
                    sign: sign(sign_flag)?,
                    eps,
                    mode_order: order(mode_order)?,
                };
                let out = wr!(out, n_out, "out");
                let variance = wr!(variance, n_variance, "variance");
                let memory = Memory {
                    order: wr!(order_buf, n_order, "order"),
                    scratch: wr!(scratch, n_scratch, "scratch"),
                };
                ricemath_nufft::nufft1_batch_u(
                    points, strengths, sd, setup, out, variance, memory,
                )?;
                Ok(())
            })();
            done!(r, error)
        }

        /// Type 2 batch with uncertainties.
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their item counts.
        /// Input buffers must be initialized. Output and work buffers must be
        /// writable and must not overlap any other buffer. A non-null error
        /// pointer must be writable and must not overlap any buffer.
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
            count: usize,
            sign_flag: i32,
            eps: $t,
            mode_order: i32,
            out: *mut Complex<$t>,
            n_out: usize,
            variance: *mut ComplexVariance<$t>,
            n_variance: usize,
            order_buf: *mut usize,
            n_order: usize,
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
                let setup = BatchSetup {
                    count,
                    sign: sign(sign_flag)?,
                    eps,
                    mode_order: order(mode_order)?,
                };
                let out = wr!(out, n_out, "out");
                let variance = wr!(variance, n_variance, "variance");
                let memory = Memory {
                    order: wr!(order_buf, n_order, "order"),
                    scratch: wr!(scratch, n_scratch, "scratch"),
                };
                ricemath_nufft::nufft2_batch_u(points, modes, sd, setup, out, variance, memory)?;
                Ok(())
            })();
            done!(r, error)
        }
    };
}

line_exports!(
    f64,
    1,
    rm_nufft_nudft1_direct,
    rm_nufft_nudft1_direct_u,
    rm_nufft_nudft2_direct,
    rm_nufft_scratch_len,
    rm_nufft_nufft1,
    rm_nufft_nufft2,
    rm_nufft_nufft1_u,
    rm_nufft_nufft2_u,
    rm_nufft_polar
);
line_exports!(
    f32,
    1,
    rm_nufft_nudft1_direct_f32,
    rm_nufft_nudft1_direct_u_f32,
    rm_nufft_nudft2_direct_f32,
    rm_nufft_scratch_len_f32,
    rm_nufft_nufft1_f32,
    rm_nufft_nufft2_f32,
    rm_nufft_nufft1_u_f32,
    rm_nufft_nufft2_u_f32,
    rm_nufft_polar_f32
);
grid_exports!(
    f64,
    2,
    rm_nufft_grid_scratch_len_2d,
    rm_nufft_nufft1_2d,
    rm_nufft_nufft2_2d,
    rm_nufft_nufft1_2d_u,
    rm_nufft_nufft2_2d_u,
    nufft1_2d,
    nufft2_2d,
    nufft1_2d_u,
    nufft2_2d_u
);
grid_exports!(
    f32,
    2,
    rm_nufft_grid_scratch_len_2d_f32,
    rm_nufft_nufft1_2d_f32,
    rm_nufft_nufft2_2d_f32,
    rm_nufft_nufft1_2d_u_f32,
    rm_nufft_nufft2_2d_u_f32,
    nufft1_2d,
    nufft2_2d,
    nufft1_2d_u,
    nufft2_2d_u
);
grid_exports!(
    f64,
    3,
    rm_nufft_grid_scratch_len_3d,
    rm_nufft_nufft1_3d,
    rm_nufft_nufft2_3d,
    rm_nufft_nufft1_3d_u,
    rm_nufft_nufft2_3d_u,
    nufft1_3d,
    nufft2_3d,
    nufft1_3d_u,
    nufft2_3d_u
);
grid_exports!(
    f32,
    3,
    rm_nufft_grid_scratch_len_3d_f32,
    rm_nufft_nufft1_3d_f32,
    rm_nufft_nufft2_3d_f32,
    rm_nufft_nufft1_3d_u_f32,
    rm_nufft_nufft2_3d_u_f32,
    nufft1_3d,
    nufft2_3d,
    nufft1_3d_u,
    nufft2_3d_u
);
targets_exports!(
    f64,
    1,
    rm_nufft_nufft3_scratch_len_1d,
    rm_nufft_nufft3_1d,
    rm_nufft_nufft3_1d_u
);
targets_exports!(
    f32,
    1,
    rm_nufft_nufft3_scratch_len_1d_f32,
    rm_nufft_nufft3_1d_f32,
    rm_nufft_nufft3_1d_u_f32
);
targets_exports!(
    f64,
    2,
    rm_nufft_nufft3_scratch_len_2d,
    rm_nufft_nufft3_2d,
    rm_nufft_nufft3_2d_u
);
targets_exports!(
    f32,
    2,
    rm_nufft_nufft3_scratch_len_2d_f32,
    rm_nufft_nufft3_2d_f32,
    rm_nufft_nufft3_2d_u_f32
);
targets_exports!(
    f64,
    3,
    rm_nufft_nufft3_scratch_len_3d,
    rm_nufft_nufft3_3d,
    rm_nufft_nufft3_3d_u
);
targets_exports!(
    f32,
    3,
    rm_nufft_nufft3_scratch_len_3d_f32,
    rm_nufft_nufft3_3d_f32,
    rm_nufft_nufft3_3d_u_f32
);
batch_exports!(
    f64,
    1,
    rm_nufft_nufft1_batch,
    rm_nufft_nufft2_batch,
    rm_nufft_nufft1_batch_u,
    rm_nufft_nufft2_batch_u
);
batch_exports!(
    f32,
    1,
    rm_nufft_nufft1_batch_f32,
    rm_nufft_nufft2_batch_f32,
    rm_nufft_nufft1_batch_u_f32,
    rm_nufft_nufft2_batch_u_f32
);
