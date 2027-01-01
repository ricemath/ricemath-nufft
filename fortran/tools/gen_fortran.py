"""Makes fortran/src/*.f90 from capi/include/ricemath_nufft.h. Run from the repository root:
python3 -I fortran/tools/gen_fortran.py
"""
import re

hdr = open("capi/include/ricemath_nufft.h", encoding="utf-8").read()
funcs = re.findall(r"int32_t (rm_nufft_\w+)\(\s*(.*?)\);", hdr, re.S)

# The forms of this language come with its own task.
funcs = [(name, args) for name, args in funcs if name not in
         ("rm_nufft_scratch_len_ratio", "rm_nufft_scratch_len_i64")]

RAW_HEAD = """! Raw interfaces of every function of capi/include/ricemath_nufft.h. Made from the header; do not edit.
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

"""

BYVALUE = ("rm_nufft_complex", "rm_nufft_complex_f32", "rm_nufft_complex_variance",
           "rm_nufft_complex_variance_f32")


def raw():
    o = [RAW_HEAD]
    names = [f for f, _ in funcs]
    o.append("  public :: " + ", &\n    ".join(names) + "\n\n  interface\n")
    for f, args in funcs:
        parsed = []
        for a in (x.strip() for x in args.split(",")):
            m = re.match(r"(const )?(\w+?)\s*(\*?)\s*(\w+)$", a)
            const, ty, ptr, nm = m.groups()
            parsed.append((bool(const), ty, bool(ptr), "val" if nm == "value" else nm))
        o.append(f"    function {f}({', '.join(p[3] for p in parsed)}) &\n      bind(C, name=\"{f}\") result(status)")
        o.append("      import")
        o.append("      integer(c_int32_t) :: status")
        for const, ty, ptr, nm in parsed:
            f32 = ty.endswith("_f32") or ty == "float"
            if ty == "size_t":
                ft = "integer(c_size_t)"
            elif ty == "int32_t":
                ft = "integer(c_int32_t)"
            elif ty == "double":
                ft = "real(c_double)"
            elif ty == "float":
                ft = "real(c_float)"
            elif ty.startswith("rm_nufft_complex_variance") and ptr:
                ft = "real(c_float)" if f32 else "real(c_double)"
            elif ty.startswith("rm_nufft_complex") and ptr:
                ft = "complex(c_float)" if f32 else "complex(c_double)"
            else:
                ft = f"type({ty})"
            if not ptr:
                o.append(f"      {ft}, value :: {nm}")
            elif ty == "rm_nufft_error":
                o.append(f"      {ft}, intent(inout) :: {nm}")
            elif nm == "out_len" or ty.startswith("rm_nufft_polar_value"):
                o.append(f"      {ft}, intent(out) :: {nm}")
            else:
                o.append(f"      {ft}, intent({'in' if const else 'inout'}) :: {nm}(*)")
        o.append(f"    end function {f}\n")
    o.append("  end interface\nend module ricemath_nufft_c\n")
    return "\n".join(o)


PRECS = [("dp", "_dp", "", "1.0e-6_dp"), ("sp", "_sp", "_f32", "1.0e-4_sp")]


