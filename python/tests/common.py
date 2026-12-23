"""Shared helpers: the fixture rows, which tools/oracle makes. No value is typed here."""

from __future__ import annotations

import math
from pathlib import Path
from typing import NamedTuple

FIXTURES = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "values.tsv"


class Row(NamedTuple):
    name: str
    args: list[str]
    error: str
    value: list[float]
    scale: float


def numbers(text: str) -> list[float]:
    return [] if text == "" else [float(v) for v in text.split(",")]


def rows() -> list[Row]:
    lines = FIXTURES.read_text(encoding="utf-8").splitlines()
    out = []
    for line in lines[2:]:
        name, args, error, value, scale = line.split("\t")
        out.append(Row(name, args.split(";"), error, numbers(value), float(scale) if scale else 1.0))
    return out


def pairs(flat: list[float]) -> list[complex]:
    return [complex(flat[i], flat[i + 1]) for i in range(0, len(flat), 2)]


def unpair(values: list[complex]) -> list[float]:
    return [part for z in values for part in (z.real, z.imag)]


def close(actual: list[float], expected: list[float], limit: float) -> None:
    assert len(actual) == len(expected), (len(actual), len(expected))
    for i, (a, b) in enumerate(zip(actual, expected, strict=True)):
        assert math.isfinite(a) and abs(a - b) <= limit, f"{i}: {a} != {b} (limit {limit})"
