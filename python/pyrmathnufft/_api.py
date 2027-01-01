"""The functions of the package. Each one calls the C library with ctypes.

The buffers of the C library are private: each call makes them and frees them.
The errors of two samples are independent.
"""

from __future__ import annotations

import ctypes
from collections.abc import Iterable, Sequence
from typing import Any, NamedTuple

from . import _lib

_KINDS = {1: "invalid_input", 2: "length", 3: "overflow", 4: "null_pointer", 5: "internal"}
_DLL = _lib.load()
_DLL_LOCK_FREE = True  # The C functions keep no state: any thread may call them.


class NufftError(ValueError):
    """An input error. It has the fields `kind`, `name` and `reason`.

    `kind` is one of "invalid_input", "length", "null_pointer" and "internal".
    For a "length" error, `expected` and `found` hold the two lengths.
    """

    def __init__(self, kind: str, name: str, reason: str, expected: int = 0, found: int = 0) -> None:
        super().__init__(f"{name}: {reason}")
        self.kind = kind
        self.name = name
        self.reason = reason
        self.expected = expected
        self.found = found


class NufftOverflowError(NufftError, OverflowError):
    """A value does not fit. It is also an `OverflowError`; its kind is "overflow"."""


def _fail(kind: str, name: str, reason: str) -> NufftError:
    return NufftOverflowError(kind, name, reason) if kind == "overflow" else NufftError(kind, name, reason)


class _Error(ctypes.Structure):
    _fields_ = [
        ("kind", ctypes.c_int32),
        ("name", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 64),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
    ]


def _structs(c: type[ctypes._SimpleCData[Any]]) -> tuple[Any, Any, Any]:
    class Cx(ctypes.Structure):
        _fields_ = [("re", c), ("im", c)]

    class Var(ctypes.Structure):
        _fields_ = [("re", c), ("im", c), ("covariance", c)]

    class Pol(ctypes.Structure):
        _fields_ = [("amplitude", c), ("amplitude_std_dev", c), ("phase", c), ("phase_std_dev", c)]

    return Cx, Var, Pol


class _Kit:
    """The C types and the symbol suffix of one precision."""

    def __init__(self, precision: int) -> None:
        if precision not in (32, 64):
            raise NufftError("invalid_input", "precision", "must be 32 or 64")
        self.real: Any = ctypes.c_double if precision == 64 else ctypes.c_float
        self.suffix = "" if precision == 64 else "_f32"
        self.cx, self.var, self.pol = _structs(self.real)


_KITS = {32: _Kit(32), 64: _Kit(64)}


def _kit(precision: int) -> _Kit:
    kit = _KITS.get(precision) if isinstance(precision, int) and not isinstance(precision, bool) else None
    if kit is None:
        raise NufftError("invalid_input", "precision", "must be 32 or 64")
    return kit


def _call(kit: _Kit, symbol: str, *args: Any) -> None:
    fn = getattr(_DLL, "rm_nufft_" + symbol + kit.suffix)
    fn.restype = ctypes.c_int32
    err = _Error()
    code = fn(*args, ctypes.byref(err))
    if code != 0:
        name = err.name.decode("ascii", "replace")
        reason = err.reason.decode("ascii", "replace")
        kind = _KINDS.get(code, "internal")
        e = _fail(kind, name, reason)
        e.expected, e.found = int(err.expected), int(err.found)
        raise e


def _size(value: object, name: str) -> int:
    if isinstance(value, bool) or not isinstance(value, int):
        raise NufftError("invalid_input", name, "must be an integer")
    if value < 0:
        raise NufftError("invalid_input", name, "must not be negative")
    if value >= 2**64:
        raise NufftOverflowError("overflow", name, "the value does not fit")
    return value


def _flat(data: object, name: str) -> list[float]:
    out: list[float] = []

    def walk(item: object) -> None:
        if isinstance(item, (int, float)) and not isinstance(item, bool):
            out.append(float(item))
        elif isinstance(item, Iterable) and not isinstance(item, (str, bytes)):
            for sub in item:
                walk(sub)
        else:
            raise NufftError("invalid_input", name, "must hold real numbers")

    from ._number_types import checked

    walk(checked(data, name))
    return out


def _reals(kit: _Kit, data: object, name: str) -> Any:
    values = _flat(data, name)
    return (kit.real * len(values))(*values)


