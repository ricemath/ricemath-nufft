"""Find and load the C library. The wheel holds it in the _lib folder next to this file."""

from __future__ import annotations

import ctypes
import os
import sys
from pathlib import Path


def _names() -> list[str]:
    if sys.platform == "win32":
        return ["ricemath_nufft_capi.dll"]
    if sys.platform == "darwin":
        return ["libricemath_nufft_capi.dylib"]
    return ["libricemath_nufft_capi.so"]


def load() -> ctypes.CDLL:
    """Load the library: the _lib folder, then RICEMATH_NUFFT_LIB, then the package folder, then the build folders."""
    here = Path(__file__).resolve().parent
    found: list[Path] = [here / "_lib" / name for name in _names()]
    env = os.environ.get("RICEMATH_NUFFT_LIB")
    if env:
        found.append(Path(env))
    for name in _names():
        found.append(here / name)
        for profile in ("release", "debug"):
            found.append(here.parents[1] / "target" / profile / name)
    for path in found:
        if path.is_file():
            return ctypes.CDLL(str(path))
    raise OSError("ricemath-nufft C library not found; build capi/ or set RICEMATH_NUFFT_LIB")
