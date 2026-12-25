"""Run every Python example in python/README.md and verify its documented output."""

from __future__ import annotations

import contextlib
import io
import re
import unittest
from pathlib import Path

import pyrmathnufft as p

README = Path(__file__).resolve().parents[1] / "README.md"
EXAMPLE_RE = re.compile(
    r"```python\n(.*?)```\n\nOutput:\n\n```[^\n]*\n(.*?)```",
    re.DOTALL,
)


class ReadmeExamples(unittest.TestCase):
    def test_readme_examples_match_output(self) -> None:
        text = README.read_text(encoding="utf-8")
        examples = EXAMPLE_RE.findall(text)
        self.assertGreaterEqual(len(examples), 7)
        for idx, (code, expected) in enumerate(examples, 1):
            expected_text = expected.strip()
            with self.subTest(example=idx):
                if expected_text.startswith("NufftError: "):
                    with self.assertRaises(p.NufftError) as ctx:
                        exec(compile(code, f"python/README.md#example-{idx}", "exec"), {})
                    self.assertEqual(f"NufftError: {ctx.exception}", expected_text)
                else:
                    buf = io.StringIO()
                    with contextlib.redirect_stdout(buf):
                        exec(compile(code, f"python/README.md#example-{idx}", "exec"), {})
                    self.assertEqual(buf.getvalue().strip(), expected_text)


if __name__ == "__main__":
    unittest.main()
