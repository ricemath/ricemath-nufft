"""Given std_dev values, when each function runs, then the value bits equal those of the plain call."""

from __future__ import annotations

import math
import struct
import unittest
from collections.abc import Callable
from typing import Any

import pyrmathnufft as nufft

P = [0.1, -0.3]
V = [1 + 0.5j, -0.25 + 0.75j]
T = [-1.5, 0.0, 2.5]
P2 = [(0.1, 0.2), (0.3, 0.4)]
P3 = [(0.1, 0.2, 0.3), (0.3, 0.4, 0.5)]


def bits(values: list[complex]) -> list[bytes]:
    return [struct.pack(">dd", z.real, z.imag) for z in values]


def cases() -> list[tuple[str, Callable[..., Any]]]:
    return [
        ("nudft1_direct", lambda **o: nufft.nudft1_direct(P, V, 3, **o)),
        ("nufft1", lambda **o: nufft.nufft1(P, V, 3, **o)),
        ("nufft2", lambda **o: nufft.nufft2(P, V, **o)),
        ("nufft1_2d", lambda **o: nufft.nufft1_2d(P2, V, (2, 2), **o)),
        ("nufft2_2d", lambda **o: nufft.nufft2_2d(P2, [0.5] * 4, (2, 2), **o)),
        ("nufft1_3d", lambda **o: nufft.nufft1_3d(P3, V, (2, 2, 2), **o)),
        ("nufft2_3d", lambda **o: nufft.nufft2_3d(P3, [0.5] * 8, (2, 2, 2), **o)),
        ("nufft3", lambda **o: nufft.nufft3(P, V, T, **o)),
        ("nufft1_batch", lambda **o: nufft.nufft1_batch(P, V + V, 3, count=2, **o)),
        ("nufft2_batch", lambda **o: nufft.nufft2_batch(P, V + V, count=2, **o)),
    ]


class Uncertainty(unittest.TestCase):
    def test_value_bits_equal_and_zero_gives_zero(self) -> None:
        for name, call in cases():
            base = call()
            for std in (0, 0.125, [0.125, 0.25], [0.125 + 0.25j, 0.5]):
                values, variance = call(std_dev=std)
                self.assertEqual(bits(values), bits(base), name)
                if std == 0:
                    self.assertTrue(all(x == 0 for t in variance for x in t), name)
                self.assertEqual(len(variance), len(values), name)

    def test_wrong_std_dev_names_the_argument(self) -> None:
        for name, call in cases():
            for bad in (-1, math.nan, math.inf, [0, -1], [1, 2, 3]):
                with self.assertRaises(nufft.NufftError, msg=f"{name} {bad}") as ctx:
                    call(std_dev=bad)
                self.assertEqual(ctx.exception.name, "std_dev", f"{name} {bad}")
                self.assertTrue(ctx.exception.reason)

    def test_linear_variance_equals_the_direct_sum(self) -> None:
        points = [0.2, -0.7, 1.3]
        values = [1 + 2j, -0.5j, 0.75]
        sd = [0.1 + 0.2j, 0.3 + 0.1j, 0.05 + 0.4j]
        _, variance = nufft.nudft1_direct(points, values, 4, sign=-1, std_dev=sd)
        for i, (vr, vi, cov) in enumerate(variance):
            k = i - 2
            wr = wi = wc = 0.0
            for x, s in zip(points, sd, strict=True):
                c, n = math.cos(k * x), -math.sin(k * x)
                wr += (c * s.real) ** 2 + (n * s.imag) ** 2
                wi += (n * s.real) ** 2 + (c * s.imag) ** 2
                wc += c * n * s.real**2 - n * c * s.imag**2
            self.assertAlmostEqual(vr, wr, places=14)
            self.assertAlmostEqual(vi, wi, places=14)
            self.assertAlmostEqual(cov, wc, places=14)
        _, fast = nufft.nufft1(points, values, 4, eps=1e-12, std_dev=sd)
        for a, b in zip(fast, variance, strict=True):
            for x, y in zip(a, b, strict=True):
                self.assertAlmostEqual(x, y, places=9)

    def test_polar_error_at_zero(self) -> None:
        with self.assertRaises(nufft.NufftError) as ctx:
            nufft.polar(0j, (1.0, 1.0, 0.0))
        self.assertEqual(ctx.exception.name, "variance")


if __name__ == "__main__":
    unittest.main()
