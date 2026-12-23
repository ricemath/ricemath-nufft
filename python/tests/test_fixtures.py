"""Given the fixtures, when Python replays them, then the results are those of the Rust crate."""

from __future__ import annotations

import re
import unittest

import pyrmathnufft as nufft

from .common import close, numbers, pairs, rows, unpair


class FixtureReplay(unittest.TestCase):
    def test_transforms_replay_the_fixtures(self) -> None:
        count = 0
        for row in rows():
            m = re.fullmatch(r"type([123])_([123])d", row.name)
            if not m:
                continue
            kind, dim = int(m.group(1)), int(m.group(2))
            sign, extra_text, p, v = row.args
            extra = [int(float(x)) for x in extra_text.split(",")] if kind != 3 else []
            points, values = numbers(p), pairs(numbers(v))
            for precision, eps in ((64, 1e-12), (32, 1e-5)):
                opt = {"sign": int(float(sign)), "eps": eps, "precision": precision}
                if kind == 3:
                    got = nufft.nufft3(points, values, numbers(extra_text), dimension=dim, **opt)
                elif dim == 1:
                    got = (nufft.nufft1(points, values, extra[0], **opt) if kind == 1
                           else nufft.nufft2(points, values, **opt))
                else:
                    fn = getattr(nufft, f"nufft{kind}_{dim}d")
                    got = fn(points, values, extra, **opt)
                close(unpair(got), row.value, 12 * eps * row.scale)
                count += 1
        self.assertGreater(count, 40)

    def test_direct_sums_replay_the_fixtures(self) -> None:
        for row in rows():
            m = re.fullmatch(r"type([12])_1d", row.name)
            if not m:
                continue
            sign, n, p, v = row.args
            points, values = numbers(p), pairs(numbers(v))
            opt = {"sign": int(float(sign))}
            if m.group(1) == "1":
                got = nufft.nudft1_direct(points, values, int(n), **opt)
            else:
                got = nufft.nudft2_direct(points, values, **opt)
            close(unpair(got), row.value, 1e-12 * row.scale)

    def test_polar_replays_the_fixtures(self) -> None:
        seen = 0
        for row in rows():
            if row.name != "polar":
                continue
            re_, im, vr, vi, cov = (float(x) for x in row.args)
            if row.error:
                with self.assertRaises(nufft.NufftError):
                    nufft.polar(complex(re_, im), (vr, vi, cov))
            else:
                got = nufft.polar(complex(re_, im), (vr, vi, cov))
                close(list(got), row.value, 1e-14)
            seen += 1
        self.assertGreater(seen, 0)

    def test_uncertainty_fixture_rows(self) -> None:
        seen = 0
        for row in rows():
            if row.name != "type1_1d_u":
                continue
            n = int(row.args[0])
            points, strengths = numbers(row.args[1]), pairs(numbers(row.args[2]))
            std_dev, moved = pairs(numbers(row.args[3])), numbers(row.args[4])
            values, variance = nufft.nudft1_direct(points, strengths, n, sign=1, std_dev=std_dev, point_std_dev=moved)
            close([x for t in variance for x in t], row.value, 8 * 2.0**-52 * row.scale)
            self.assertEqual(values, nufft.nudft1_direct(points, strengths, n, sign=1))
            _, fast = nufft.nufft1(points, strengths, n, sign=1, eps=1e-6, std_dev=std_dev, point_std_dev=moved)
            close([x for t in fast for x in t], row.value, 1e-6 * row.scale)
            seen += 1
        self.assertGreater(seen, 0)


if __name__ == "__main__":
    unittest.main()
