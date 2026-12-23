! Fortran interface of the ricemath-nufft C library. Points are in radians.
! Made by fortran/tools/gen_fortran.py from capi/include/ricemath_nufft.h. Use the generic names.
module ricemath_nufft
  use, intrinsic :: iso_c_binding
  use ricemath_nufft_c
  implicit none
  private
  integer, parameter, public :: dp = c_double, sp = c_float
  public :: rm_nufft_error, nufft_error_text
  public :: RM_NUFFT_OK, RM_NUFFT_INVALID_INPUT, RM_NUFFT_LENGTH, RM_NUFFT_OVERFLOW
  public :: RM_NUFFT_NULL_POINTER, RM_NUFFT_INTERNAL, RM_NUFFT_ORDER_RISING, RM_NUFFT_ORDER_FFT
  public :: nudft1_direct
  interface nudft1_direct
    module procedure nudft1_direct_dp, nudft1_direct_sp
  end interface nudft1_direct
  public :: nudft2_direct
  interface nudft2_direct
    module procedure nudft2_direct_dp, nudft2_direct_sp
  end interface nudft2_direct
  public :: nufft1
  interface nufft1
    module procedure nufft1_dp, nufft1_sp
  end interface nufft1
  public :: nufft2
  interface nufft2
    module procedure nufft2_dp, nufft2_sp
  end interface nufft2
  public :: nufft1_2d
  interface nufft1_2d
    module procedure nufft1_2d_dp, nufft1_2d_sp
  end interface nufft1_2d
  public :: nufft2_2d
  interface nufft2_2d
    module procedure nufft2_2d_dp, nufft2_2d_sp
  end interface nufft2_2d
  public :: nufft1_3d
  interface nufft1_3d
    module procedure nufft1_3d_dp, nufft1_3d_sp
  end interface nufft1_3d
  public :: nufft2_3d
  interface nufft2_3d
    module procedure nufft2_3d_dp, nufft2_3d_sp
  end interface nufft2_3d
  public :: nufft3_1d
  interface nufft3_1d
    module procedure nufft3_1d_dp, nufft3_1d_sp
  end interface nufft3_1d
  public :: nufft3_2d
  interface nufft3_2d
    module procedure nufft3_2d_dp, nufft3_2d_sp
  end interface nufft3_2d
  public :: nufft3_3d
  interface nufft3_3d
    module procedure nufft3_3d_dp, nufft3_3d_sp
  end interface nufft3_3d
  public :: nufft1_batch
  interface nufft1_batch
    module procedure nufft1_batch_dp, nufft1_batch_sp
  end interface nufft1_batch
  public :: nufft2_batch
  interface nufft2_batch
    module procedure nufft2_batch_dp, nufft2_batch_sp
  end interface nufft2_batch
  public :: nufft_scratch_len
  interface nufft_scratch_len
    module procedure nufft_scratch_len_dp, nufft_scratch_len_sp
  end interface nufft_scratch_len
  public :: nufft_grid_scratch_len
  interface nufft_grid_scratch_len
    module procedure nufft_grid_scratch_len_dp, nufft_grid_scratch_len_sp
  end interface nufft_grid_scratch_len
  public :: polar
  interface polar
    module procedure polar_dp, polar_sp
  end interface polar

