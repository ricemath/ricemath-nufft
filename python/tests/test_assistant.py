"""The package holds assistant.json, the same as docs/assistant/functions.json."""

from __future__ import annotations

import json
from importlib import resources
from pathlib import Path

import pyrmathnufft

SOURCE = Path(__file__).resolve().parents[2] / "docs" / "assistant" / "functions.json"


def test_package_file_equals_docs() -> None:
    text = resources.files("pyrmathnufft").joinpath("assistant.json").read_text(encoding="utf-8")
    if SOURCE.is_file():
        assert text == SOURCE.read_text(encoding="utf-8")
    data = json.loads(text)
    assert data["library"] == "pyrmathnufft"
    names = {e["function"] for e in data["functions"]}
    assert "nufft1" in names
    assert names <= set(dir(pyrmathnufft))
