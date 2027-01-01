"""Given the registry, exercise Python dispatch and checked numeric conversion."""

import csv
import importlib
import re
import subprocess
import sys
import unittest
from fractions import Fraction
from pathlib import Path
from types import SimpleNamespace
from typing import Any
from unittest.mock import patch

import pyrmathnufft as p

ROOT = Path(__file__).resolve().parents[2]


def example(row: dict[str, str]) -> tuple[list[Any], dict[str, Any]]:
    """Translate the real inputs of the registry example to the Python signature."""
    name, text = row["function"], row["example"]
    strength = re.search(r"Complex::new\(([0-9.]+),", text)
    value = float(strength[1]) if strength else 2.0
    points = [0.0, 0.5] if text.startswith("&[0.0, 0.5]") else [0.0]
    eps = re.search(r"(?:Sign::Plus, |eps: )([0-9][0-9.e-]*)", text)
    options = {"eps": float(eps[1]) if eps else 1e-6}
    if name == "nufft_scratch_len":
        return [16, 1e-9], {}
    if name == "nufft_grid_scratch_len":
        return [[3, 4], 1e-9], {}
    if name == "polar":
        return [3.0 + 4.0j, [0.0, 0.0, 0.0]], {}
    if name.startswith("nufft3"):
        return ([points, [1.0], 1e-6] if "scratch" in name
                else [points, [value], [1.0]]), ({} if "scratch" in name else options)
    if name.endswith(("_2d", "_3d")):
        dim = int(name[-2])
        return [[[0.0] * dim], [value], [1] * dim], options
    if name == "nudft1_direct":
        return [points, [value] * len(points), 1], {}
    if name == "nudft2_direct":
        return [points, [value]], {}
    if name in ("nufft1", "nufft1_batch"):
        return [points, [value] * len(points), 3 if "batch" in name else 1], options
    return [points, [value] * (2 if "batch" in name else 1)], options


class Float32(float):
    """A scalar stand-in for testing optional NumPy type discovery without a dependency."""


def single(value: Any) -> Any:
    """Use a single scalar for every real leaf, while preserving shape/count integers."""
    if isinstance(value, float):
        return Float32(value)
    if isinstance(value, list):
        return [single(item) for item in value]
    return value