def wrapper(prec, kind, t, d):
    pn, _, suf, deps = prec
    cx = f"complex({pn})"
    name = {"direct": f"nudft{t}_direct", "line": f"nufft{t}", "grid": f"nufft{t}_{d}d",
            "t3": f"nufft3_{d}d", "batch": f"nufft{t}_batch"}[kind]
    unc_ok = not (kind == "direct" and t == 2)
    pts2 = d > 1
    valname = "modes" if (t == 2 and kind != "t3") else "strengths"
    tg = "targets"

    def cname(u):
        return "rm_nufft_" + name + ("_u" if u else "") + suf

    P = "points(:,:)" if pts2 else "points(:)"
    SP = "std_points(:,:)" if pts2 else "std_points(:)"
    a = [f"    real({pn}), intent(in) :: {P}", f"    {cx}, intent(in) :: {valname}(:)"]
    if kind == "grid":
        a.append("    integer, intent(in) :: shape(:)")
    if kind == "t3":
        a.append(f"    real({pn}), intent(in) :: {'targets(:,:)' if pts2 else 'targets(:)'}")
    a += [f"    {cx}, intent(out) :: out(:)", "    integer, intent(out) :: status"]
    if kind == "batch":
        a.append("    integer, intent(in) :: n_vectors")
    a.append("    integer, intent(in), optional :: sign")
    if kind == "batch":
        a.append("    integer, intent(in), optional :: mode_order")
    if kind != "direct":
        a.append(f"    real({pn}), intent(in), optional :: eps")
    if unc_ok:
        a += [f"    {cx}, intent(in), optional :: std_strengths(:)",
              f"    real({pn}), intent(in), optional :: {SP}",
              f"    real({pn}), intent(out), optional :: variance(:,:)"]
    a.append("    type(rm_nufft_error), intent(out), optional :: error")
    args = ["points", valname]
    if kind == "grid":
        args.append("shape")
    if kind == "t3":
        args.append(tg)
    args += ["out", "status"]
    if kind == "batch":
        args.append("n_vectors")
    args.append("sign")
    if kind == "batch":
        args.append("mode_order")
    if kind != "direct":
        args.append("eps")
    if unc_ok:
        args += ["std_strengths", "std_points", "variance"]
    args.append("error")
    L = [f"  subroutine {name}_{pn}({', '.join(args)})"] + a
    L += ["    type(rm_nufft_error) :: err",
          "    integer(c_int32_t) :: st, sg, mo",
          f"    real({pn}) :: e",
          "    integer(c_size_t) :: nscr, nord, npt, nval, ntg",
          f"    {cx}, allocatable :: scratch(:), zs(:)",
          f"    real({pn}), allocatable :: zp(:), var(:,:)",
          "    integer(c_size_t), allocatable :: order(:), shp(:)",
          "    logical :: unc",
          "    status = 0; err = rm_nufft_error(); sg = 0; mo = 0; nscr = 0; nord = 0; ntg = 0",
          f"    e = {deps}",
          "    allocate(scratch(1), zs(1), zp(1), var(3, 1), order(1), shp(1))",
          "    if (present(sign)) then",
          "      if (sign == 1) then",
          "        sg = RM_NUFFT_SIGN_PLUS",
          "      else if (sign /= -1) then",
          "        call fail(err, RM_NUFFT_INVALID_INPUT, 'sign', 'must be -1 or 1'); go to 900",
          "      end if",
          "    end if"]
    if kind != "direct":
        L.append("    if (present(eps)) e = eps")
    L.append(f"    npt = int(size({'points, 2' if pts2 else 'points'}), c_size_t)")
    L.append(f"    nval = int(size({valname}), c_size_t)")
    if kind == "t3":
        L.append(f"    ntg = int(size({'targets, 2' if pts2 else 'targets'}), c_size_t)")
    if kind == "batch":
        L += ["    if (n_vectors < 1) then",
              "      call fail(err, RM_NUFFT_INVALID_INPUT, 'count', 'must not be zero'); go to 900",
              "    end if",
              "    if (present(mode_order)) mo = int(mode_order, c_int32_t)"]
    if pts2:
        L += [f"    if (size(points, 1) /= {d}) then",
              f"      call fail(err, RM_NUFFT_LENGTH, 'points', 'first extent must be the dimension', "
              f"{d}_c_int64_t, int(size(points, 1), c_int64_t)); go to 900",
              "    end if"]
    if kind == "t3" and pts2:
        L += [f"    if (size(targets, 1) /= {d}) then",
              f"      call fail(err, RM_NUFFT_LENGTH, 'targets', 'first extent must be the dimension', "
              f"{d}_c_int64_t, int(size(targets, 1), c_int64_t)); go to 900",
              "    end if"]
    if kind == "grid":
        L += [f"    if (size(shape) /= {d}) then",
              f"      call fail(err, RM_NUFFT_LENGTH, 'shape', 'axis count must fit the dimension', "
              f"{d}_c_int64_t, int(size(shape), c_int64_t)); go to 900",
              "    end if",
              "    deallocate(shp); allocate(shp(size(shape))); shp = int(shape, c_size_t)"]
    L.append("    unc = present(std_strengths) .or. present(std_points) .or. present(variance)"
             if unc_ok else "    unc = .false.")
    blk = len(L)
    sn = f"size({valname}) / n_vectors" if kind == "batch" else f"size({valname})"
    L += ["    if (unc) then",
          "      deallocate(zs, zp, var)",
          f"      allocate(zs(max({sn}, 1)), zp(max(size(points), 1)))",
          "      zs = 0; zp = 0",
          "      if (present(std_strengths)) then",
          f"        if (size(std_strengths) /= {sn}) then",
          "          call fail(err, RM_NUFFT_LENGTH, 'std_dev', 'length must fit the values', "
          f"int({sn}, c_int64_t), int(size(std_strengths), c_int64_t)); go to 900",
          "        end if",
          "        zs(1:size(std_strengths)) = std_strengths",
          "      end if",
          "      if (present(std_points)) then",
          "        if (size(std_points) /= size(points)) then",
          "          call fail(err, RM_NUFFT_LENGTH, 'point_std_dev', 'length must fit the points', "
          "int(size(points), c_int64_t), int(size(std_points), c_int64_t)); go to 900",
          "        end if",
          "        zp(1:size(std_points)) = reshape(std_points, [size(std_points)])",
          "      end if"]
    nv = "size(out) / n_vectors" if kind == "batch" else "size(out)"
    L += [f"      allocate(var(3, max({nv}, 1)))",
          "      var = 0",
          "    end if"]
    if not unc_ok:
        del L[blk:]
    if kind == "line":
        modes = "size(out)" if t == 1 else "size(modes)"
        L += [f"    block",
              f"      integer(c_size_t) :: m",
              f"      m = int({modes}, c_size_t)",
              "      if (unc) m = 2 * m + 1",
              f"      st = rm_nufft_scratch_len{suf}(m, e, nscr, err)",
              "    end block",
              "    if (st /= 0) go to 800"]
    elif kind == "batch":
        L += ["    block",
              "      integer(c_size_t) :: m",
              "      m = int(size(out) / n_vectors, c_size_t)" if t == 1
              else "      m = int(size(modes) / n_vectors, c_size_t)",
              "      if (unc) m = 2 * m + 1",
              f"      st = rm_nufft_scratch_len{suf}(m, e, nscr, err)",
              "    end block",
              "    if (st /= 0) go to 800",
              "    deallocate(order); allocate(order(max(npt, 1_c_size_t))); nord = npt"]
    elif kind == "grid":
        L += [f"    st = rm_nufft_grid_scratch_len_{d}d{suf}(shp, e, nscr, err)",
              "    if (st /= 0) go to 800"]
    elif kind == "t3":
        L += [f"    st = rm_nufft_nufft3_scratch_len_{d}d{suf}(points, npt, targets, ntg, e, nscr, err)",
              "    if (st /= 0) go to 800"]
    L += ["    if (nscr > 0) then", "      deallocate(scratch); allocate(scratch(nscr))", "    end if"]

    def call(u):
        c = ["points", "npt", valname, "nval"]
        if u:
            c += ["zs", "nval / int(n_vectors, c_size_t)" if kind == "batch" else "nval", "zp", "npt"]
        if kind == "grid":
            c.append("shp")
        if kind == "t3":
            c += ["targets", "ntg"]
        if kind == "batch":
            c.append("int(n_vectors, c_size_t)")
        c.append("sg")
        if kind != "direct":
            c.append("e")
        if kind == "batch":
            c.append("mo")
        c += ["out", "int(size(out), c_size_t)"]
        if u:
            c += ["var", "int(size(var, 2), c_size_t)"]
        if kind == "batch":
            c += ["order", "nord"]
        if kind != "direct":
            c += ["scratch", "int(size(scratch), c_size_t)"]
        c.append("err")
        return f"{cname(u)}({', '.join(c)})"

    if unc_ok:
        L += ["    if (unc) then", f"      st = {call(True)}", "    else", f"      st = {call(False)}", "    end if"]
    else:
        L.append(f"    st = {call(False)}")
    L.append("    if (st /= 0) go to 800")
    if unc_ok:
        L += ["    if (present(variance)) then",
              "      if (size(variance, 1) < 3 .or. size(variance, 2) < size(var, 2)) then",
              "        call fail(err, RM_NUFFT_LENGTH, 'variance', 'array is too small', "
              "int(size(var, 2), c_int64_t), int(size(variance, 2), c_int64_t)); go to 900",
              "      end if",
              "      variance(1:3, 1:size(var, 2)) = var",
              "    end if"]
    L += ["    go to 900", "800 call set_status(err, st)", "900 status = int(err%kind)",
          "    if (present(error)) error = err", f"  end subroutine {name}_{pn}\n"]
    return name, "\n".join(L)


