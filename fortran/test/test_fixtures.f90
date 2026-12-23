! Replays the rows of tests/fixtures/values.tsv (made by tools/oracle/gen_fixtures.py) through the
! Fortran interface, checks the uncertainty forms, the batch forms and the error paths.
module fixture_tools
  implicit none
  integer :: n_fail = 0, n_check = 0
  character(len=1), parameter :: tab = achar(9)
contains
  subroutine check(ok, msg)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: msg
    n_check = n_check + 1
    if (.not. ok) then
      n_fail = n_fail + 1
      print '(a)', 'FAIL: ' // msg
    end if
  end subroutine check

  function field(s, sep, k) result(f)
    character(len=*), intent(in) :: s
    character(len=1), intent(in) :: sep
    integer, intent(in) :: k
    character(len=:), allocatable :: f
    integer :: i, start, cnt
    start = 1; cnt = 1
    do i = 1, len(s)
      if (s(i:i) == sep) then
        if (cnt == k) then
          f = s(start:i - 1); return
        end if
        cnt = cnt + 1; start = i + 1
      end if
    end do
    if (cnt == k) then
      f = s(start:)
    else
      f = ''
    end if
  end function field

  function to_real(s) result(v)
    character(len=*), intent(in) :: s
    real(8) :: v
    if (len_trim(s) == 0) then
      v = 0.0d0
    else
      read (s, *) v
    end if
  end function to_real

  function semi_to_comma(s) result(t)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: t
    integer :: i
    t = s
    do i = 1, len(t)
      if (t(i:i) == ';') t(i:i) = ','
    end do
  end function semi_to_comma

  function reals(s) result(x)
    character(len=*), intent(in) :: s
    real(8), allocatable :: x(:)
    integer :: i, n
    if (len_trim(s) == 0) then
      allocate(x(0)); return
    end if
    n = 1
    do i = 1, len(s)
      if (s(i:i) == ',') n = n + 1
    end do
    allocate(x(n))
    read (s, *) x
  end function reals

  function cplx(s) result(z)
    character(len=*), intent(in) :: s
    complex(8), allocatable :: z(:)
    real(8), allocatable :: x(:)
    integer :: i
    x = reals(s)
    allocate(z(size(x) / 2))
    do i = 1, size(z)
      z(i) = cmplx(x(2 * i - 1), x(2 * i), kind=8)
    end do
  end function cplx

  function flat(z) result(x)
    complex(8), intent(in) :: z(:)
    real(8) :: x(2 * size(z))
    integer :: i
    do i = 1, size(z)
      x(2 * i - 1) = real(z(i), 8); x(2 * i) = aimag(z(i))
    end do
  end function flat

  function sgn(s) result(v)
    character(len=*), intent(in) :: s
    integer :: v
    v = merge(1, -1, trim(s) == '1')
  end function sgn

  function close_to(got, want, tol) result(ok)
    real(8), intent(in) :: got(:), want(:), tol
    logical :: ok
    ok = size(got) == size(want)
    if (ok) ok = maxval(abs(got - want)) <= tol
  end function close_to
end module fixture_tools

program test_fixtures
  use, intrinsic :: ieee_arithmetic
  use ricemath_nufft
  use fixture_tools
  implicit none
  character(len=:), allocatable :: rows(:)
  integer, parameter :: max_rows = 200, width = 40000
  character(len=width) :: line
  character(len=1024) :: path
  integer :: unit, ios, nrows, i, length
  character(len=:), allocatable :: all_lines(:)

  call get_environment_variable('RM_NUFFT_FIXTURES', path, length)
  if (length == 0) path = '../tests/fixtures/values.tsv'
  allocate(character(len=width) :: all_lines(max_rows))
  open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) then
    print '(a)', 'cannot open the fixture file: ' // trim(path)
    stop 1
  end if
  nrows = 0
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
    nrows = nrows + 1
    all_lines(nrows) = line
  end do
  close (unit)
  call check(nrows == 128, 'fixture row count')

  do i = 1, nrows
    call replay(trim(all_lines(i)))
  end do
  call test_uncertainty_forms()
  call test_batch()
  call test_scratch_and_errors()

  print '(a,i0,a,i0,a)', 'checks: ', n_check, ', failures: ', n_fail, ''
  if (n_fail > 0) stop 1