def convert_points(items: list[Any], convert) -> list[Any]:
    """Convert nested coordinates without changing size arguments."""
    return [convert_points(value, convert) if isinstance(value, list) else convert(value)
            for value in items]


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
        page = (ROOT / "python/README.md").read_text()
        for row in rows:
            self.assertTrue(callable(getattr(p, row["function"])))
            if "-" in (row["ratio"], row["integer"]):
                self.assertIn("`" + row["function"] + "`", page)
            for form in ("f32", "ratio", "integer", "uncertain"):
                self.assertEqual(FORMS[row["function"]][form], row[form])

    def test_every_registry_form_example(self) -> None:
        from pyrmathnufft import _api

        with (ROOT / "docs/number-forms.tsv").open() as stream:
            rows = list(csv.DictReader(stream, delimiter="\t"))
        for row in rows:
            name = row["function"]
            fn, plain = getattr(p, name), getattr(_api, name)
            args, options = example(row)
            with self.subTest(name=name, form="plain"):
                self.assertEqual(fn(*args, **options), plain(*args, **options))
            if row["f32"] != "-":
                self.check_single_example(name, fn, plain, args, options)
            for form, convert in (("ratio", Fraction), ("integer", int)):
                if row[form] != "-":
                    self.check_exact_example(name, form, convert, fn, plain, args, options)
            if row["uncertain"] != "-":
                with self.subTest(name=name, form="uncertain"):
                    self.assertEqual(fn(*args, std_dev=0.0, **options),
                                     plain(*args, std_dev=0.0, **options))

    def check_single_example(self, name, fn, plain, args, options) -> None:
        single_args = single(args)
        single_options = {key: single(value) for key, value in options.items()}
        # Registry f64 examples below the native f32 accuracy floor must fail.
        eps = options.get("eps", args[-1] if "scratch" in name else None)
        with self.subTest(name=name, form="f32"), patch.dict(
                sys.modules, {"numpy": SimpleNamespace(float32=Float32)}):
            if eps is not None and eps < 1e-5:
                with self.assertRaises(p.NufftError):
                    fn(*single_args, **single_options)
                # Then exercise a valid tolerance through the same native form.
                if "eps" in options:
                    single_options["eps"] = Float32(1e-4)
                else:
                    single_args[-1] = Float32(1e-4)
            self.assertEqual(fn(*single_args, **single_options),
                             plain(*single_args, **single_options, precision=32))

    def check_exact_example(self, name, form, convert, fn, plain,
                            args: list[Any], options: dict[str, Any]) -> None:
        # Convert real point coordinates; sizes and enum arguments stay integers.
        exact_args = args.copy()
        if name == "nufft_scratch_len":
            exact_args[1] = Fraction(1, 10**9) if form == "ratio" else 0
        else:
            exact_args[0] = convert_points(args[0], convert)
        with self.subTest(name=name, form=form):
            if form == "integer" and name == "nufft_scratch_len":
                with self.assertRaises(p.NufftError):
                    fn(*exact_args, **options)
            else:
                rounded_args = exact_args.copy()
                if name == "nufft_scratch_len":
                    rounded_args[1] = float(exact_args[1])
                else:
                    rounded_args[0] = convert_points(exact_args[0], float)
                self.assertEqual(fn(*exact_args, **options), plain(*rounded_args, **options))

    def test_bool_and_overflow(self) -> None:
        for value in (True, False):
            with self.assertRaises(p.NufftError):
                p.nudft1_direct([value], [1.0], 1)
            with self.assertRaises(p.NufftError):
                p.nudft1_direct([0.0], [value], 1)
        with self.assertRaises(p.NufftOverflowError):
            p.nudft1_direct([1e39], [1.0], 1, precision=32)
        with self.assertRaises(p.NufftOverflowError):
            p.nudft1_direct([0.0], [1e39 + 0j], 1, precision=32)
        with self.assertRaises(p.NufftError):
            p.nufft_scratch_len(16, Fraction(2**53 + 1))

    def test_invalid_precision_is_not_hidden_by_inference(self) -> None:
        with patch.dict(sys.modules, {"numpy": SimpleNamespace(float32=Float32)}):
            precisions: list[Any] = [True, 16, "32"]
            for precision in precisions:
                with self.subTest(precision=precision), self.assertRaises(p.NufftError):
                    p.nudft1_direct([Float32(0)], [Float32(1)], 1, precision=precision)

    def test_iterables_keep_their_values(self) -> None:
        expected = p.nudft1_direct([0.0, 0.5], [2.0, 2.0], 3)
        call: Any = p.nudft1_direct
        self.assertEqual(call(iter([0.0, 0.5]), iter([2.0, 2.0]), 3), expected)

    def test_no_implicit_numpy_import(self) -> None:
        code = "import sys; import pyrmathnufft; assert 'numpy' not in sys.modules"
        subprocess.run([sys.executable, "-c", code], check=True)

    def test_real_numpy_arrays_and_mixed_types(self) -> None:
        try:
            np = importlib.import_module("numpy")
        except ImportError:
            self.skipTest("optional NumPy is not installed")
        from pyrmathnufft import _api
        args = (np.array([0.0, 0.5], dtype=np.float32), np.array([2.0, 2.0], dtype=np.float32), 3)
        self.assertEqual(p.nudft1_direct(*args),
                         _api.nudft1_direct(args[0].tolist(), args[1].tolist(), 3, precision=32))
        mixed = [np.float32(0.0), 0.5]
        self.assertEqual(p.nudft1_direct(mixed, [2.0, 2.0], 3),
                         _api.nudft1_direct([0.0, 0.5], [2.0, 2.0], 3))
        with self.assertRaises(p.NufftError):
            p.nudft1_direct([2**53 + 1, 0.5], [2.0, 2.0], 3)

    def test_generator_is_current(self) -> None:
        subprocess.run([sys.executable, "-I", "tools/gen_python_forms.py", "--check"],
                       cwd=ROOT, check=True)

    def test_assistant_examples_support_number_hints(self) -> None:
        """Given generated numeric unions, the assistant examples and self-test still pass."""
        for mode in ([], ["--self-test"]):
            with self.subTest(mode=mode):
                subprocess.run(
                    [sys.executable, "tools/check_assistant.py", "pyrmathnufft", *mode],
                    cwd=ROOT, check=True,
                )


if __name__ == "__main__":
    unittest.main(defaultTest=NumberForms.__name__)
