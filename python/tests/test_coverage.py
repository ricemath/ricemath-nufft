"""Given each public function of the Rust crate, then Python has a typed, documented function."""

from __future__ import annotations

import inspect
import re
import unittest
from pathlib import Path

import pyrmathnufft as nufft

LIB = Path(__file__).resolve().parents[2] / "src" / "lib.rs"


def rust_functions() -> list[str]:
    text = LIB.read_text(encoding="utf-8")
    names: list[str] = []
    for block in re.findall(r"pub use [^;{]*\{([^}]*)\};", text):
        for item in block.replace("\n", " ").split(","):
            item = item.strip().split("::")[-1]
            if item and item[0].islower() and not item.endswith("_u"):
                names.append(item)
    return names


class Coverage(unittest.TestCase):
    def test_each_rust_function_has_a_python_function(self) -> None:
        names = rust_functions()
        self.assertGreaterEqual(len(names), 15)
        for name in names:
            fn = getattr(nufft, name, None)
            self.assertTrue(callable(fn), name)
            self.assertTrue(fn.__doc__ and "Example" in fn.__doc__, name)
            sig = inspect.signature(fn)
            self.assertIsNot(sig.return_annotation, inspect.Signature.empty, name)
            for p in sig.parameters.values():
                self.assertIsNot(p.annotation, inspect.Parameter.empty, f"{name}.{p.name}")

    def test_plan_is_documented(self) -> None:
        self.assertTrue(inspect.isclass(nufft.Plan1))
        for method in ("set_points", "execute1", "execute2"):
            self.assertTrue(getattr(nufft.Plan1, method).__doc__)
        self.assertTrue(nufft.Plan1.__doc__)


if __name__ == "__main__":
    unittest.main()