specs = [("direct", t, 1) for t in (1, 2)] + [("line", t, 1) for t in (1, 2)]
specs += [("grid", t, d) for d in (2, 3) for t in (1, 2)]
specs += [("t3", 1, d) for d in (1, 2, 3)] + [("batch", t, 1) for t in (1, 2)]

subs, generics = [], {}
for kind, t, d in specs:
    for prec in PRECS:
        nm, txt = wrapper(prec, kind, t, d)
        subs.append(txt)
        generics.setdefault(nm, []).append(f"{nm}_{prec[0]}")

sc = []
for pn, _, suf, _ in PRECS:
    sc.append(f"""  subroutine nufft_scratch_len_{pn}(n, eps, length, status, error)
    integer, intent(in) :: n
    real({pn}), intent(in) :: eps
    integer, intent(out) :: length, status
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    integer(c_size_t) :: len_c
    integer(c_int32_t) :: st
    err = rm_nufft_error(); length = 0; len_c = 0
    if (n < 0) then
      call fail(err, RM_NUFFT_INVALID_INPUT, 'size', 'must not be negative')
    else
      st = rm_nufft_scratch_len{suf}(int(n, c_size_t), eps, len_c, err)
      if (st /= 0) call set_status(err, st)
      if (err%kind == 0) length = int(len_c)
    end if
    status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft_scratch_len_{pn}
""")
    sc.append(f"""  subroutine nufft_grid_scratch_len_{pn}(shape, eps, length, status, error)
    integer, intent(in) :: shape(:)
    real({pn}), intent(in) :: eps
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
        st = rm_nufft_grid_scratch_len_2d{suf}(shp, eps, len_c, err)
      else
        st = rm_nufft_grid_scratch_len_3d{suf}(shp, eps, len_c, err)
      end if
      if (st /= 0) call set_status(err, st)
      if (err%kind == 0) length = int(len_c)
    end if
    status = int(err%kind)
    if (present(error)) error = err
  end subroutine nufft_grid_scratch_len_{pn}
""")
    sc.append(f"""  subroutine polar_{pn}(value, variance, result, status, error)
    complex({pn}), intent(in) :: value
    real({pn}), intent(in) :: variance(3)
    real({pn}), intent(out) :: result(4)
    integer, intent(out) :: status
    type(rm_nufft_error), intent(out), optional :: error
    type(rm_nufft_error) :: err
    type(rm_nufft_polar_value{suf}) :: p
    integer(c_int32_t) :: st
    err = rm_nufft_error(); result = 0
    st = rm_nufft_polar{suf}(rm_nufft_complex{suf}(real(value), aimag(value)), &
      rm_nufft_complex_variance{suf}(variance(1), variance(2), variance(3)), p, err)
    if (st /= 0) call set_status(err, st)
    if (err%kind == 0) result = [p%amplitude, p%amplitude_std_dev, p%phase, p%phase_std_dev]
    status = int(err%kind)
    if (present(error)) error = err
  end subroutine polar_{pn}
""")
for n in ("nufft_scratch_len", "nufft_grid_scratch_len", "polar"):
    generics[n] = [f"{n}_dp", f"{n}_sp"]

HEAD = """! Fortran interface of the ricemath-nufft C library. Points are in radians.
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
"""
FIXED = """  function nufft_error_text(error) result(text)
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

"""


def main():
    open("fortran/src/ricemath_nufft_c.f90", "w", encoding="utf-8").write(raw())
    pub = [f"  public :: {g}\n  interface {g}\n    module procedure {', '.join(ss)}\n  end interface {g}"
           for g, ss in generics.items()]
    text = HEAD + "\n".join(pub) + "\n\ncontains\n\n" + FIXED + "\n".join(subs) + "\n" + "\n".join(sc)
    text += "end module ricemath_nufft\n"
    open("fortran/src/ricemath_nufft.f90", "w", encoding="utf-8").write(text)


main()
