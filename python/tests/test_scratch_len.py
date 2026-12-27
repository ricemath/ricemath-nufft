"""Given the three scratch length functions, then each gives a positive size that fits its call."""

from __future__ import annotations

import unittest

import pyrmathnufft as nufft

__all__ = ["ScratchLen"]  # the unittest loader finds the class by this name


class ScratchLen(unittest.TestCase):
    def test_nufft_scratch_len(self) -> None:
        small = nufft.nufft_scratch_len(16, 1e-6)
        large = nufft.nufft_scratch_len(256, 1e-6)
        self.assertGreater(small, 0)
        self.assertGreaterEqual(large, small)
        self.assertGreater(nufft.nufft_scratch_len(16, 1e-4, precision=32), 0)
        with self.assertRaises(nufft.NufftError):
            nufft.nufft_scratch_len(16, 0.0)

    def test_nufft_grid_scratch_len(self) -> None:
        self.assertGreater(nufft.nufft_grid_scratch_len((4, 4), 1e-6), 0)
        self.assertGreater(nufft.nufft_grid_scratch_len((4, 4, 4), 1e-6), 0)
        self.assertGreater(nufft.nufft_grid_scratch_len((4, 4), 1e-4, precision=32), 0)

    def test_nufft3_scratch_len(self) -> None:
        points, targets = [0.0, 1.0], [0.0, 2.0]
        self.assertGreater(nufft.nufft3_scratch_len(points, targets, 1e-6), 0)
        self.assertGreater(
            nufft.nufft3_scratch_len(points + points, targets + targets, 1e-6, dimension=2), 0
        )
        self.assertGreater(nufft.nufft3_scratch_len(points, targets, 1e-4, precision=32), 0)


if __name__ == "__main__":
    unittest.main()
