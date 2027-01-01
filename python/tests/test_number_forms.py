"""Given the registry, exercise Python dispatch and checked numeric conversion."""

import csv
import subprocess
import sys
import unittest
from fractions import Fraction
from pathlib import Path

import pyrmathnufft as p

ROOT = Path(__file__).resolve().parents[2]


class NumberForms(unittest.TestCase):
    def test_ratio_scratch_is_exact(self) -> None:
        result = p.nufft_scratch_len(16, Fraction(1, 10**9))
        self.assertIsInstance(result, Fraction)
        self.assertEqual(result, p.nufft_scratch_len(16, 1e-9))

    def test_lossy_integer_is_refused(self) -> None:
        for value in (2**53 + 1, Fraction(2**53 + 1)):
            with self.subTest(value=value), self.assertRaises(p.NufftError):
                p.nudft1_direct([value], [1.0], 1)

    def test_zero_denominator(self) -> None:
        with self.assertRaises(ZeroDivisionError):
            p.nufft_scratch_len(16, Fraction(1, 0))

    def test_registry_coverage(self) -> None:
        from pyrmathnufft._generated_forms import FORMS

        with (ROOT / "docs/number-forms.tsv").open() as stream:
            rows = list(csv.DictReader(stream, delimiter="\t"))
        self.assertEqual(set(FORMS), {row["function"] for row in rows})
        for row in rows:
            self.assertTrue(callable(getattr(p, row["function"])))
            for form in ("f32", "ratio", "integer", "uncertain"):
                self.assertEqual(FORMS[row["function"]][form], row[form])

    def test_generator_is_current(self) -> None:
        subprocess.run([sys.executable, "-I", "tools/gen_python_forms.py", "--check"],
                       cwd=ROOT, check=True)


if __name__ == "__main__":
    unittest.main()
