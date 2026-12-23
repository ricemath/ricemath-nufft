! Raw interfaces of every function of capi/include/ricemath_nufft.h. Made from the header; do not edit.
module ricemath_nufft_c
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer(c_int32_t), parameter, public :: RM_NUFFT_OK = 0, RM_NUFFT_INVALID_INPUT = 1, &
    RM_NUFFT_LENGTH = 2, RM_NUFFT_OVERFLOW = 3, RM_NUFFT_NULL_POINTER = 4, RM_NUFFT_INTERNAL = 5
  integer(c_int32_t), parameter, public :: RM_NUFFT_SIGN_MINUS = 0, RM_NUFFT_SIGN_PLUS = 1
  integer(c_int32_t), parameter, public :: RM_NUFFT_ORDER_RISING = 0, RM_NUFFT_ORDER_FFT = 1

  type, bind(C), public :: rm_nufft_error
    integer(c_int32_t) :: kind = 0
    character(kind=c_char) :: name(32) = c_null_char
    character(kind=c_char) :: reason(64) = c_null_char
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
  end type
  type, bind(C), public :: rm_nufft_complex
    real(c_double) :: re, im
  end type
  type, bind(C), public :: rm_nufft_complex_variance
    real(c_double) :: re, im, covariance
  end type
  type, bind(C), public :: rm_nufft_polar_value
    real(c_double) :: amplitude, amplitude_std_dev, phase, phase_std_dev
  end type
  type, bind(C), public :: rm_nufft_complex_f32
    real(c_float) :: re, im
  end type
  type, bind(C), public :: rm_nufft_complex_variance_f32
    real(c_float) :: re, im, covariance
  end type
  type, bind(C), public :: rm_nufft_polar_value_f32
    real(c_float) :: amplitude, amplitude_std_dev, phase, phase_std_dev
  end type


  public :: rm_nufft_nudft1_direct, &
    rm_nufft_nudft1_direct_u, &
    rm_nufft_nudft2_direct, &
    rm_nufft_scratch_len, &
    rm_nufft_nufft1, &
    rm_nufft_nufft2, &
    rm_nufft_nufft1_u, &
    rm_nufft_nufft2_u, &
    rm_nufft_polar, &
    rm_nufft_nudft1_direct_f32, &
    rm_nufft_nudft1_direct_u_f32, &
    rm_nufft_nudft2_direct_f32, &
    rm_nufft_scratch_len_f32, &
    rm_nufft_nufft1_f32, &
    rm_nufft_nufft2_f32, &
    rm_nufft_nufft1_u_f32, &
    rm_nufft_nufft2_u_f32, &
    rm_nufft_polar_f32, &
    rm_nufft_grid_scratch_len_2d, &
    rm_nufft_nufft1_2d, &
    rm_nufft_nufft2_2d, &
    rm_nufft_nufft1_2d_u, &
    rm_nufft_nufft2_2d_u, &
    rm_nufft_grid_scratch_len_2d_f32, &
    rm_nufft_nufft1_2d_f32, &
    rm_nufft_nufft2_2d_f32, &
    rm_nufft_nufft1_2d_u_f32, &
    rm_nufft_nufft2_2d_u_f32, &
    rm_nufft_grid_scratch_len_3d, &
    rm_nufft_nufft1_3d, &
    rm_nufft_nufft2_3d, &
    rm_nufft_nufft1_3d_u, &
    rm_nufft_nufft2_3d_u, &
    rm_nufft_grid_scratch_len_3d_f32, &
    rm_nufft_nufft1_3d_f32, &
    rm_nufft_nufft2_3d_f32, &
    rm_nufft_nufft1_3d_u_f32, &
    rm_nufft_nufft2_3d_u_f32, &
    rm_nufft_nufft3_scratch_len_1d, &
    rm_nufft_nufft3_1d, &
    rm_nufft_nufft3_1d_u, &
    rm_nufft_nufft3_scratch_len_1d_f32, &
    rm_nufft_nufft3_1d_f32, &
    rm_nufft_nufft3_1d_u_f32, &
    rm_nufft_nufft3_scratch_len_2d, &
    rm_nufft_nufft3_2d, &
    rm_nufft_nufft3_2d_u, &
    rm_nufft_nufft3_scratch_len_2d_f32, &
    rm_nufft_nufft3_2d_f32, &
    rm_nufft_nufft3_2d_u_f32, &
    rm_nufft_nufft3_scratch_len_3d, &
    rm_nufft_nufft3_3d, &
    rm_nufft_nufft3_3d_u, &
    rm_nufft_nufft3_scratch_len_3d_f32, &
    rm_nufft_nufft3_3d_f32, &
    rm_nufft_nufft3_3d_u_f32, &
    rm_nufft_nufft1_batch, &
    rm_nufft_nufft2_batch, &
    rm_nufft_nufft1_batch_u, &
    rm_nufft_nufft2_batch_u, &
    rm_nufft_nufft1_batch_f32, &
    rm_nufft_nufft2_batch_f32, &
    rm_nufft_nufft1_batch_u_f32, &
    rm_nufft_nufft2_batch_u_f32

  interface

    function rm_nufft_nudft1_direct(points, n_points, strengths, n_strengths, sign_flag, out, n_out, error) &
      bind(C, name="rm_nufft_nudft1_direct") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      integer(c_int32_t), value :: sign_flag
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nudft1_direct

    function rm_nufft_nudft1_direct_u(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, sign_flag, out, n_out, variance, n_variance, error) &
      bind(C, name="rm_nufft_nudft1_direct_u") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_double), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_double), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_int32_t), value :: sign_flag
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_double), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nudft1_direct_u

    function rm_nufft_nudft2_direct(points, n_points, modes, n_modes, sign_flag, out, n_out, error) &
      bind(C, name="rm_nufft_nudft2_direct") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      integer(c_int32_t), value :: sign_flag
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nudft2_direct

    function rm_nufft_scratch_len(n, eps, out_len, error) &
      bind(C, name="rm_nufft_scratch_len") result(status)
      import
      integer(c_int32_t) :: status
      integer(c_size_t), value :: n
      real(c_double), value :: eps
      integer(c_size_t), intent(out) :: out_len
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_scratch_len

    function rm_nufft_nufft1(points, n_points, strengths, n_strengths, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1

    function rm_nufft_nufft2(points, n_points, modes, n_modes, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2

    function rm_nufft_nufft1_u(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1_u") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_double), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_double), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_double), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1_u

    function rm_nufft_nufft2_u(points, n_points, modes, n_modes, std_strengths, n_std_strengths, std_points, n_std_points, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2_u") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      complex(c_double), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_double), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_double), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2_u

    function rm_nufft_polar(val, variance, out, error) &
      bind(C, name="rm_nufft_polar") result(status)
      import
      integer(c_int32_t) :: status
      type(rm_nufft_complex), value :: val
      type(rm_nufft_complex_variance), value :: variance
      type(rm_nufft_polar_value), intent(inout) :: out(*)
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_polar

    function rm_nufft_nudft1_direct_f32(points, n_points, strengths, n_strengths, sign_flag, out, n_out, error) &
      bind(C, name="rm_nufft_nudft1_direct_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      integer(c_int32_t), value :: sign_flag
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nudft1_direct_f32

    function rm_nufft_nudft1_direct_u_f32(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, sign_flag, out, n_out, variance, n_variance, error) &
      bind(C, name="rm_nufft_nudft1_direct_u_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_float), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_float), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_int32_t), value :: sign_flag
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_float), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nudft1_direct_u_f32

    function rm_nufft_nudft2_direct_f32(points, n_points, modes, n_modes, sign_flag, out, n_out, error) &
      bind(C, name="rm_nufft_nudft2_direct_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      integer(c_int32_t), value :: sign_flag
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nudft2_direct_f32

    function rm_nufft_scratch_len_f32(n, eps, out_len, error) &
      bind(C, name="rm_nufft_scratch_len_f32") result(status)
      import
      integer(c_int32_t) :: status
      integer(c_size_t), value :: n
      real(c_float), value :: eps
      integer(c_size_t), intent(out) :: out_len
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_scratch_len_f32

    function rm_nufft_nufft1_f32(points, n_points, strengths, n_strengths, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1_f32

    function rm_nufft_nufft2_f32(points, n_points, modes, n_modes, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2_f32

    function rm_nufft_nufft1_u_f32(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1_u_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_float), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_float), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_float), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1_u_f32

    function rm_nufft_nufft2_u_f32(points, n_points, modes, n_modes, std_strengths, n_std_strengths, std_points, n_std_points, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2_u_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      complex(c_float), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_float), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_float), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2_u_f32

    function rm_nufft_polar_f32(val, variance, out, error) &
      bind(C, name="rm_nufft_polar_f32") result(status)
      import
      integer(c_int32_t) :: status
      type(rm_nufft_complex_f32), value :: val
      type(rm_nufft_complex_variance_f32), value :: variance
      type(rm_nufft_polar_value_f32), intent(inout) :: out(*)
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_polar_f32

    function rm_nufft_grid_scratch_len_2d(shape, eps, out_len, error) &
      bind(C, name="rm_nufft_grid_scratch_len_2d") result(status)
      import
      integer(c_int32_t) :: status
      integer(c_size_t), intent(in) :: shape(*)
      real(c_double), value :: eps
      integer(c_size_t), intent(out) :: out_len
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_grid_scratch_len_2d

    function rm_nufft_nufft1_2d(points, n_points, strengths, n_strengths, shape, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1_2d") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1_2d

    function rm_nufft_nufft2_2d(points, n_points, modes, n_modes, shape, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2_2d") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2_2d

    function rm_nufft_nufft1_2d_u(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, shape, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1_2d_u") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_double), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_double), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_double), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1_2d_u

    function rm_nufft_nufft2_2d_u(points, n_points, modes, n_modes, std_strengths, n_std_strengths, std_points, n_std_points, shape, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2_2d_u") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      complex(c_double), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_double), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_double), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2_2d_u

    function rm_nufft_grid_scratch_len_2d_f32(shape, eps, out_len, error) &
      bind(C, name="rm_nufft_grid_scratch_len_2d_f32") result(status)
      import
      integer(c_int32_t) :: status
      integer(c_size_t), intent(in) :: shape(*)
      real(c_float), value :: eps
      integer(c_size_t), intent(out) :: out_len
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_grid_scratch_len_2d_f32

    function rm_nufft_nufft1_2d_f32(points, n_points, strengths, n_strengths, shape, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1_2d_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1_2d_f32

    function rm_nufft_nufft2_2d_f32(points, n_points, modes, n_modes, shape, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2_2d_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2_2d_f32

    function rm_nufft_nufft1_2d_u_f32(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, shape, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1_2d_u_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_float), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_float), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_float), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1_2d_u_f32

    function rm_nufft_nufft2_2d_u_f32(points, n_points, modes, n_modes, std_strengths, n_std_strengths, std_points, n_std_points, shape, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2_2d_u_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      complex(c_float), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_float), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_float), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2_2d_u_f32

    function rm_nufft_grid_scratch_len_3d(shape, eps, out_len, error) &
      bind(C, name="rm_nufft_grid_scratch_len_3d") result(status)
      import
      integer(c_int32_t) :: status
      integer(c_size_t), intent(in) :: shape(*)
      real(c_double), value :: eps
      integer(c_size_t), intent(out) :: out_len
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_grid_scratch_len_3d

    function rm_nufft_nufft1_3d(points, n_points, strengths, n_strengths, shape, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1_3d") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1_3d

    function rm_nufft_nufft2_3d(points, n_points, modes, n_modes, shape, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2_3d") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2_3d

    function rm_nufft_nufft1_3d_u(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, shape, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1_3d_u") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_double), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_double), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_double), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1_3d_u

    function rm_nufft_nufft2_3d_u(points, n_points, modes, n_modes, std_strengths, n_std_strengths, std_points, n_std_points, shape, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2_3d_u") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      complex(c_double), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_double), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_double), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2_3d_u

    function rm_nufft_grid_scratch_len_3d_f32(shape, eps, out_len, error) &
      bind(C, name="rm_nufft_grid_scratch_len_3d_f32") result(status)
      import
      integer(c_int32_t) :: status
      integer(c_size_t), intent(in) :: shape(*)
      real(c_float), value :: eps
      integer(c_size_t), intent(out) :: out_len
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_grid_scratch_len_3d_f32

    function rm_nufft_nufft1_3d_f32(points, n_points, strengths, n_strengths, shape, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1_3d_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1_3d_f32

    function rm_nufft_nufft2_3d_f32(points, n_points, modes, n_modes, shape, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2_3d_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2_3d_f32

    function rm_nufft_nufft1_3d_u_f32(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, shape, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1_3d_u_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_float), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_float), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_float), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1_3d_u_f32

    function rm_nufft_nufft2_3d_u_f32(points, n_points, modes, n_modes, std_strengths, n_std_strengths, std_points, n_std_points, shape, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2_3d_u_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      complex(c_float), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_float), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_size_t), intent(in) :: shape(*)
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_float), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2_3d_u_f32

    function rm_nufft_nufft3_scratch_len_1d(points, n_points, targets, n_targets, eps, out_len, error) &
      bind(C, name="rm_nufft_nufft3_scratch_len_1d") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      real(c_double), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      real(c_double), value :: eps
      integer(c_size_t), intent(out) :: out_len
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_scratch_len_1d

    function rm_nufft_nufft3_1d(points, n_points, strengths, n_strengths, targets, n_targets, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft3_1d") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      real(c_double), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_1d

    function rm_nufft_nufft3_1d_u(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, targets, n_targets, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft3_1d_u") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_double), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_double), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      real(c_double), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_double), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_1d_u

    function rm_nufft_nufft3_scratch_len_1d_f32(points, n_points, targets, n_targets, eps, out_len, error) &
      bind(C, name="rm_nufft_nufft3_scratch_len_1d_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      real(c_float), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      real(c_float), value :: eps
      integer(c_size_t), intent(out) :: out_len
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_scratch_len_1d_f32

    function rm_nufft_nufft3_1d_f32(points, n_points, strengths, n_strengths, targets, n_targets, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft3_1d_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      real(c_float), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_1d_f32

    function rm_nufft_nufft3_1d_u_f32(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, targets, n_targets, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft3_1d_u_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_float), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_float), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      real(c_float), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_float), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_1d_u_f32

    function rm_nufft_nufft3_scratch_len_2d(points, n_points, targets, n_targets, eps, out_len, error) &
      bind(C, name="rm_nufft_nufft3_scratch_len_2d") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      real(c_double), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      real(c_double), value :: eps
      integer(c_size_t), intent(out) :: out_len
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_scratch_len_2d

    function rm_nufft_nufft3_2d(points, n_points, strengths, n_strengths, targets, n_targets, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft3_2d") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      real(c_double), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_2d

    function rm_nufft_nufft3_2d_u(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, targets, n_targets, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft3_2d_u") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_double), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_double), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      real(c_double), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_double), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_2d_u

    function rm_nufft_nufft3_scratch_len_2d_f32(points, n_points, targets, n_targets, eps, out_len, error) &
      bind(C, name="rm_nufft_nufft3_scratch_len_2d_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      real(c_float), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      real(c_float), value :: eps
      integer(c_size_t), intent(out) :: out_len
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_scratch_len_2d_f32

    function rm_nufft_nufft3_2d_f32(points, n_points, strengths, n_strengths, targets, n_targets, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft3_2d_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      real(c_float), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_2d_f32

    function rm_nufft_nufft3_2d_u_f32(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, targets, n_targets, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft3_2d_u_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_float), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_float), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      real(c_float), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_float), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_2d_u_f32

    function rm_nufft_nufft3_scratch_len_3d(points, n_points, targets, n_targets, eps, out_len, error) &
      bind(C, name="rm_nufft_nufft3_scratch_len_3d") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      real(c_double), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      real(c_double), value :: eps
      integer(c_size_t), intent(out) :: out_len
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_scratch_len_3d

    function rm_nufft_nufft3_3d(points, n_points, strengths, n_strengths, targets, n_targets, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft3_3d") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      real(c_double), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_3d

    function rm_nufft_nufft3_3d_u(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, targets, n_targets, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft3_3d_u") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_double), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_double), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      real(c_double), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_double), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_3d_u

    function rm_nufft_nufft3_scratch_len_3d_f32(points, n_points, targets, n_targets, eps, out_len, error) &
      bind(C, name="rm_nufft_nufft3_scratch_len_3d_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      real(c_float), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      real(c_float), value :: eps
      integer(c_size_t), intent(out) :: out_len
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_scratch_len_3d_f32

    function rm_nufft_nufft3_3d_f32(points, n_points, strengths, n_strengths, targets, n_targets, sign_flag, eps, out, n_out, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft3_3d_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      real(c_float), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_3d_f32

    function rm_nufft_nufft3_3d_u_f32(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, targets, n_targets, sign_flag, eps, out, n_out, variance, n_variance, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft3_3d_u_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_float), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_float), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      real(c_float), intent(in) :: targets(*)
      integer(c_size_t), value :: n_targets
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_float), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft3_3d_u_f32

    function rm_nufft_nufft1_batch(points, n_points, strengths, n_strengths, count, sign_flag, eps, mode_order, out, n_out, order_buf, n_order, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1_batch") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      integer(c_size_t), value :: count
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      integer(c_int32_t), value :: mode_order
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      integer(c_size_t), intent(inout) :: order_buf(*)
      integer(c_size_t), value :: n_order
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1_batch

    function rm_nufft_nufft2_batch(points, n_points, modes, n_modes, count, sign_flag, eps, mode_order, out, n_out, order_buf, n_order, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2_batch") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      integer(c_size_t), value :: count
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      integer(c_int32_t), value :: mode_order
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      integer(c_size_t), intent(inout) :: order_buf(*)
      integer(c_size_t), value :: n_order
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2_batch

    function rm_nufft_nufft1_batch_u(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, count, sign_flag, eps, mode_order, out, n_out, variance, n_variance, order_buf, n_order, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1_batch_u") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_double), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_double), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_size_t), value :: count
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      integer(c_int32_t), value :: mode_order
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_double), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      integer(c_size_t), intent(inout) :: order_buf(*)
      integer(c_size_t), value :: n_order
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1_batch_u

    function rm_nufft_nufft2_batch_u(points, n_points, modes, n_modes, std_strengths, n_std_strengths, std_points, n_std_points, count, sign_flag, eps, mode_order, out, n_out, variance, n_variance, order_buf, n_order, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2_batch_u") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_double), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      complex(c_double), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_double), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_size_t), value :: count
      integer(c_int32_t), value :: sign_flag
      real(c_double), value :: eps
      integer(c_int32_t), value :: mode_order
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_double), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      integer(c_size_t), intent(inout) :: order_buf(*)
      integer(c_size_t), value :: n_order
      complex(c_double), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2_batch_u

    function rm_nufft_nufft1_batch_f32(points, n_points, strengths, n_strengths, count, sign_flag, eps, mode_order, out, n_out, order_buf, n_order, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1_batch_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      integer(c_size_t), value :: count
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      integer(c_int32_t), value :: mode_order
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      integer(c_size_t), intent(inout) :: order_buf(*)
      integer(c_size_t), value :: n_order
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1_batch_f32

    function rm_nufft_nufft2_batch_f32(points, n_points, modes, n_modes, count, sign_flag, eps, mode_order, out, n_out, order_buf, n_order, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2_batch_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      integer(c_size_t), value :: count
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      integer(c_int32_t), value :: mode_order
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      integer(c_size_t), intent(inout) :: order_buf(*)
      integer(c_size_t), value :: n_order
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2_batch_f32

    function rm_nufft_nufft1_batch_u_f32(points, n_points, strengths, n_strengths, std_strengths, n_std_strengths, std_points, n_std_points, count, sign_flag, eps, mode_order, out, n_out, variance, n_variance, order_buf, n_order, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft1_batch_u_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: strengths(*)
      integer(c_size_t), value :: n_strengths
      complex(c_float), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_float), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_size_t), value :: count
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      integer(c_int32_t), value :: mode_order
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_float), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      integer(c_size_t), intent(inout) :: order_buf(*)
      integer(c_size_t), value :: n_order
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft1_batch_u_f32

    function rm_nufft_nufft2_batch_u_f32(points, n_points, modes, n_modes, std_strengths, n_std_strengths, std_points, n_std_points, count, sign_flag, eps, mode_order, out, n_out, variance, n_variance, order_buf, n_order, scratch, n_scratch, error) &
      bind(C, name="rm_nufft_nufft2_batch_u_f32") result(status)
      import
      integer(c_int32_t) :: status
      real(c_float), intent(in) :: points(*)
      integer(c_size_t), value :: n_points
      complex(c_float), intent(in) :: modes(*)
      integer(c_size_t), value :: n_modes
      complex(c_float), intent(in) :: std_strengths(*)
      integer(c_size_t), value :: n_std_strengths
      real(c_float), intent(in) :: std_points(*)
      integer(c_size_t), value :: n_std_points
      integer(c_size_t), value :: count
      integer(c_int32_t), value :: sign_flag
      real(c_float), value :: eps
      integer(c_int32_t), value :: mode_order
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: n_out
      real(c_float), intent(inout) :: variance(*)
      integer(c_size_t), value :: n_variance
      integer(c_size_t), intent(inout) :: order_buf(*)
      integer(c_size_t), value :: n_order
      complex(c_float), intent(inout) :: scratch(*)
      integer(c_size_t), value :: n_scratch
      type(rm_nufft_error), intent(inout) :: error
    end function rm_nufft_nufft2_batch_u_f32

  end interface
end module ricemath_nufft_c
