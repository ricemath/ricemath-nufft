"""The package holds assistant.json, the same as docs/assistant/functions.json."""

from __future__ import annotations

import json
import unittest
from importlib import resources
from pathlib import Path

import pyrmathnufft

SOURCE = Path(__file__).resolve().parents[2] / "docs" / "assistant" / "functions.json"


class AssistantData(unittest.TestCase):
    def test_package_file_equals_docs(self) -> None:
        text = resources.files("pyrmathnufft").joinpath("assistant.json").read_text(encoding="utf-8")
        if SOURCE.is_file():
            self.assertEqual(text, SOURCE.read_text(encoding="utf-8"))
        data = json.loads(text)
        self.assertEqual(data["library"], "pyrmathnufft")
        names = {e["function"] for e in data["functions"]}
        self.assertIn("nufft1", names)
        self.assertTrue(names <= set(dir(pyrmathnufft)))


if __name__ == "__main__":
    unittest.main()
