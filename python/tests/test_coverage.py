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
    generated = "\n".join(
        path.read_text(encoding="utf-8") for path in sorted(LIB.parent.glob("generated/*.rs"))
    )
    return rust_function_names(text, generated)


def rust_function_names(text: str, generated: str) -> list[str]:
    """Exclude only number forms declared in generated Rust code."""
    generated_names = set(
        re.findall(r"\bpub fn ([A-Za-z_][A-Za-z0-9_]*(?:_f32|_ratio))\b", generated)
    )
    names: list[str] = []
    for block in re.findall(r"pub use [^;{]*\{([^}]*)\};", text):
        for item in block.replace("\n", " ").split(","):
            item = item.strip().split("::")[-1]
            if (
                item
                and item[0].islower()
                and not item.endswith("_u")
                and item not in generated_names
            ):
                names.append(item)
    return names


class Coverage(unittest.TestCase):
    def test_generated_forms_leave_handwritten_functions_checked(self) -> None:
        text = """pub use line::{nufft1, nufft1_u, nufft1_f32, nufft1_ratio,
            manual_f32, manual_ratio, Plan1};"""
        generated = """pub fn nufft1_f32() {} pub fn nufft1_ratio() {}
            pub fn nufft1_u() {} pub fn nufft1() {}"""
        self.assertEqual(
            rust_function_names(text, generated),
            ["nufft1", "manual_f32", "manual_ratio"],
        )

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