def _complexes(kit: _Kit, data: object, name: str) -> Any:
    if isinstance(data, (str, bytes)) or not isinstance(data, Iterable):
        raise NufftError("invalid_input", name, "must be a sequence of numbers")
    from ._number_types import checked

    values = checked(data, name, 32 if kit.suffix else 64)
    items: list[tuple[float, float]] = []
    for z in values:
        if isinstance(z, bool) or not isinstance(z, (int, float, complex)):
            raise NufftError("invalid_input", name, "must hold numbers")
        c = complex(z)
        items.append((c.real, c.imag))
    arr = (kit.cx * len(items))()
    for i, (re, im) in enumerate(items):
        arr[i].re, arr[i].im = re, im
    return arr


def _n(arr: Any) -> ctypes.c_size_t:
    return ctypes.c_size_t(len(arr))


def _rows(points: object, dim: int, name: str) -> list[float]:
    flat = _flat(points, name)
    if len(flat) % dim:
        raise NufftError("invalid_input", name, "coordinate count must fit the dimension")
    return flat


def _sign(sign: int) -> ctypes.c_int32:
    if isinstance(sign, bool) or sign not in (-1, 1):
        raise NufftError("invalid_input", "sign", "must be -1 or 1")
    return ctypes.c_int32(0 if sign == -1 else 1)


def _std(kit: _Kit, std_dev: Any, point_std_dev: Any, dim: int) -> tuple[Any, Any] | None:
    """Build the two uncertainty arrays, or None when the caller gave none."""
    if std_dev is None and point_std_dev is None:
        return None
    if std_dev is None:
        s = _complexes(kit, [0.0], "std_dev")
    elif isinstance(std_dev, (int, float, complex)) and not isinstance(std_dev, bool):
        c = complex(std_dev)
        s = _complexes(kit, [complex(c.real, c.real) if c.imag == 0 else c], "std_dev")
    else:
        s = _complexes(kit, [complex(v, v) if isinstance(v, (int, float)) else v for v in _iter(std_dev)], "std_dev")
    if point_std_dev is None:
        p = _reals(kit, [0.0] * dim, "point_std_dev")
    elif isinstance(point_std_dev, (int, float)) and not isinstance(point_std_dev, bool):
        p = _reals(kit, [float(point_std_dev)] * dim, "point_std_dev")
    else:
        p = _reals(kit, point_std_dev, "point_std_dev")
    return s, p


def _iter(data: object) -> Iterable[Any]:
    if isinstance(data, (str, bytes)) or not isinstance(data, Iterable):
        raise NufftError("invalid_input", "std_dev", "must be a number or a sequence of numbers")
    return data


def _scratch(kit: _Kit, symbol: str, *args: Any) -> int:
    out = ctypes.c_size_t(0)
    _call(kit, symbol, *args, ctypes.byref(out))
    return int(out.value)


def _line_scratch(kit: _Kit, modes: int, eps: float, uncertain: bool) -> Any:
    work = 2 * modes + 1 if uncertain else modes
    n = _scratch(kit, "scratch_len", ctypes.c_size_t(work), kit.real(eps))
    return (kit.cx * n)()


def _out(kit: _Kit, n: int, uncertain: bool, shared: int | None = None) -> tuple[Any, Any]:
    """The output buffers. A batch has one variance list for all vectors: pass its length."""
    return (kit.cx * n)(), (kit.var * ((n if shared is None else shared) if uncertain else 0))()


def _result(out: Any, var: Any, uncertain: bool) -> Any:
    values = [complex(z.re, z.im) for z in out]
    if not uncertain:
        return values
    return values, [(v.re, v.im, v.covariance) for v in var]


def _eps(kit: _Kit, eps: float) -> Any:
    if isinstance(eps, bool) or not isinstance(eps, (int, float)):
        raise NufftError("invalid_input", "eps", "must be a real number")
    return kit.real(eps)