contains

  function nufft_error_text(error) result(text)
    type(rm_nufft_error), intent(in) :: error
    character(len=:), allocatable :: text
    character(len=100) :: buf
    integer :: i, k
    buf = ' '
    k = 0
    do i = 1, 32
      if (error%name(i) == c_null_char) exit
      k = k + 1
      buf(k:k) = error%name(i)
    end do
    if (k > 0) then
      buf(k + 1:k + 2) = ': '
      k = k + 2
    end if
    do i = 1, 64
      if (error%reason(i) == c_null_char) exit
      k = k + 1
      buf(k:k) = error%reason(i)
    end do
    text = buf(1:k)
  end function nufft_error_text

  subroutine fail(err, kind, name, reason, expected, found)
    type(rm_nufft_error), intent(inout) :: err
    integer(c_int32_t), intent(in) :: kind
    character(len=*), intent(in) :: name, reason
    integer(c_int64_t), intent(in), optional :: expected, found
    integer :: i
    err%kind = kind
    err%name = c_null_char
    err%reason = c_null_char
    do i = 1, min(len(name), 31)
      err%name(i) = name(i:i)
    end do
    do i = 1, min(len(reason), 63)
      err%reason(i) = reason(i:i)
    end do
    if (present(expected)) err%expected = expected
    if (present(found)) err%found = found
  end subroutine fail

  subroutine set_status(err, st)
    type(rm_nufft_error), intent(inout) :: err
    integer(c_int32_t), intent(in) :: st
    if (err%kind == 0) err%kind = st
  end subroutine set_status

  subroutine nudft1_direct_dp(points, strengths, out, status, sign, std_strengths, std_points, variance, error)
    real(dp), intent(in) :: points(:)
    complex(dp), intent(in) :: strengths(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    complex(dp), intent(in), optional :: std_strengths(:)
    real(dp), intent(in), optional :: std_points(:)
    real(dp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(dp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(dp), allocatable :: scratch(:), zs(:)
    real(dp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-6_dp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    npt = int(size(points), c_size_t)
    nval = int(size(strengths), c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nudft1_direct_u(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), sg, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), err)
    else
      st = rm_nufft_nudft1_direct(points, npt, strengths, nval, sg, out, int(size(out), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nudft1_direct_dp

  subroutine nudft1_direct_sp(points, strengths, out, status, sign, std_strengths, std_points, variance, error)
    real(sp), intent(in) :: points(:)
    complex(sp), intent(in) :: strengths(:)
    complex(sp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    complex(sp), intent(in), optional :: std_strengths(:)
    real(sp), intent(in), optional :: std_points(:)
    real(sp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(sp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(sp), allocatable :: scratch(:), zs(:)
    real(sp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-4_sp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    npt = int(size(points), c_size_t)
    nval = int(size(strengths), c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nudft1_direct_u_f32(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), sg, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), err)
    else
      st = rm_nufft_nudft1_direct_f32(points, npt, strengths, nval, sg, out, int(size(out), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nudft1_direct_sp

  subroutine nudft2_direct_dp(points, modes, out, status, sign, error)
    real(dp), intent(in) :: points(:)
    complex(dp), intent(in) :: modes(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(dp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(dp), allocatable :: scratch(:), zs(:)
    real(dp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-6_dp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    npt = int(size(points), c_size_t)
    nval = int(size(modes), c_size_t)
    unc = .false.
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(modes), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(modes)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(modes), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    st = rm_nufft_nudft2_direct(points, npt, modes, nval, sg, out, int(size(out), c_size_t), err)
    if (st /= 0) go to 800
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nudft2_direct_dp

  subroutine nudft2_direct_sp(points, modes, out, status, sign, error)
    real(sp), intent(in) :: points(:)
    complex(sp), intent(in) :: modes(:)
    complex(sp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(sp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(sp), allocatable :: scratch(:), zs(:)
    real(sp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-4_sp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    npt = int(size(points), c_size_t)
    nval = int(size(modes), c_size_t)
    unc = .false.
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(modes), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(modes)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(modes), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    st = rm_nufft_nudft2_direct_f32(points, npt, modes, nval, sg, out, int(size(out), c_size_t), err)
    if (st /= 0) go to 800
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nudft2_direct_sp

  subroutine nufft1_dp(points, strengths, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(dp), intent(in) :: points(:)
    complex(dp), intent(in) :: strengths(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(dp), intent(in), optional :: eps
    complex(dp), intent(in), optional :: std_strengths(:)
    real(dp), intent(in), optional :: std_points(:)
    real(dp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(dp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(dp), allocatable :: scratch(:), zs(:)
    real(dp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-6_dp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points), c_size_t)
    nval = int(size(strengths), c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    block
      integer(c_size_t) :: m
      m = int(size(out), c_size_t)
      if (unc) m = 2 * m + 1
      st = rm_nufft_scratch_len(m, e, nscr, err)
    end block
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft1_u(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft1(points, npt, strengths, nval, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft1_dp

  subroutine nufft1_sp(points, strengths, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(sp), intent(in) :: points(:)
    complex(sp), intent(in) :: strengths(:)
    complex(sp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(sp), intent(in), optional :: eps
    complex(sp), intent(in), optional :: std_strengths(:)
    real(sp), intent(in), optional :: std_points(:)
    real(sp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(sp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(sp), allocatable :: scratch(:), zs(:)
    real(sp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-4_sp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points), c_size_t)
    nval = int(size(strengths), c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    block
      integer(c_size_t) :: m
      m = int(size(out), c_size_t)
      if (unc) m = 2 * m + 1
      st = rm_nufft_scratch_len_f32(m, e, nscr, err)
    end block
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft1_u_f32(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft1_f32(points, npt, strengths, nval, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft1_sp

  subroutine nufft2_dp(points, modes, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(dp), intent(in) :: points(:)
    complex(dp), intent(in) :: modes(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(dp), intent(in), optional :: eps
    complex(dp), intent(in), optional :: std_strengths(:)
    real(dp), intent(in), optional :: std_points(:)
    real(dp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(dp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(dp), allocatable :: scratch(:), zs(:)
    real(dp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-6_dp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points), c_size_t)
    nval = int(size(modes), c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(modes), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(modes)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(modes), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    block
      integer(c_size_t) :: m
      m = int(size(modes), c_size_t)
      if (unc) m = 2 * m + 1
      st = rm_nufft_scratch_len(m, e, nscr, err)
    end block
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft2_u(points, npt, modes, nval, zs, nval, zp, int(size(points), c_size_t), sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft2(points, npt, modes, nval, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft2_dp

  subroutine nufft2_sp(points, modes, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(sp), intent(in) :: points(:)
    complex(sp), intent(in) :: modes(:)
    complex(sp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(sp), intent(in), optional :: eps
    complex(sp), intent(in), optional :: std_strengths(:)
    real(sp), intent(in), optional :: std_points(:)
    real(sp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(sp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(sp), allocatable :: scratch(:), zs(:)
    real(sp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-4_sp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points), c_size_t)
    nval = int(size(modes), c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(modes), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(modes)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(modes), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    block
      integer(c_size_t) :: m
      m = int(size(modes), c_size_t)
      if (unc) m = 2 * m + 1
      st = rm_nufft_scratch_len_f32(m, e, nscr, err)
    end block
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft2_u_f32(points, npt, modes, nval, zs, nval, zp, int(size(points), c_size_t), sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft2_f32(points, npt, modes, nval, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft2_sp

  subroutine nufft1_2d_dp(points, strengths, shape, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(dp), intent(in) :: points(:,:)
    complex(dp), intent(in) :: strengths(:)
    integer, intent(in) :: shape(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(dp), intent(in), optional :: eps
    complex(dp), intent(in), optional :: std_strengths(:)
    real(dp), intent(in), optional :: std_points(:,:)
    real(dp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(dp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(dp), allocatable :: scratch(:), zs(:)
    real(dp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-6_dp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points, 2), c_size_t)
    nval = int(size(strengths), c_size_t)
    if (size(points, 1) /= 2) then
      call fail(err, RM_NUFFT_LENGTH, 'points', 'first extent must be the dimension', 2_c_int64_t, int(size(points, 1), c_int64_t)); go to 900
    end if
    if (size(shape) /= 2) then
      call fail(err, RM_NUFFT_LENGTH, 'shape', 'axis count must fit the dimension', 2_c_int64_t, int(size(shape), c_int64_t)); go to 900
    end if
    deallocate(shp); allocate(shp(size(shape))); shp = int(shape, c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    st = rm_nufft_grid_scratch_len_2d(shp, e, nscr, err)
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft1_2d_u(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), shp, sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft1_2d(points, npt, strengths, nval, shp, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft1_2d_dp

  subroutine nufft1_2d_sp(points, strengths, shape, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(sp), intent(in) :: points(:,:)
    complex(sp), intent(in) :: strengths(:)
    integer, intent(in) :: shape(:)
    complex(sp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(sp), intent(in), optional :: eps
    complex(sp), intent(in), optional :: std_strengths(:)
    real(sp), intent(in), optional :: std_points(:,:)
    real(sp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(sp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(sp), allocatable :: scratch(:), zs(:)
    real(sp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-4_sp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points, 2), c_size_t)
    nval = int(size(strengths), c_size_t)
    if (size(points, 1) /= 2) then
      call fail(err, RM_NUFFT_LENGTH, 'points', 'first extent must be the dimension', 2_c_int64_t, int(size(points, 1), c_int64_t)); go to 900
    end if
    if (size(shape) /= 2) then
      call fail(err, RM_NUFFT_LENGTH, 'shape', 'axis count must fit the dimension', 2_c_int64_t, int(size(shape), c_int64_t)); go to 900
    end if
    deallocate(shp); allocate(shp(size(shape))); shp = int(shape, c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    st = rm_nufft_grid_scratch_len_2d_f32(shp, e, nscr, err)
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft1_2d_u_f32(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), shp, sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft1_2d_f32(points, npt, strengths, nval, shp, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft1_2d_sp

  subroutine nufft2_2d_dp(points, modes, shape, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(dp), intent(in) :: points(:,:)
    complex(dp), intent(in) :: modes(:)
    integer, intent(in) :: shape(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(dp), intent(in), optional :: eps
    complex(dp), intent(in), optional :: std_strengths(:)
    real(dp), intent(in), optional :: std_points(:,:)
    real(dp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(dp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(dp), allocatable :: scratch(:), zs(:)
    real(dp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-6_dp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points, 2), c_size_t)
    nval = int(size(modes), c_size_t)
    if (size(points, 1) /= 2) then
      call fail(err, RM_NUFFT_LENGTH, 'points', 'first extent must be the dimension', 2_c_int64_t, int(size(points, 1), c_int64_t)); go to 900
    end if
    if (size(shape) /= 2) then
      call fail(err, RM_NUFFT_LENGTH, 'shape', 'axis count must fit the dimension', 2_c_int64_t, int(size(shape), c_int64_t)); go to 900
    end if
    deallocate(shp); allocate(shp(size(shape))); shp = int(shape, c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(modes), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(modes)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(modes), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    st = rm_nufft_grid_scratch_len_2d(shp, e, nscr, err)
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft2_2d_u(points, npt, modes, nval, zs, nval, zp, int(size(points), c_size_t), shp, sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft2_2d(points, npt, modes, nval, shp, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft2_2d_dp

  subroutine nufft2_2d_sp(points, modes, shape, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(sp), intent(in) :: points(:,:)
    complex(sp), intent(in) :: modes(:)
    integer, intent(in) :: shape(:)
    complex(sp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(sp), intent(in), optional :: eps
    complex(sp), intent(in), optional :: std_strengths(:)
    real(sp), intent(in), optional :: std_points(:,:)
    real(sp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(sp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(sp), allocatable :: scratch(:), zs(:)
    real(sp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-4_sp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points, 2), c_size_t)
    nval = int(size(modes), c_size_t)
    if (size(points, 1) /= 2) then
      call fail(err, RM_NUFFT_LENGTH, 'points', 'first extent must be the dimension', 2_c_int64_t, int(size(points, 1), c_int64_t)); go to 900
    end if
    if (size(shape) /= 2) then
      call fail(err, RM_NUFFT_LENGTH, 'shape', 'axis count must fit the dimension', 2_c_int64_t, int(size(shape), c_int64_t)); go to 900
    end if
    deallocate(shp); allocate(shp(size(shape))); shp = int(shape, c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(modes), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(modes)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(modes), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    st = rm_nufft_grid_scratch_len_2d_f32(shp, e, nscr, err)
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft2_2d_u_f32(points, npt, modes, nval, zs, nval, zp, int(size(points), c_size_t), shp, sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft2_2d_f32(points, npt, modes, nval, shp, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft2_2d_sp

  subroutine nufft1_3d_dp(points, strengths, shape, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(dp), intent(in) :: points(:,:)
    complex(dp), intent(in) :: strengths(:)
    integer, intent(in) :: shape(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(dp), intent(in), optional :: eps
    complex(dp), intent(in), optional :: std_strengths(:)
    real(dp), intent(in), optional :: std_points(:,:)
    real(dp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(dp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(dp), allocatable :: scratch(:), zs(:)
    real(dp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-6_dp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points, 2), c_size_t)
    nval = int(size(strengths), c_size_t)
    if (size(points, 1) /= 3) then
      call fail(err, RM_NUFFT_LENGTH, 'points', 'first extent must be the dimension', 3_c_int64_t, int(size(points, 1), c_int64_t)); go to 900
    end if
    if (size(shape) /= 3) then
      call fail(err, RM_NUFFT_LENGTH, 'shape', 'axis count must fit the dimension', 3_c_int64_t, int(size(shape), c_int64_t)); go to 900
    end if
    deallocate(shp); allocate(shp(size(shape))); shp = int(shape, c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    st = rm_nufft_grid_scratch_len_3d(shp, e, nscr, err)
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft1_3d_u(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), shp, sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft1_3d(points, npt, strengths, nval, shp, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft1_3d_dp

  subroutine nufft1_3d_sp(points, strengths, shape, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(sp), intent(in) :: points(:,:)
    complex(sp), intent(in) :: strengths(:)
    integer, intent(in) :: shape(:)
    complex(sp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(sp), intent(in), optional :: eps
    complex(sp), intent(in), optional :: std_strengths(:)
    real(sp), intent(in), optional :: std_points(:,:)
    real(sp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(sp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(sp), allocatable :: scratch(:), zs(:)
    real(sp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-4_sp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points, 2), c_size_t)
    nval = int(size(strengths), c_size_t)
    if (size(points, 1) /= 3) then
      call fail(err, RM_NUFFT_LENGTH, 'points', 'first extent must be the dimension', 3_c_int64_t, int(size(points, 1), c_int64_t)); go to 900
    end if
    if (size(shape) /= 3) then
      call fail(err, RM_NUFFT_LENGTH, 'shape', 'axis count must fit the dimension', 3_c_int64_t, int(size(shape), c_int64_t)); go to 900
    end if
    deallocate(shp); allocate(shp(size(shape))); shp = int(shape, c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    st = rm_nufft_grid_scratch_len_3d_f32(shp, e, nscr, err)
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft1_3d_u_f32(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), shp, sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft1_3d_f32(points, npt, strengths, nval, shp, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft1_3d_sp

  subroutine nufft2_3d_dp(points, modes, shape, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(dp), intent(in) :: points(:,:)
    complex(dp), intent(in) :: modes(:)
    integer, intent(in) :: shape(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(dp), intent(in), optional :: eps
    complex(dp), intent(in), optional :: std_strengths(:)
    real(dp), intent(in), optional :: std_points(:,:)
    real(dp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(dp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(dp), allocatable :: scratch(:), zs(:)
    real(dp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-6_dp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points, 2), c_size_t)
    nval = int(size(modes), c_size_t)
    if (size(points, 1) /= 3) then
      call fail(err, RM_NUFFT_LENGTH, 'points', 'first extent must be the dimension', 3_c_int64_t, int(size(points, 1), c_int64_t)); go to 900
    end if
    if (size(shape) /= 3) then
      call fail(err, RM_NUFFT_LENGTH, 'shape', 'axis count must fit the dimension', 3_c_int64_t, int(size(shape), c_int64_t)); go to 900
    end if
    deallocate(shp); allocate(shp(size(shape))); shp = int(shape, c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(modes), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(modes)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(modes), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    st = rm_nufft_grid_scratch_len_3d(shp, e, nscr, err)
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft2_3d_u(points, npt, modes, nval, zs, nval, zp, int(size(points), c_size_t), shp, sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft2_3d(points, npt, modes, nval, shp, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft2_3d_dp

  subroutine nufft2_3d_sp(points, modes, shape, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(sp), intent(in) :: points(:,:)
    complex(sp), intent(in) :: modes(:)
    integer, intent(in) :: shape(:)
    complex(sp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(sp), intent(in), optional :: eps
    complex(sp), intent(in), optional :: std_strengths(:)
    real(sp), intent(in), optional :: std_points(:,:)
    real(sp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(sp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(sp), allocatable :: scratch(:), zs(:)
    real(sp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-4_sp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points, 2), c_size_t)
    nval = int(size(modes), c_size_t)
    if (size(points, 1) /= 3) then
      call fail(err, RM_NUFFT_LENGTH, 'points', 'first extent must be the dimension', 3_c_int64_t, int(size(points, 1), c_int64_t)); go to 900
    end if
    if (size(shape) /= 3) then
      call fail(err, RM_NUFFT_LENGTH, 'shape', 'axis count must fit the dimension', 3_c_int64_t, int(size(shape), c_int64_t)); go to 900
    end if
    deallocate(shp); allocate(shp(size(shape))); shp = int(shape, c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(modes), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(modes)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(modes), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    st = rm_nufft_grid_scratch_len_3d_f32(shp, e, nscr, err)
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft2_3d_u_f32(points, npt, modes, nval, zs, nval, zp, int(size(points), c_size_t), shp, sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft2_3d_f32(points, npt, modes, nval, shp, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft2_3d_sp

  subroutine nufft3_1d_dp(points, strengths, targets, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(dp), intent(in) :: points(:)
    complex(dp), intent(in) :: strengths(:)
    real(dp), intent(in) :: targets(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(dp), intent(in), optional :: eps
    complex(dp), intent(in), optional :: std_strengths(:)
    real(dp), intent(in), optional :: std_points(:)
    real(dp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(dp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(dp), allocatable :: scratch(:), zs(:)
    real(dp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-6_dp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points), c_size_t)
    nval = int(size(strengths), c_size_t)
    ntg = int(size(targets), c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    st = rm_nufft_nufft3_scratch_len_1d(points, npt, targets, ntg, e, nscr, err)
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft3_1d_u(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), targets, ntg, sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft3_1d(points, npt, strengths, nval, targets, ntg, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft3_1d_dp

  subroutine nufft3_1d_sp(points, strengths, targets, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(sp), intent(in) :: points(:)
    complex(sp), intent(in) :: strengths(:)
    real(sp), intent(in) :: targets(:)
    complex(sp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(sp), intent(in), optional :: eps
    complex(sp), intent(in), optional :: std_strengths(:)
    real(sp), intent(in), optional :: std_points(:)
    real(sp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(sp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(sp), allocatable :: scratch(:), zs(:)
    real(sp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-4_sp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points), c_size_t)
    nval = int(size(strengths), c_size_t)
    ntg = int(size(targets), c_size_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    st = rm_nufft_nufft3_scratch_len_1d_f32(points, npt, targets, ntg, e, nscr, err)
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft3_1d_u_f32(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), targets, ntg, sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft3_1d_f32(points, npt, strengths, nval, targets, ntg, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft3_1d_sp

  subroutine nufft3_2d_dp(points, strengths, targets, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(dp), intent(in) :: points(:,:)
    complex(dp), intent(in) :: strengths(:)
    real(dp), intent(in) :: targets(:,:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(dp), intent(in), optional :: eps
    complex(dp), intent(in), optional :: std_strengths(:)
    real(dp), intent(in), optional :: std_points(:,:)
    real(dp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(dp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(dp), allocatable :: scratch(:), zs(:)
    real(dp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-6_dp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points, 2), c_size_t)
    nval = int(size(strengths), c_size_t)
    ntg = int(size(targets, 2), c_size_t)
    if (size(points, 1) /= 2) then
      call fail(err, RM_NUFFT_LENGTH, 'points', 'first extent must be the dimension', 2_c_int64_t, int(size(points, 1), c_int64_t)); go to 900
    end if
    if (size(targets, 1) /= 2) then
      call fail(err, RM_NUFFT_LENGTH, 'targets', 'first extent must be the dimension', 2_c_int64_t, int(size(targets, 1), c_int64_t)); go to 900
    end if
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    st = rm_nufft_nufft3_scratch_len_2d(points, npt, targets, ntg, e, nscr, err)
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft3_2d_u(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), targets, ntg, sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft3_2d(points, npt, strengths, nval, targets, ntg, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft3_2d_dp

  subroutine nufft3_2d_sp(points, strengths, targets, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(sp), intent(in) :: points(:,:)
    complex(sp), intent(in) :: strengths(:)
    real(sp), intent(in) :: targets(:,:)
    complex(sp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(sp), intent(in), optional :: eps
    complex(sp), intent(in), optional :: std_strengths(:)
    real(sp), intent(in), optional :: std_points(:,:)
    real(sp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(sp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(sp), allocatable :: scratch(:), zs(:)
    real(sp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-4_sp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points, 2), c_size_t)
    nval = int(size(strengths), c_size_t)
    ntg = int(size(targets, 2), c_size_t)
    if (size(points, 1) /= 2) then
      call fail(err, RM_NUFFT_LENGTH, 'points', 'first extent must be the dimension', 2_c_int64_t, int(size(points, 1), c_int64_t)); go to 900
    end if
    if (size(targets, 1) /= 2) then
      call fail(err, RM_NUFFT_LENGTH, 'targets', 'first extent must be the dimension', 2_c_int64_t, int(size(targets, 1), c_int64_t)); go to 900
    end if
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    st = rm_nufft_nufft3_scratch_len_2d_f32(points, npt, targets, ntg, e, nscr, err)
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft3_2d_u_f32(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), targets, ntg, sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft3_2d_f32(points, npt, strengths, nval, targets, ntg, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft3_2d_sp

  subroutine nufft3_3d_dp(points, strengths, targets, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(dp), intent(in) :: points(:,:)
    complex(dp), intent(in) :: strengths(:)
    real(dp), intent(in) :: targets(:,:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(dp), intent(in), optional :: eps
    complex(dp), intent(in), optional :: std_strengths(:)
    real(dp), intent(in), optional :: std_points(:,:)
    real(dp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(dp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(dp), allocatable :: scratch(:), zs(:)
    real(dp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-6_dp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points, 2), c_size_t)
    nval = int(size(strengths), c_size_t)
    ntg = int(size(targets, 2), c_size_t)
    if (size(points, 1) /= 3) then
      call fail(err, RM_NUFFT_LENGTH, 'points', 'first extent must be the dimension', 3_c_int64_t, int(size(points, 1), c_int64_t)); go to 900
    end if
    if (size(targets, 1) /= 3) then
      call fail(err, RM_NUFFT_LENGTH, 'targets', 'first extent must be the dimension', 3_c_int64_t, int(size(targets, 1), c_int64_t)); go to 900
    end if
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    st = rm_nufft_nufft3_scratch_len_3d(points, npt, targets, ntg, e, nscr, err)
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft3_3d_u(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), targets, ntg, sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft3_3d(points, npt, strengths, nval, targets, ntg, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft3_3d_dp

  subroutine nufft3_3d_sp(points, strengths, targets, out, status, sign, eps, std_strengths, std_points, variance, error)
    real(sp), intent(in) :: points(:,:)
    complex(sp), intent(in) :: strengths(:)
    real(sp), intent(in) :: targets(:,:)
    complex(sp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in), optional :: sign
    real(sp), intent(in), optional :: eps
    complex(sp), intent(in), optional :: std_strengths(:)
    real(sp), intent(in), optional :: std_points(:,:)
    real(sp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(sp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(sp), allocatable :: scratch(:), zs(:)
    real(sp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-4_sp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points, 2), c_size_t)
    nval = int(size(strengths), c_size_t)
    ntg = int(size(targets, 2), c_size_t)
    if (size(points, 1) /= 3) then
      call fail(err, RM_NUFFT_LENGTH, 'points', 'first extent must be the dimension', 3_c_int64_t, int(size(points, 1), c_int64_t)); go to 900
    end if
    if (size(targets, 1) /= 3) then
      call fail(err, RM_NUFFT_LENGTH, 'targets', 'first extent must be the dimension', 3_c_int64_t, int(size(targets, 1), c_int64_t)); go to 900
    end if
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out), 1)))
      var = 0
    end if
    st = rm_nufft_nufft3_scratch_len_3d_f32(points, npt, targets, ntg, e, nscr, err)
    if (st /= 0) go to 800
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft3_3d_u_f32(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), targets, ntg, sg, e, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft3_3d_f32(points, npt, strengths, nval, targets, ntg, sg, e, out, int(size(out), c_size_t), scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft3_3d_sp

  subroutine nufft1_batch_dp(points, strengths, out, status, n_vectors, sign, mode_order, eps, std_strengths, std_points, variance, error)
    real(dp), intent(in) :: points(:)
    complex(dp), intent(in) :: strengths(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in) :: n_vectors
    integer, intent(in), optional :: sign
    integer, intent(in), optional :: mode_order
    real(dp), intent(in), optional :: eps
    complex(dp), intent(in), optional :: std_strengths(:)
    real(dp), intent(in), optional :: std_points(:)
    real(dp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(dp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(dp), allocatable :: scratch(:), zs(:)
    real(dp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-6_dp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points), c_size_t)
    nval = int(size(strengths), c_size_t)
    if (n_vectors < 1) then
      call fail(err, RM_NUFFT_INVALID_INPUT, 'count', 'must not be zero'); go to 900
    end if
    if (present(mode_order)) mo = int(mode_order, c_int32_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out) / n_vectors, 1)))
      var = 0
    end if
    block
      integer(c_size_t) :: m
      m = int(size(out) / n_vectors, c_size_t)
      if (unc) m = 2 * m + 1
      st = rm_nufft_scratch_len(m, e, nscr, err)
    end block
    if (st /= 0) go to 800
    deallocate(order); allocate(order(max(npt, 1))); nord = npt
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft1_batch_u(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), int(n_vectors, c_size_t), sg, e, mo, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), order, nord, scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft1_batch(points, npt, strengths, nval, int(n_vectors, c_size_t), sg, e, mo, out, int(size(out), c_size_t), order, nord, scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft1_batch_dp

  subroutine nufft1_batch_sp(points, strengths, out, status, n_vectors, sign, mode_order, eps, std_strengths, std_points, variance, error)
    real(sp), intent(in) :: points(:)
    complex(sp), intent(in) :: strengths(:)
    complex(sp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in) :: n_vectors
    integer, intent(in), optional :: sign
    integer, intent(in), optional :: mode_order
    real(sp), intent(in), optional :: eps
    complex(sp), intent(in), optional :: std_strengths(:)
    real(sp), intent(in), optional :: std_points(:)
    real(sp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(sp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(sp), allocatable :: scratch(:), zs(:)
    real(sp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-4_sp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points), c_size_t)
    nval = int(size(strengths), c_size_t)
    if (n_vectors < 1) then
      call fail(err, RM_NUFFT_INVALID_INPUT, 'count', 'must not be zero'); go to 900
    end if
    if (present(mode_order)) mo = int(mode_order, c_int32_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(strengths), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(strengths)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(strengths), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out) / n_vectors, 1)))
      var = 0
    end if
    block
      integer(c_size_t) :: m
      m = int(size(out) / n_vectors, c_size_t)
      if (unc) m = 2 * m + 1
      st = rm_nufft_scratch_len_f32(m, e, nscr, err)
    end block
    if (st /= 0) go to 800
    deallocate(order); allocate(order(max(npt, 1))); nord = npt
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft1_batch_u_f32(points, npt, strengths, nval, zs, nval, zp, int(size(points), c_size_t), int(n_vectors, c_size_t), sg, e, mo, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), order, nord, scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft1_batch_f32(points, npt, strengths, nval, int(n_vectors, c_size_t), sg, e, mo, out, int(size(out), c_size_t), order, nord, scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft1_batch_sp

  subroutine nufft2_batch_dp(points, modes, out, status, n_vectors, sign, mode_order, eps, std_strengths, std_points, variance, error)
    real(dp), intent(in) :: points(:)
    complex(dp), intent(in) :: modes(:)
    complex(dp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in) :: n_vectors
    integer, intent(in), optional :: sign
    integer, intent(in), optional :: mode_order
    real(dp), intent(in), optional :: eps
    complex(dp), intent(in), optional :: std_strengths(:)
    real(dp), intent(in), optional :: std_points(:)
    real(dp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(dp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(dp), allocatable :: scratch(:), zs(:)
    real(dp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-6_dp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points), c_size_t)
    nval = int(size(modes), c_size_t)
    if (n_vectors < 1) then
      call fail(err, RM_NUFFT_INVALID_INPUT, 'count', 'must not be zero'); go to 900
    end if
    if (present(mode_order)) mo = int(mode_order, c_int32_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(modes), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(modes)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(modes), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out) / n_vectors, 1)))
      var = 0
    end if
    block
      integer(c_size_t) :: m
      m = int(size(modes) / n_vectors, c_size_t)
      if (unc) m = 2 * m + 1
      st = rm_nufft_scratch_len(m, e, nscr, err)
    end block
    if (st /= 0) go to 800
    deallocate(order); allocate(order(max(npt, 1))); nord = npt
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft2_batch_u(points, npt, modes, nval, zs, nval, zp, int(size(points), c_size_t), int(n_vectors, c_size_t), sg, e, mo, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), order, nord, scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft2_batch(points, npt, modes, nval, int(n_vectors, c_size_t), sg, e, mo, out, int(size(out), c_size_t), order, nord, scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft2_batch_dp

  subroutine nufft2_batch_sp(points, modes, out, status, n_vectors, sign, mode_order, eps, std_strengths, std_points, variance, error)
    real(sp), intent(in) :: points(:)
    complex(sp), intent(in) :: modes(:)
    complex(sp), intent(out) :: out(:)
    integer, intent(out) :: status
    integer, intent(in) :: n_vectors
    integer, intent(in), optional :: sign
    integer, intent(in), optional :: mode_order
    real(sp), intent(in), optional :: eps
    complex(sp), intent(in), optional :: std_strengths(:)
    real(sp), intent(in), optional :: std_points(:)
    real(sp), intent(out), optional :: variance(:,:)
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_int32_t) :: st, sg, mo
    real(sp) :: e
    integer(c_size_t) :: nscr, nord, npt, nval, ntg
    complex(sp), allocatable :: scratch(:), zs(:)
    real(sp), allocatable :: zp(:), var(:,:)
    integer(c_size_t), allocatable :: order(:), shp(:)
    logical :: unc
    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0
    e = 1.0e-4_sp
    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))
    if (present(sign)) then
      if (sign == 1) then
        sg = RM_NUFFT_SIGN_PLUS
      else if (sign /= -1) then
        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900
      end if
    end if
    if (present(eps)) e = eps
    npt = int(size(points), c_size_t)
    nval = int(size(modes), c_size_t)
    if (n_vectors < 1) then
      call fail(err, RM_NUFFT_INVALID_INPUT, 'count', 'must not be zero'); go to 900
    end if
    if (present(mode_order)) mo = int(mode_order, c_int32_t)
    unc = present(std_strengths) .or. present(std_points) .or. present(variance)
    if (unc) then
      deallocate(zs, zp, var)
      allocate(zs(max(size(modes), 1)), zp(max(size(points), 1)))
      zs = 0; zp = 0
      if (present(std_strengths)) then
        if (size(std_strengths) /= size(modes)) then
          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', int(size(modes), c_int64_t), int(size(std_strengths), c_int64_t)); go to 900
        end if
        zs(1:size(std_strengths)) = std_strengths
      end if
      if (present(std_points)) then
        if (size(std_points) /= size(points)) then
          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900
        end if
        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])
      end if
      allocate(var(3, max(size(out) / n_vectors, 1)))
      var = 0
    end if
    block
      integer(c_size_t) :: m
      m = int(size(modes) / n_vectors, c_size_t)
      if (unc) m = 2 * m + 1
      st = rm_nufft_scratch_len_f32(m, e, nscr, err)
    end block
    if (st /= 0) go to 800
    deallocate(order); allocate(order(max(npt, 1))); nord = npt
    if (nscr > 0) then
      deallocate(scratch); allocate(scratch(nscr))
    end if
    if (unc) then
      st = rm_nufft_nufft2_batch_u_f32(points, npt, modes, nval, zs, nval, zp, int(size(points), c_size_t), int(n_vectors, c_size_t), sg, e, mo, out, int(size(out), c_size_t), var, int(size(var, 2), c_size_t), order, nord, scratch, int(size(scratch), c_size_t), err)
    else
      st = rm_nufft_nufft2_batch_f32(points, npt, modes, nval, int(n_vectors, c_size_t), sg, e, mo, out, int(size(out), c_size_t), order, nord, scratch, int(size(scratch), c_size_t), err)
    end if
    if (st /= 0) go to 800
    if (present(variance)) then
      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then
        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900
      end if
      variance(1:3, 1:size(var, 2)) = var
    end if
    go to 900
800 call set_status(err, st)
900 status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft2_batch_sp

  subroutine nufft_scratch_len_dp(n, eps, length, status, error)
    integer, intent(in) :: n
    real(dp), intent(in) :: eps
    integer, intent(out) :: length, status
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_size_t) :: len_c
    integer(c_int32_t) :: st
    err = rm_nufft_error(); length = 0; len_c = 0
    if (n < 0) then
      call fail(err, RM_NUFFT_INVALID_INPUT, 'size', 'must not be negative')
    else
      st = rm_nufft_scratch_len(int(n, c_size_t), eps, len_c, err)
      if (st /= 0) call set_status(err, st)
      if (err%kind == 0) length = int(len_c)
    end if
    status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft_scratch_len_dp

  subroutine nufft_grid_scratch_len_dp(shape, eps, length, status, error)
    integer, intent(in) :: shape(:)
    real(dp), intent(in) :: eps
    integer, intent(out) :: length, status
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_size_t) :: len_c
    integer(c_size_t), allocatable :: shp(:)
    integer(c_int32_t) :: st
    err = rm_nufft_error(); length = 0; len_c = 0
    if (size(shape) < 2 .or. size(shape) > 3) then
      call fail(err, RM_NUFFT_INVALID_INPUT, 'shape', 'axis count must fit the dimension')
    else
      allocate(shp(size(shape))); shp = int(shape, c_size_t)
      if (size(shape) == 2) then
        st = rm_nufft_grid_scratch_len_2d(shp, eps, len_c, err)
      else
        st = rm_nufft_grid_scratch_len_3d(shp, eps, len_c, err)
      end if
      if (st /= 0) call set_status(err, st)
      if (err%kind == 0) length = int(len_c)
    end if
    status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft_grid_scratch_len_dp

  subroutine polar_dp(value, variance, result, status, error)
    complex(dp), intent(in) :: value
    real(dp), intent(in) :: variance(3)
    real(dp), intent(out) :: result(4)
    integer, intent(out) :: status
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    type(rm_nufft_polar_value) :: p
    integer(c_int32_t) :: st
    err = rm_nufft_error(); result = 0
    st = rm_nufft_polar(rm_nufft_complex(real(value), aimag(value)), &
      rm_nufft_complex_variance(variance(1), variance(2), variance(3)), p, err)
    if (st /= 0) call set_status(err, st)
    if (err%kind == 0) result = [p%amplitude, p%amplitude_std_dev, p%phase, p%phase_std_dev]
    status = int(err%kind)
    if (present(error)) error = err
  end subroutine polar_dp

  subroutine nufft_scratch_len_sp(n, eps, length, status, error)
    integer, intent(in) :: n
    real(sp), intent(in) :: eps
    integer, intent(out) :: length, status
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_size_t) :: len_c
    integer(c_int32_t) :: st
    err = rm_nufft_error(); length = 0; len_c = 0
    if (n < 0) then
      call fail(err, RM_NUFFT_INVALID_INPUT, 'size', 'must not be negative')
    else
      st = rm_nufft_scratch_len_f32(int(n, c_size_t), eps, len_c, err)
      if (st /= 0) call set_status(err, st)
      if (err%kind == 0) length = int(len_c)
    end if
    status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft_scratch_len_sp

  subroutine nufft_grid_scratch_len_sp(shape, eps, length, status, error)
    integer, intent(in) :: shape(:)
    real(sp), intent(in) :: eps
    integer, intent(out) :: length, status
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_size_t) :: len_c
    integer(c_size_t), allocatable :: shp(:)
    integer(c_int32_t) :: st
    err = rm_nufft_error(); length = 0; len_c = 0
    if (size(shape) < 2 .or. size(shape) > 3) then
      call fail(err, RM_NUFFT_INVALID_INPUT, 'shape', 'axis count must fit the dimension')
    else
      allocate(shp(size(shape))); shp = int(shape, c_size_t)
      if (size(shape) == 2) then
        st = rm_nufft_grid_scratch_len_2d_f32(shp, eps, len_c, err)
      else
        st = rm_nufft_grid_scratch_len_3d_f32(shp, eps, len_c, err)
      end if
      if (st /= 0) call set_status(err, st)
      if (err%kind == 0) length = int(len_c)
    end if
    status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft_grid_scratch_len_sp

  subroutine polar_sp(value, variance, result, status, error)
    complex(sp), intent(in) :: value
    real(sp), intent(in) :: variance(3)
    real(sp), intent(out) :: result(4)
    integer, intent(out) :: status
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    type(rm_nufft_polar_value_f32) :: p
    integer(c_int32_t) :: st
    err = rm_nufft_error(); result = 0
    st = rm_nufft_polar_f32(rm_nufft_complex_f32(real(value), aimag(value)), &
      rm_nufft_complex_variance_f32(variance(1), variance(2), variance(3)), p, err)
    if (st /= 0) call set_status(err, st)
    if (err%kind == 0) result = [p%amplitude, p%amplitude_std_dev, p%phase, p%phase_std_dev]
    status = int(err%kind)
    if (present(error)) error = err
  end subroutine polar_sp
end module ricemath_nufft
