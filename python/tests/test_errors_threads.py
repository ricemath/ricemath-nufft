"""Given an input that Rust rejects, then the exception has kind, name and reason. Also: 4 threads."""

from __future__ import annotations

import ctypes
import math
import unittest
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from typing import Any

import pyrmathnufft as nufft


class Errors(unittest.TestCase):
    def check(self, name: str, kind: str, call: Callable[[], Any]) -> None:
        with self.assertRaises(nufft.NufftError) as ctx:
            call()
        e = ctx.exception
        self.assertIsInstance(e, ValueError)
        self.assertEqual((e.name, e.kind), (name, kind))
        self.assertTrue(e.reason)
        self.assertIn(name, str(e))

    def test_input_errors(self) -> None:
        self.check("points", "invalid_input", lambda: nufft.nufft1([math.nan], [1.0], 3))
        self.check("strengths", "length", lambda: nufft.nudft1_direct([0.0], [], 3))
        self.check("strengths", "invalid_input", lambda: nufft.nufft1([0.0], [math.nan], 3))
        self.check("points", "invalid_input", lambda: nufft.nufft1_2d([0.0], [1.0], (2, 2)))
        self.check("eps", "invalid_input", lambda: nufft.nufft1([0.0], [1.0], 3, eps=0.0))
        self.check("sign", "invalid_input", lambda: nufft.nudft1_direct([0.0], [1.0], 3, sign=0))
        self.check("precision", "invalid_input", lambda: nufft.nufft1([0.0], [1.0], 3, precision=16))
        self.check("mode_order", "invalid_input", lambda: nufft.nufft1_batch([0.0], [1.0], 3, mode_order="x"))
        self.check("count", "invalid_input", lambda: nufft.nufft1_batch([0.0], [1.0], 3, count=0))
        self.check("points", "invalid_input", lambda: nufft.nufft1(["a"], [1.0], 3))  # type: ignore[list-item]

    def test_retained_probe_table(self) -> None:
        """The probes of the other bindings: NaN, bad eps, short input, with kind, name and reason."""
        table = [
            ("NaN point", "points", "invalid_input", lambda: nufft.nufft1([math.nan], [1.0], 3)),
            ("bad eps", "eps", "invalid_input", lambda: nufft.nufft1([0.0], [1.0], 3, eps=0.0)),
            ("bad eps f32", "eps", "invalid_input", lambda: nufft.nufft1([0.0], [1.0], 3, eps=1e-12, precision=32)),
            ("short strengths", "strengths", "length", lambda: nufft.nudft1_direct([0.0], [], 3)),
        ]
        for label, name, kind, call in table:
            with self.subTest(label):
                self.check(name, kind, call)

    def test_native_overflow_probe(self) -> None:
        """A sum that is not finite reaches the native Overflow (not the wrapper size check)."""
        with self.assertRaises(OverflowError) as ctx:
            nufft.nudft1_direct([0.0, 0.0], [1.7e308, 1.7e308], 3)
        self.assertEqual(getattr(ctx.exception, "kind", ""), "overflow")
        self.assertEqual(getattr(ctx.exception, "name", ""), "nudft1_direct")

    def test_native_short_variance_output(self) -> None:
        """The native boundary maps short variance output in both precisions."""
        from pyrmathnufft import _api

        for precision in (32, 64):
            kit = _api._kit(precision)
            points = (kit.real * 1)(0)
            strengths = (kit.cx * 1)(kit.cx(1, 0))
            out = (kit.cx * 3)()
            variance = (kit.var * 2)()
            with self.subTest(precision=precision), self.assertRaises(nufft.NufftError) as ctx:
                _api._call(
                    kit, "nudft1_direct_u", points, ctypes.c_size_t(1),
                    strengths, ctypes.c_size_t(1), strengths, ctypes.c_size_t(1),
                    points, ctypes.c_size_t(1), ctypes.c_int32(1),
                    out, ctypes.c_size_t(3), variance, ctypes.c_size_t(2),
                )
            self.assertEqual((ctx.exception.kind, ctx.exception.name), ("length", "variance"))
            self.assertEqual((ctx.exception.expected, ctx.exception.found), (3, 2))
            self.assertEqual(ctx.exception.reason, "length 2, expected 3")

    def test_length_error_has_the_lengths(self) -> None:
        with self.assertRaises(nufft.NufftError) as ctx:
            nufft.nudft1_direct([0.0], [], 3)
        self.assertEqual((ctx.exception.expected, ctx.exception.found), (1, 0))

    def test_overflow_error_is_an_overflow_error(self) -> None:
        with self.assertRaises(OverflowError) as ctx:
            nufft.nufft1([0.0], [1.0], 2**70)
        self.assertIsInstance(ctx.exception, nufft.NufftError)
        self.assertIsInstance(ctx.exception, ValueError)
        self.assertEqual(getattr(ctx.exception, "kind", ""), "overflow")

    def test_four_threads_agree(self) -> None:
        points = [0.1 * i for i in range(20)]
        values = [complex(i, -i) for i in range(20)]
        base = nufft.nufft1(points, values, 16, eps=1e-9)

        def work() -> list[Any]:
            return [nufft.nufft1(points, values, 16, eps=1e-9) for _ in range(25)]

        with ThreadPoolExecutor(4) as pool:
            for job in [pool.submit(work) for _ in range(4)]:
                for result in job.result():
                    self.assertEqual(result, base)

    def test_plan_matches_batch(self) -> None:
        plan = nufft.Plan1(3)
        plan.set_points([0.1, -0.3])
        v = [1 + 0.5j, -0.25j]
        self.assertEqual(plan.execute1(v), nufft.nufft1_batch([0.1, -0.3], v, 3))
        with self.assertRaises(nufft.NufftError):
            plan.execute2(v)


if __name__ == "__main__":
    unittest.main()