def nudft1_direct(points: Sequence[float], strengths: Sequence[complex], modes: int, *, sign: int = -1,
                  std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> Any:
    """Type 1 sum, direct: y[k] = sum_j c[j] exp(sign i k x[j]), k from -modes//2.

    Units: `points` in radians, `strengths` in the unit of the samples. `std_dev` is one standard
    uncertainty in the unit of the samples (a float, or one per sample; a complex value holds the
    real and the imaginary one); `point_std_dev` is in radians. The errors are independent.
    With either one the result is `(values, variances)`; each variance is
    `(var Re, var Im, covariance)`.

    Example: `nudft1_direct([0.0], [1.0], 3)` gives `[(1+0j), (1+0j), (1+0j)]`.
    """
    kit = _kit(precision)
    p = _reals(kit, points, "points")
    c = _complexes(kit, strengths, "strengths")
    s = _std(kit, std_dev, point_std_dev, 1)
    out, var = _out(kit, _size(modes, "size"), s is not None)
    if s is None:
        _call(kit, "nudft1_direct", p, _n(p), c, _n(c), _sign(sign), out, _n(out))
    else:
        _call(kit, "nudft1_direct_u", p, _n(p), c, _n(c), s[0], _n(s[0]), s[1], _n(s[1]), _sign(sign),
              out, _n(out), var, _n(var))
    return _result(out, var, s is not None)


def nudft2_direct(points: Sequence[float], modes: Sequence[complex], *, sign: int = -1,
                  precision: int = 64) -> list[complex]:
    """Type 2 sum, direct: y[j] = sum_k f[k] exp(sign i k x[j]). Points in radians.

    This function has no `std_dev`: the Rust crate has no uncertainty form of it.

    Example: `nudft2_direct([0.0], [1.0, 1.0, 1.0])` gives `[(3+0j)]`.
    """
    kit = _kit(precision)
    p = _reals(kit, points, "points")
    m = _complexes(kit, modes, "modes")
    out, _ = _out(kit, len(p), False)
    _call(kit, "nudft2_direct", p, _n(p), m, _n(m), _sign(sign), out, _n(out))
    return _result(out, None, False)  # type: ignore[no-any-return]


def nufft_scratch_len(n: int, eps: float = 1e-6, *, precision: int = 64) -> int:
    """Work memory, in complex numbers, that a one-dimensional transform of `n` modes needs.

    Example: `nufft_scratch_len(16, 1e-6) > 0`.
    """
    kit = _kit(precision)
    return _scratch(kit, "scratch_len", ctypes.c_size_t(_size(n, "n")), _eps(kit, eps))


def nufft_grid_scratch_len(shape: Sequence[int], eps: float = 1e-6, *, precision: int = 64) -> int:
    """Work memory, in complex numbers, for a grid of two or three axes.

    Example: `nufft_grid_scratch_len((4, 4), 1e-6) > 0`.
    """
    kit = _kit(precision)
    dims = [_size(v, "shape") for v in shape]
    if len(dims) not in (2, 3):
        raise NufftError("invalid_input", "shape", "axis count must fit the dimension")
    arr = (ctypes.c_size_t * len(dims))(*dims)
    return _scratch(kit, f"grid_scratch_len_{len(dims)}d", arr, _eps(kit, eps))


def nufft3_scratch_len(points: Sequence[float], targets: Sequence[float], eps: float = 1e-6, *,
                       dimension: int = 1, precision: int = 64) -> int:
    """Work memory, in complex numbers, for a type 3 transform. Points and targets in radians.

    Example: `nufft3_scratch_len([0.0, 1.0], [0.0, 2.0], 1e-6) > 0`.
    """
    kit = _kit(precision)
    d = _dim(dimension)
    p = _reals(kit, _rows(points, d, "points"), "points")
    t = _reals(kit, _rows(targets, d, "targets"), "targets")
    return _scratch(kit, f"nufft3_scratch_len_{d}d", p, ctypes.c_size_t(len(p) // d), t,
                    ctypes.c_size_t(len(t) // d), _eps(kit, eps))


def _dim(dimension: int) -> int:
    if isinstance(dimension, bool) or dimension not in (1, 2, 3):
        raise NufftError("invalid_input", "dimension", "must be 1, 2 or 3")
    return dimension


def nufft1(points: Sequence[float], strengths: Sequence[complex], modes: int, *, sign: int = -1,
           eps: float = 1e-6, std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> Any:
    """Type 1 transform in one dimension, to the relative error `eps`.

    Units: `points` in radians, `strengths` in the unit of the samples. `std_dev` and
    `point_std_dev` work as in `nudft1_direct`; the errors of two samples are independent.
    With either one the result is `(values, variances)`. The uncertainty of the position uses
    the first derivative.

    Example: `nufft1([0.0], [1.0], 3)` gives three values close to `1+0j`.
    """
    kit = _kit(precision)
    p = _reals(kit, points, "points")
    c = _complexes(kit, strengths, "strengths")
    s = _std(kit, std_dev, point_std_dev, 1)
    m = _size(modes, "size")
    e = _eps(kit, eps)
    out, var = _out(kit, m, s is not None)
    scratch = _line_scratch(kit, m, e.value, s is not None)
    if s is None:
        _call(kit, "nufft1", p, _n(p), c, _n(c), _sign(sign), e, out, _n(out), scratch, _n(scratch))
    else:
        _call(kit, "nufft1_u", p, _n(p), c, _n(c), s[0], _n(s[0]), s[1], _n(s[1]), _sign(sign), e,
              out, _n(out), var, _n(var), scratch, _n(scratch))
    return _result(out, var, s is not None)


def nufft2(points: Sequence[float], modes: Sequence[complex], *, sign: int = -1, eps: float = 1e-6,
           std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> Any:
    """Type 2 transform in one dimension. `std_dev` is the uncertainty of the modes.

    Units: `points` in radians. With `std_dev` or `point_std_dev` the result is
    `(values, variances)`.

    Example: `nufft2([0.0], [1.0, 1.0, 1.0])` gives one value close to `3+0j`.
    """
    kit = _kit(precision)
    p = _reals(kit, points, "points")
    c = _complexes(kit, modes, "modes")
    s = _std(kit, std_dev, point_std_dev, 1)
    e = _eps(kit, eps)
    out, var = _out(kit, len(p), s is not None)
    scratch = _line_scratch(kit, len(c), e.value, s is not None)
    if s is None:
        _call(kit, "nufft2", p, _n(p), c, _n(c), _sign(sign), e, out, _n(out), scratch, _n(scratch))
    else:
        _call(kit, "nufft2_u", p, _n(p), c, _n(c), s[0], _n(s[0]), s[1], _n(s[1]), _sign(sign), e,
              out, _n(out), var, _n(var), scratch, _n(scratch))
    return _result(out, var, s is not None)


def _grid(kind: int, dim: int, points: Any, values: Any, shape: Sequence[int], sign: int, eps: float,
          std_dev: Any, point_std_dev: Any, precision: int) -> Any:
    kit = _kit(precision)
    dims = [_size(v, "shape") for v in shape]
    if len(dims) != dim:
        raise NufftError("invalid_input", "shape", "axis count must fit the dimension")
    shp = (ctypes.c_size_t * dim)(*dims)
    p = _reals(kit, _rows(points, dim, "points"), "points")
    c = _complexes(kit, values, "strengths" if kind == 1 else "modes")
    s = _std(kit, std_dev, point_std_dev, dim)
    e = _eps(kit, eps)
    count = 1
    for v in dims:
        count *= v
    if kind == 1 and count >= 2**40:
        raise NufftOverflowError("overflow", "shape", "size overflow")
    out, var = _out(kit, count if kind == 1 else len(p) // dim, s is not None)
    scratch = (kit.cx * _scratch(kit, f"grid_scratch_len_{dim}d", shp, e))()
    npts = ctypes.c_size_t(len(p) // dim)
    nv = _n(c)
    name = f"nufft{kind}_{dim}d"
    if s is None:
        _call(kit, name, p, npts, c, nv, shp, _sign(sign), e, out, _n(out), scratch, _n(scratch))
    else:
        npd = ctypes.c_size_t(len(s[1]) // dim)
        _call(kit, name + "_u", p, npts, c, nv, s[0], _n(s[0]), s[1], npd, shp, _sign(sign), e,
              out, _n(out), var, _n(var), scratch, _n(scratch))
    return _result(out, var, s is not None)


def nufft1_2d(points: Sequence[Any], strengths: Sequence[complex], shape: Sequence[int], *, sign: int = -1,
              eps: float = 1e-6, std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> Any:
    """Type 1 transform on a grid of two axes. `points` hold (x, y) pairs in radians.

    `shape` is (n0, n1). The result has n0*n1 values, the last axis fastest. `point_std_dev` is one
    value, or one value for each axis, or one (x, y) pair for each point.

    Example: `nufft1_2d([(0.0, 0.0)], [1.0], (2, 2))` gives four values close to `1+0j`.
    """
    return _grid(1, 2, points, strengths, shape, sign, eps, std_dev, point_std_dev, precision)


def nufft2_2d(points: Sequence[Any], modes: Sequence[complex], shape: Sequence[int], *, sign: int = -1,
              eps: float = 1e-6, std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> Any:
    """Type 2 transform on a grid of two axes. One value for each (x, y) point, in radians.

    Example: `nufft2_2d([(0.0, 0.0)], [1.0] * 4, (2, 2))` gives one value close to `4+0j`.
    """
    return _grid(2, 2, points, modes, shape, sign, eps, std_dev, point_std_dev, precision)


def nufft1_3d(points: Sequence[Any], strengths: Sequence[complex], shape: Sequence[int], *, sign: int = -1,
              eps: float = 1e-6, std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> Any:
    """Type 1 transform on a grid of three axes. `points` hold (x, y, z) triples in radians.

    Example: `nufft1_3d([(0.0, 0.0, 0.0)], [1.0], (2, 2, 2))` gives eight values close to `1+0j`.
    """
    return _grid(1, 3, points, strengths, shape, sign, eps, std_dev, point_std_dev, precision)


def nufft2_3d(points: Sequence[Any], modes: Sequence[complex], shape: Sequence[int], *, sign: int = -1,
              eps: float = 1e-6, std_dev: Any = None, point_std_dev: Any = None, precision: int = 64) -> Any:
    """Type 2 transform on a grid of three axes. One value for each (x, y, z) point, in radians.

    Example: `nufft2_3d([(0.0, 0.0, 0.0)], [1.0] * 8, (2, 2, 2))` gives one value close to `8+0j`.
    """
    return _grid(2, 3, points, modes, shape, sign, eps, std_dev, point_std_dev, precision)


def nufft3(points: Sequence[Any], strengths: Sequence[complex], targets: Sequence[Any], *, dimension: int = 1,
           sign: int = -1, eps: float = 1e-6, std_dev: Any = None, point_std_dev: Any = None,
           precision: int = 64) -> Any:
    """Type 3 transform: from points to any target frequencies, in 1, 2 or 3 dimensions.

    Points are in radians, targets in radians per unit of the points. One value for each target.

    Example: `nufft3([0.0], [1.0], [0.0, 1.0])` gives two values close to `1+0j` and `exp(-1j)`.
    """
    kit = _kit(precision)
    d = _dim(dimension)
    p = _reals(kit, _rows(points, d, "points"), "points")
    t = _reals(kit, _rows(targets, d, "targets"), "targets")
    c = _complexes(kit, strengths, "strengths")
    s = _std(kit, std_dev, point_std_dev, d)
    e = _eps(kit, eps)
    npts, ntg = ctypes.c_size_t(len(p) // d), ctypes.c_size_t(len(t) // d)
    out, var = _out(kit, len(t) // d, s is not None)
    scratch = (kit.cx * _scratch(kit, f"nufft3_scratch_len_{d}d", p, npts, t, ntg, e))()
    name = f"nufft3_{d}d"
    if s is None:
        _call(kit, name, p, npts, c, _n(c), t, ntg, _sign(sign), e, out, _n(out), scratch, _n(scratch))
    else:
        npd = ctypes.c_size_t(len(s[1]) // d)
        _call(kit, name + "_u", p, npts, c, _n(c), s[0], _n(s[0]), s[1], npd, t, ntg, _sign(sign), e,
              out, _n(out), var, _n(var), scratch, _n(scratch))
    return _result(out, var, s is not None)


def _mode_order(mode_order: str) -> ctypes.c_int32:
    if mode_order not in ("rising", "fft"):
        raise NufftError("invalid_input", "mode_order", "must be rising or fft")
    return ctypes.c_int32(0 if mode_order == "rising" else 1)


def _batch(kind: int, points: Any, values: Any, modes: int | None, count: int, sign: int, eps: float,
           mode_order: str, std_dev: Any, point_std_dev: Any, precision: int) -> Any:
    kit = _kit(precision)
    p = _reals(kit, points, "points")
    c = _complexes(kit, values, "strengths" if kind == 1 else "modes")
    k = _size(count, "count")
    if k == 0:
        raise NufftError("invalid_input", "count", "must not be zero")
    if modes is None:
        modes = len(c) // k
    m = _size(modes, "size")
    s = _std(kit, std_dev, point_std_dev, 1)
    e = _eps(kit, eps)
    n = m if kind == 1 else len(p)
    out, var = _out(kit, n * k, s is not None, n)
    scratch = _line_scratch(kit, m, e.value, s is not None)
    order = (ctypes.c_size_t * len(p))()
    name = f"nufft{kind}_batch"
    head = (p, _n(p), c, _n(c))
    tail = (ctypes.c_size_t(k), _sign(sign), e, _mode_order(mode_order))
    if s is None:
        _call(kit, name, *head, *tail, out, _n(out), order, _n(order), scratch, _n(scratch))
    else:
        _call(kit, name + "_u", *head, s[0], _n(s[0]), s[1], _n(s[1]), *tail, out, _n(out), var, _n(var),
              order, _n(order), scratch, _n(scratch))
    return _result(out, var, s is not None)


def nufft1_batch(points: Sequence[float], strengths: Sequence[complex], modes: int, *, count: int = 1,
                 sign: int = -1, eps: float = 1e-6, mode_order: str = "rising", std_dev: Any = None,
                 point_std_dev: Any = None, precision: int = 64) -> Any:
    """Type 1 for `count` vectors that share the points. `strengths` holds the vectors one after another.

    `mode_order` is "rising" or "fft". The result holds `count * modes` values.

    Example: `nufft1_batch([0.0], [1.0, 2.0], 3, count=2)` gives six values.
    """
    return _batch(1, points, strengths, modes, count, sign, eps, mode_order, std_dev, point_std_dev, precision)


def nufft2_batch(points: Sequence[float], modes: Sequence[complex], *, count: int = 1, sign: int = -1,
                 eps: float = 1e-6, mode_order: str = "rising", std_dev: Any = None,
                 point_std_dev: Any = None, precision: int = 64) -> Any:
    """Type 2 for `count` mode vectors that share the points.

    Example: `nufft2_batch([0.0], [1.0] * 6, count=2)` gives two values close to `3+0j`.
    """
    return _batch(2, points, modes, None, count, sign, eps, mode_order, std_dev, point_std_dev, precision)


class Polar(NamedTuple):
    """Amplitude and phase with their standard uncertainties. The phase is in radians."""

    amplitude: float
    amplitude_std_dev: float
    phase: float
    phase_std_dev: float


def polar(value: complex, variance: Sequence[float], *, precision: int = 64) -> Polar:
    """Amplitude and phase of `value`, with their standard uncertainties.

    `variance` is `(var Re, var Im, covariance)`, in the square of the unit of `value`. At a value that
    is zero within its uncertainty the function raises `NufftError` for `variance`.

    Example: `polar(3+4j, (0.0, 0.0, 0.0)).amplitude` is `5.0`.
    """
    kit = _kit(precision)
    v = _flat(list(variance), "variance")
    if len(v) != 3:
        raise NufftError("invalid_input", "variance", "needs three components")
    if isinstance(value, bool) or not isinstance(value, (int, float, complex)):
        raise NufftError("invalid_input", "value", "must be a number")
    z = complex(value)
    out = kit.pol()
    _call(kit, "polar", kit.cx(z.real, z.imag), kit.var(v[0], v[1], v[2]), ctypes.byref(out))
    return Polar(float(out.amplitude), float(out.amplitude_std_dev), float(out.phase), float(out.phase_std_dev))


class Plan1:
    """Reuse of the points for many vectors: set the points once, then execute many times.

    Example: `p = Plan1(3); p.set_points([0.0]); p.execute1([1.0])`.
    """

    def __init__(self, modes: int, *, sign: int = -1, eps: float = 1e-6, mode_order: str = "rising",
                 precision: int = 64) -> None:
        nufft_scratch_len(modes, eps, precision=precision)
        _mode_order(mode_order)
        _sign(sign)
        self.modes: int = _size(modes, "modes")
        self._opt: dict[str, Any] = {"sign": sign, "eps": eps, "mode_order": mode_order, "precision": precision}
        self._points: list[float] = []

    def set_points(self, points: Sequence[float]) -> None:
        """Keep the points, in radians, for the next calls."""
        self._points = _flat(points, "points")

    def execute1(self, strengths: Sequence[complex], *, std_dev: Any = None, point_std_dev: Any = None) -> Any:
        """Type 1 for one vector of strengths, on the kept points."""
        return nufft1_batch(self._points, strengths, self.modes, count=1, std_dev=std_dev,
                            point_std_dev=point_std_dev, **self._opt)

    def execute2(self, modes: Sequence[complex], *, std_dev: Any = None, point_std_dev: Any = None) -> Any:
        """Type 2 for one vector of modes, on the kept points."""
        if len(list(modes)) != self.modes:
            raise NufftError("length", "modes", "wrong length", self.modes, len(list(modes)))
        return nufft2_batch(self._points, modes, count=1, std_dev=std_dev, point_std_dev=point_std_dev, **self._opt)