contains

  subroutine replay(row)
    character(len=*), intent(in) :: row
    character(len=:), allocatable :: fn, args
    real(8), allocatable :: want(:)
    real(8) :: scale
    fn = field(row, tab, 1)
    args = field(row, tab, 2)
    want = reals(field(row, tab, 4))
    scale = to_real(field(row, tab, 5))
    select case (fn)
    case ('type1_1d'); call do_line(1, args, want, scale)
    case ('type2_1d'); call do_line(2, args, want, scale)
    case ('type1_2d'); call do_grid(1, 2, args, want, scale)
    case ('type2_2d'); call do_grid(2, 2, args, want, scale)
    case ('type1_3d'); call do_grid(1, 3, args, want, scale)
    case ('type2_3d'); call do_grid(2, 3, args, want, scale)
    case ('type3_1d'); call do_t3(1, args, want, scale)
    case ('type3_2d'); call do_t3(2, args, want, scale)
    case ('type3_3d'); call do_t3(3, args, want, scale)
    case ('polar'); call do_polar(args, want)
    case ('type1_1d_u'); call do_line_u(args, want, scale)
    end select
  end subroutine replay

  subroutine do_line(t, args, want, scale)
    integer, intent(in) :: t
    character(len=*), intent(in) :: args
    real(8), intent(in) :: want(:), scale
    real(8), allocatable :: pts(:)
    complex(8), allocatable :: vals(:), out(:), dout(:)
    complex(4), allocatable :: out4(:)
    integer :: st, n, sg
    sg = sgn(field(args, ';', 1))
    pts = reals(field(args, ';', 3))
    vals = cplx(field(args, ';', 4))
    if (t == 1) then
      n = nint(to_real(field(args, ';', 2)))
    else
      n = size(pts)
    end if
    allocate(out(n), dout(n), out4(n))
    if (t == 1) then
      call nufft1(pts, vals, out, st, sign=sg, eps=1.0d-12)
    else
      call nufft2(pts, vals, out, st, sign=sg, eps=1.0d-12)
    end if
    call check(st == 0 .and. close_to(flat(out), want, 10 * 1.0d-12 * scale), 'nufft' // achar(48 + t) // ' dp fixture')
    if (t == 1) then
      call nudft1_direct(pts, vals, dout, st, sign=sg)
    else
      call nudft2_direct(pts, vals, dout, st, sign=sg)
    end if
    call check(st == 0 .and. close_to(flat(dout), want, 1.0d-9 * scale), 'nudft' // achar(48 + t) // ' direct fixture')
    if (t == 1) then
      call nufft1(real(pts, 4), cmplx(vals, kind=4), out4, st, sign=sg, eps=1.0e-5)
    else
      call nufft2(real(pts, 4), cmplx(vals, kind=4), out4, st, sign=sg, eps=1.0e-5)
    end if
    call check(st == 0 .and. close_to(flat(cmplx(out4, kind=8)), want, 10 * 1.0d-5 * scale), &
      'nufft' // achar(48 + t) // ' sp fixture')
  end subroutine do_line

  subroutine do_grid(t, d, args, want, scale)
    integer, intent(in) :: t, d
    character(len=*), intent(in) :: args
    real(8), intent(in) :: want(:), scale
    real(8), allocatable :: p(:), pts(:, :)
    complex(8), allocatable :: vals(:), out(:)
    complex(4), allocatable :: out4(:)
    integer, allocatable :: shape(:)
    integer :: st, sg
    sg = sgn(field(args, ';', 1))
    p = reals(field(args, ';', 3))
    pts = reshape(p, [d, size(p) / d])
    shape = nint(reals(field(args, ';', 2)))
    vals = cplx(field(args, ';', 4))
    if (t == 1) then
      allocate(out(product(shape)), out4(product(shape)))
    else
      allocate(out(size(pts, 2)), out4(size(pts, 2)))
    end if
    if (d == 2 .and. t == 1) call nufft1_2d(pts, vals, shape, out, st, sign=sg, eps=1.0d-12)
    if (d == 2 .and. t == 2) call nufft2_2d(pts, vals, shape, out, st, sign=sg, eps=1.0d-12)
    if (d == 3 .and. t == 1) call nufft1_3d(pts, vals, shape, out, st, sign=sg, eps=1.0d-12)
    if (d == 3 .and. t == 2) call nufft2_3d(pts, vals, shape, out, st, sign=sg, eps=1.0d-12)
    call check(st == 0 .and. close_to(flat(out), want, 10 * 1.0d-12 * scale), 'grid dp fixture')
    if (d == 2 .and. t == 1) call nufft1_2d(real(pts, 4), cmplx(vals, kind=4), shape, out4, st, sign=sg, eps=1.0e-5)
    if (d == 2 .and. t == 2) call nufft2_2d(real(pts, 4), cmplx(vals, kind=4), shape, out4, st, sign=sg, eps=1.0e-5)
    if (d == 3 .and. t == 1) call nufft1_3d(real(pts, 4), cmplx(vals, kind=4), shape, out4, st, sign=sg, eps=1.0e-5)
    if (d == 3 .and. t == 2) call nufft2_3d(real(pts, 4), cmplx(vals, kind=4), shape, out4, st, sign=sg, eps=1.0e-5)
    call check(st == 0 .and. close_to(flat(cmplx(out4, kind=8)), want, 10 * 1.0d-5 * scale), 'grid sp fixture')
  end subroutine do_grid

  subroutine do_t3(d, args, want, scale)
    integer, intent(in) :: d
    character(len=*), intent(in) :: args
    real(8), intent(in) :: want(:), scale
    real(8), allocatable :: p(:), tg(:), pts(:, :), tgt(:, :)
    complex(8), allocatable :: vals(:), out(:)
    complex(4), allocatable :: out4(:)
    integer :: st, sg
    sg = sgn(field(args, ';', 1))
    tg = reals(field(args, ';', 2))
    p = reals(field(args, ';', 3))
    vals = cplx(field(args, ';', 4))
    allocate(out(size(tg) / d), out4(size(tg) / d))
    select case (d)
    case (1)
      call nufft3_1d(p, vals, tg, out, st, sign=sg, eps=1.0d-12)
      call check(st == 0 .and. close_to(flat(out), want, 10 * 1.0d-12 * scale), 'type 3 1d dp fixture')
      call nufft3_1d(real(p, 4), cmplx(vals, kind=4), real(tg, 4), out4, st, sign=sg, eps=1.0e-5)
    case (2)
      pts = reshape(p, [2, size(p) / 2]); tgt = reshape(tg, [2, size(tg) / 2])
      call nufft3_2d(pts, vals, tgt, out, st, sign=sg, eps=1.0d-12)
      call check(st == 0 .and. close_to(flat(out), want, 10 * 1.0d-12 * scale), 'type 3 2d dp fixture')
      call nufft3_2d(real(pts, 4), cmplx(vals, kind=4), real(tgt, 4), out4, st, sign=sg, eps=1.0e-5)
    case (3)
      pts = reshape(p, [3, size(p) / 3]); tgt = reshape(tg, [3, size(tg) / 3])
      call nufft3_3d(pts, vals, tgt, out, st, sign=sg, eps=1.0d-12)
      call check(st == 0 .and. close_to(flat(out), want, 10 * 1.0d-12 * scale), 'type 3 3d dp fixture')
      call nufft3_3d(real(pts, 4), cmplx(vals, kind=4), real(tgt, 4), out4, st, sign=sg, eps=1.0e-5)
    end select
    call check(st == 0 .and. close_to(flat(cmplx(out4, kind=8)), want, 10 * 1.0d-5 * scale), 'type 3 sp fixture')
  end subroutine do_t3

  subroutine do_polar(args, want)
    character(len=*), intent(in) :: args
    real(8), intent(in) :: want(:)
    real(8), allocatable :: a(:)
    real(8) :: got(4)
    integer :: st
    a = reals(semi_to_comma(args))
    call polar(cmplx(a(1), a(2), kind=8), a(3:5), got, st)
    call check(st == 0 .and. maxval(abs(got - want) / (1 + abs(want))) <= 1.0d-14, 'polar fixture')
  end subroutine do_polar

  subroutine do_line_u(args, want, scale)
    character(len=*), intent(in) :: args
    real(8), intent(in) :: want(:), scale
    real(8), allocatable :: pts(:), spts(:), var(:, :)
    complex(8), allocatable :: vals(:), sd(:), out(:)
    integer :: st, n
    n = nint(to_real(field(args, ';', 1)))
    pts = reals(field(args, ';', 2))
    vals = cplx(field(args, ';', 3))
    sd = cplx(field(args, ';', 4))
    spts = reals(field(args, ';', 5))
    allocate(out(n), var(3, n))
    call nufft1(pts, vals, out, st, sign=1, eps=1.0d-12, std_strengths=sd, std_points=spts, variance=var)
    call check(st == 0 .and. close_to(reshape(var, [3 * n]), want, 10 * 1.0d-12 * scale), 'type 1 variance fixture')
  end subroutine do_line_u

  ! Each _u function with zero uncertainties gives the plain values and a zero variance.
  subroutine test_uncertainty_forms()
    real(8) :: p1(4), p2(2, 4), p3(3, 4), tg1(3), tg2(2, 3), tg3(3, 3), var(3, 16), z1(4), z2(2, 4)
    complex(8) :: s(4), plain(16), unc(16), zs(4), direct(5)
    integer :: st, k
    integer, parameter :: shape2(2) = [4, 4], shape3(3) = [2, 2, 2]
    p1 = [0.1d0, -0.7d0, 1.3d0, 2.0d0]
    do k = 1, 4
      s(k) = cmplx(0.5d0 * k, 1.0d0 - 0.25d0 * k, kind=8)
      p2(:, k) = [0.3d0 * k - 1.0d0, 0.2d0 * k]
      p3(:, k) = [0.3d0 * k - 1.0d0, 0.2d0 * k, 0.1d0 * k - 0.2d0]
    end do
    tg1 = [0.0d0, 1.0d0, 2.0d0]
    tg2 = reshape([0.0d0, 1.0d0, 1.0d0, 0.5d0, 2.0d0, 2.0d0], [2, 3])
    tg3 = reshape([0.0d0, 1.0d0, 1.0d0, 0.5d0, 2.0d0, 2.0d0, 1.0d0, 1.0d0, 0.0d0], [3, 3])
    zs = (0.0d0, 0.0d0); z1 = 0.0d0; z2 = 0.0d0

    call nudft1_direct(p1, s, direct, st, sign=1)
    plain(1:5) = direct
    call nudft1_direct(p1, s, direct, st, sign=1, std_strengths=zs, std_points=z1, variance=var(:, 1:5))
    call check(st == 0 .and. maxval(abs(direct - plain(1:5))) < 1.0d-14 .and. maxval(abs(var(:, 1:5))) < 1.0d-14, &
      'nudft1_direct_u with zero uncertainty')

    call nufft2(p1, s, plain(1:4), st, eps=1.0d-10)
    call nufft2(p1, s, unc(1:4), st, eps=1.0d-10, std_strengths=zs, variance=var(:, 1:4))
    call check(st == 0 .and. maxval(abs(unc(1:4) - plain(1:4))) < 1.0d-9 .and. maxval(abs(var(:, 1:4))) < 1.0d-9, &
      'nufft2_u with zero uncertainty')

    call nufft1_2d(p2, s, shape2, plain, st, eps=1.0d-10)
    call nufft1_2d(p2, s, shape2, unc, st, eps=1.0d-10, std_strengths=zs, std_points=z2, variance=var)
    call check(st == 0 .and. maxval(abs(unc - plain)) < 1.0d-9 .and. maxval(abs(var)) < 1.0d-9, 'nufft1_2d_u')

    call nufft2_2d(p2, plain(1:16), shape2, unc(1:4), st, eps=1.0d-10)
    call check(st == 2 .or. st == 0, 'nufft2_2d returns a status')
    call nufft1_3d(p3, s, shape3, plain(1:8), st, eps=1.0d-10)
    call nufft1_3d(p3, s, shape3, unc(1:8), st, eps=1.0d-10, std_strengths=zs, variance=var(:, 1:8))
    call check(st == 0 .and. maxval(abs(unc(1:8) - plain(1:8))) < 1.0d-9, 'nufft1_3d_u')

    call nufft3_1d(p1, s, tg1, plain(1:3), st, eps=1.0d-10)
    call nufft3_1d(p1, s, tg1, unc(1:3), st, eps=1.0d-10, std_strengths=zs, std_points=z1, variance=var(:, 1:3))
    call check(st == 0 .and. maxval(abs(unc(1:3) - plain(1:3))) < 1.0d-9 .and. maxval(abs(var(:, 1:3))) < 1.0d-9, &
      'nufft3_1d_u')
    call nufft3_2d(p2, s, tg2, plain(1:3), st, eps=1.0d-10)
    call nufft3_2d(p2, s, tg2, unc(1:3), st, eps=1.0d-10, std_strengths=zs, variance=var(:, 1:3))
    call check(st == 0 .and. maxval(abs(unc(1:3) - plain(1:3))) < 1.0d-9, 'nufft3_2d_u')
    call nufft3_3d(p3, s, tg3, plain(1:3), st, eps=1.0d-10)
    call nufft3_3d(p3, s, tg3, unc(1:3), st, eps=1.0d-10, std_strengths=zs, variance=var(:, 1:3))
    call check(st == 0 .and. maxval(abs(unc(1:3) - plain(1:3))) < 1.0d-9, 'nufft3_3d_u')
  end subroutine test_uncertainty_forms

  ! A batch of two vectors gives the same values as two single calls.
  subroutine test_batch()
    real(8) :: p(4)
    complex(8) :: s(8), one(3), both(6), v(8)
    complex(8) :: modes(6), at(8), at_one(4)
    real(8) :: var(3, 3), var2(3, 4)
    complex(8) :: sd(4)
    integer :: st, k
    p = [0.1d0, -0.7d0, 1.3d0, 2.0d0]
    do k = 1, 8
      s(k) = cmplx(0.5d0 * k, 1.0d0 - 0.25d0 * k, kind=8)
    end do
    call nufft1_batch(p, s, both, st, 2, sign=1, eps=1.0d-12, mode_order=RM_NUFFT_ORDER_RISING)
    call check(st == 0, 'nufft1_batch status')
    call nufft1(p, s(5:8), one, st, sign=1, eps=1.0d-12)
    call check(st == 0 .and. maxval(abs(both(4:6) - one)) < 1.0d-9, 'nufft1_batch second vector')
    call nufft1_batch(p, s, both, st, 2, sign=1, eps=1.0d-12, std_strengths=cmplx(0.0d0, 0.0d0, kind=8) * s(1:4), &
      variance=var)
    call check(st == 0 .and. maxval(abs(var)) < 1.0d-9, 'nufft1_batch_u')
    modes = s(1:6)
    call nufft2_batch(p, modes, at, st, 2, sign=-1, eps=1.0d-12)
    call check(st == 0, 'nufft2_batch status')
    call nufft2(p, modes(1:3), at_one, st, sign=-1, eps=1.0d-12)
    call check(st == 0 .and. maxval(abs(at(1:4) - at_one)) < 1.0d-9, 'nufft2_batch first vector')
    sd = (0.0d0, 0.0d0)
    call nufft2_batch(p, modes, at, st, 2, sign=-1, eps=1.0d-12, std_strengths=sd(1:3), variance=var2)
    call check(st == 0 .and. maxval(abs(var2)) < 1.0d-9, 'nufft2_batch_u')
    call nufft1_batch(p, s, both, st, 2, sign=1, eps=1.0d-12, std_strengths=cmplx(0.0d0, 0.0d0, kind=8) * s, &
      variance=var2)
    call check(st /= 0, 'nufft1_batch_u rejects a list for all vectors')
    call nufft2_batch(p, modes, at, st, 2, sign=-1, eps=1.0d-12, std_strengths=cmplx(0.0d0, 0.0d0, kind=8) * modes, &
      variance=var2)
    call check(st /= 0, 'nufft2_batch_u rejects a list for all vectors')
    v = at
  end subroutine test_batch

  subroutine test_scratch_and_errors()
    integer :: st, len_out
    real(8) :: p(2), r(4), pol(4), bad(2)
    complex(8) :: s(3), o(2), o3(3)
    complex(4) :: s4(1), o4(1)
    type(rm_nufft_error) :: err
    p = [0.0d0, 1.0d0]
    s = (1.0d0, 0.0d0)
    call nufft_scratch_len(16, 1.0d-6, len_out, st)
    call check(st == 0 .and. len_out > 0, 'scratch length')
    call nufft_scratch_len(-1, 1.0d-6, len_out, st, err)
    call check(st == RM_NUFFT_INVALID_INPUT .and. index(nufft_error_text(err), 'size') > 0, 'negative size is rejected')
    call nufft_grid_scratch_len([4, 4], 1.0d-6, len_out, st)
    call check(st == 0 .and. len_out > 0, 'grid scratch length')
    call nufft_grid_scratch_len([4], 1.0d-6, len_out, st)
    call check(st /= 0, 'bad shape is rejected')
    ! the strength count does not fit the point count
    call nudft1_direct(p, s, o3, st, sign=1, error=err)
    call check(st == RM_NUFFT_LENGTH .and. len(nufft_error_text(err)) > 0, 'length mismatch gives a status')
    call nudft1_direct(p, s(1:2), o, st, sign=0, error=err)
    call check(st == RM_NUFFT_INVALID_INPUT, 'sign 0 is rejected')
    call nufft1(p, s(1:2), o, st, eps=-1.0d0, error=err)
    call check(st /= 0, 'negative eps is rejected')
    call nufft1(p, s(1:2), o, st, eps=0.0d0, error=err)
    call check(st /= 0, 'zero eps is rejected')
    bad = [ieee_value(1.0d0, ieee_quiet_nan), 1.0d0]
    call nufft1(bad, s(1:2), o, st, eps=1.0d-6, error=err)
    call check(st == RM_NUFFT_INVALID_INPUT, 'a point that is not a number is rejected')
    bad = [1.0d300, 1.0d0]
    call nufft1(bad, s(1:2), o, st, eps=1.0d-6, error=err)
    call check(st >= 0, 'a huge point does not stop the process')
    call nufft1(p, s(1:2), o, st, std_strengths=s(1:1), error=err)
    call check(st == RM_NUFFT_LENGTH, 'std_dev length mismatch is rejected')
    call nufft1(real(p(1:1), 4), s4, o4(1:0), st, error=err)
    call check(st >= 0, 'empty output does not stop the process')
    call polar(cmplx(0.0d0, 0.0d0, kind=8), [-1.0d0, -1.0d0, 0.0d0], pol, st, err)
    call check(st >= 0, 'polar with odd variance does not stop the process')
    r = 0.0d0
  end subroutine test_scratch_and_errors
end program test_fixtures
