"""Shared checks for real numbers. NumPy is optional and is never imported here."""

from __future__ import annotations

import ctypes
import inspect
import math
import sys
from collections.abc import Callable, Iterable, Mapping
from fractions import Fraction
from typing import Any, SupportsFloat, TypeAlias

from . import _api

Real: TypeAlias = float | int | Fraction | SupportsFloat
Number: TypeAlias = complex | Real


class _DefaultFloat(float):
    """Mark an omitted tolerance while preserving its public default value."""


DEFAULT_EPS = _DefaultFloat(1e-6)

# Size and enum arguments are not real-valued mathematical inputs.
_DISCRETE = {"n", "modes", "shape", "sign", "count", "dimension", "precision", "mode_order"}


def is_float32(value: object) -> bool:
    """Recognize the loaded NumPy scalar type without importing NumPy."""
    numpy = sys.modules.get("numpy")
    scalar = getattr(numpy, "float32", None)
    return scalar is not None and isinstance(value, scalar)


def _rounded(value: int | Fraction, name: str) -> float:
    """Round an exact input, checking integer representability first."""
    try:
        rounded = float(value)
    except OverflowError as error:
        raise _api.NufftOverflowError("overflow", name, "the value does not fit") from error
    if (not isinstance(value, Fraction) or value.denominator == 1) and (
        not math.isfinite(rounded) or int(rounded) != value
    ):
        raise _api.NufftError("invalid_input", name, "integer is not exactly representable")
    return rounded


def checked(value: Any, name: str, precision: int = 64) -> Any:
    """Convert supported scalars and sequences; reject bool and lossy integers."""
    if isinstance(value, bool):
        raise _api.NufftError("invalid_input", name, "bool is not a real number")
    if isinstance(value, (int, Fraction)):
        value = _rounded(value, name)
    elif is_float32(value):
        value = float(value)
    if isinstance(value, complex):
        checked(value.real, name, precision)
        checked(value.imag, name, precision)
    elif isinstance(value, float):
        if precision == 32 and math.isfinite(value) and not math.isfinite(ctypes.c_float(value).value):
            raise _api.NufftOverflowError("overflow", name, "the value does not fit f32")
    elif isinstance(value, Iterable) and not isinstance(value, (str, bytes)):
        return [checked(item, name, precision) for item in value]
    return value


def materialize(value: Any) -> Any:
    """Keep iterable inputs reusable while retaining the original scalar types."""
    if isinstance(value, Iterable) and not isinstance(value, (str, bytes)):
        return [materialize(item) for item in value]
    return value


def scalars(value: Any) -> list[Any]:
    """Collect scalar leaves of the sequences accepted by the binding."""
    if isinstance(value, (str, bytes)) or value is None:
        return []
    if isinstance(value, (int, float, complex, Fraction)) or is_float32(value):
        return [value]
    try:
        return [leaf for item in value for leaf in scalars(item)]
    except TypeError:
        return []


class _Ratio(ctypes.Structure):
    _fields_ = [("num", ctypes.c_int64), ("den", ctypes.c_int64)]


def ratio_scratch(arguments: Mapping[str, Any]) -> Fraction:
    """Call the C ratio form and preserve its exact integer result."""
    eps = Fraction(arguments["eps"])
    for part in (eps.numerator, eps.denominator):
        if not -(2**63) <= part < 2**63:
            raise _api.NufftOverflowError("overflow", "eps", "ratio component does not fit i64")
    output = _Ratio()
    error = _api._Error()
    fn = _api._DLL.rm_nufft_scratch_len_ratio
    fn.restype = ctypes.c_int32
    status = fn(ctypes.c_size_t(_api._size(arguments["n"], "n")),
                _Ratio(eps.numerator, eps.denominator), ctypes.byref(output), ctypes.byref(error))
    if status:
        raise _api._fail(_api._KINDS.get(status, "internal"),
                         error.name.decode("ascii", "replace"), error.reason.decode("ascii", "replace"))
    return Fraction(output.num, output.den)


def dispatch(fn: Callable[..., Any], arguments: dict[str, Any], forms: Mapping[str, str]) -> Any:
    """Choose a precision from supplied real inputs, then call the existing binding."""
    signature = inspect.signature(fn)
    supplied = signature.bind(**arguments)
    # Wrappers pass defaults too. Default eps must not force an otherwise f32 call to f64.
    real_names = [name for name in arguments if name not in _DISCRETE]
    if "modes" in arguments and not isinstance(arguments["modes"], int):
        real_names.append("modes")
    for name in real_names:
        arguments[name] = materialize(arguments[name])
    values = [leaf for name in real_names for leaf in scalars(arguments[name])]
    typed = [value for value in values if not isinstance(value, complex)]
    precision = arguments.get("precision", 64)
    _api._kit(precision)
    if arguments.get("eps") is DEFAULT_EPS:
        typed = [leaf for name in real_names if name != "eps" for leaf in scalars(arguments[name])
                 if not isinstance(leaf, complex)]
    if typed and all(is_float32(value) for value in typed) and forms["f32"] != "-":
        precision = arguments["precision"] = 32
    _api._kit(precision)
    exact = any(isinstance(value, (int, Fraction)) and not isinstance(value, bool) for value in values)
    for name in real_names:
        supplied.arguments[name] = checked(arguments[name], name, precision)
    supplied.arguments["precision"] = precision
    if fn.__name__ == "nufft_scratch_len" and exact and forms["ratio"] != "-" and precision == 64:
        return ratio_scratch(arguments)
    return fn(*supplied.args, **supplied.kwargs)
