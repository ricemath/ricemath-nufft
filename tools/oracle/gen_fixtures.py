"""Write tests/fixtures/values.tsv and its MANIFEST: python3 -I tools/oracle/gen_fixtures.py.

The generator sums each definition with mpmath at 40 digits. No other NUFFT package makes a
value.
Columns: function, args, error, value, scale. Arguments are separated by a semicolon and list
items by a comma. No route calls the crate.
"""

import hashlib
import itertools
import platform
import random
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "values.tsv"
ROWS: list[str] = []


def text(value: object) -> str:
    """Give the text of an argument: a list becomes items with commas."""
    if isinstance(value, (list, tuple)):
        return ",".join(text(v) for v in value)
    if isinstance(value, float):
        return repr(value)
    return str(value)


def row(name: str, args: list[object], value: object, *, error: str = "", scale: str = "") -> None:
    """Add one fixture row."""
    joined = ";".join(text(a) for a in args)
    ROWS.append("\t".join([name, joined, error, text(value), scale]))


mp.mp.dps = 40


def numbers(count: int, seed: int, limit: int, under: int) -> list[float]:
    """Give random fractions that are exact in f32."""
    chance = random.Random(seed)
    return [chance.randint(-limit, limit) / under for _ in range(count)]


def cases(dims: int) -> list[list[tuple[float, ...]]]:
    """Give lists of points: random, all equal, repeated, one point, and none."""
    flat = numbers(20 * dims, dims, 3217, 1024)
    points = [tuple(flat[i : i + dims]) for i in range(0, len(flat), dims)]
    return [points, points[:1] * 5, points[:3] * 2, points[:1], []]


def add(
    name: str,
    args: list[object],
    ins: list[tuple[float, ...]],
    outs: list[tuple[float, ...]],
    c: list[complex],
) -> None:
    """Sum c e^(+- i in . out) for each output, for both signs."""
    flat = [v for p in ins for v in p]
    far = max(
        (abs(sum(a * b for a, b in zip(p, q, strict=True))) for p in ins for q in outs), default=0.0
    )
    size = repr(max(1.0, sum(abs(v) for v in c)) * (1.0 + far))
    for sign in (-1, 1):
        found = []
        for q in outs:
            terms = [
                mp.mpc(v)
                * mp.expj(sign * mp.fsum(mp.mpf(a) * b for a, b in zip(p, q, strict=True)))
                for p, v in zip(ins, c, strict=True)
            ]
            y = mp.fsum(terms)
            found += [float(mp.re(y)), float(mp.im(y))]
        parts = [p for v in c for p in (v.real, v.imag)]
        row(name, [sign, *args, flat, parts], found, scale=size)


def strengths(n: int, seed: int) -> list[complex]:
    """Give complex numbers."""
    parts = numbers(2 * n, seed, 128, 64)
    return [complex(a, b) for a, b in zip(parts[::2], parts[1::2], strict=True)]


def grid(shape: tuple[int, ...]) -> list[tuple[int, ...]]:
    """Give the modes, each axis from -(n // 2) up, last axis fastest."""
    return list(itertools.product(*(range(-(n // 2), n - n // 2) for n in shape)))


def types() -> None:
    """Rows: sign, modes of each axis, points, values. Type 1, type 2 and type 3 (targets)."""
    for shape in ((1,), (8,), (9,), (3, 4), (2, 3, 4)):
        dims = len(shape)
        modes = grid(shape)
        for number, points in enumerate(cases(dims)):
            add(f"type1_{dims}d", [list(shape)], points, modes, strengths(len(points), number))
            values = strengths(len(modes), 50 + number)
            if points:
                flat = [v for p in points for v in p]
                size = [list(shape), flat]
                add2(f"type2_{dims}d", size, modes, points, values)
    for dims in (1, 2, 3):
        targets = [tuple(v * 4 for v in p) for p in cases(dims)[0][:7]]
        for points in cases(dims)[:4]:
            flat = [v for p in targets for v in p]
            add(f"type3_{dims}d", [flat], points, targets, strengths(len(points), 90 + dims))


def add2(
    name: str,
    args: list[object],
    modes: list[tuple[int, ...]],
    points: list[tuple[float, ...]],
    values: list[complex],
) -> None:
    """Add rows of type 2: the sum runs over the modes; the modes are not in the arguments."""
    before = len(ROWS)
    add(name, args, modes, points, values)
    for i in range(before, len(ROWS)):
        cells = ROWS[i].split("\t")
        parts = cells[1].split(";")
        del parts[-2]
        cells[1] = ";".join(parts)
        ROWS[i] = "\t".join(cells)


def variances() -> None:
    """Rows of type1_1d_u: modes, points, strengths, std_dev, point std_dev; three for each mode."""
    points = [p[0] for p in cases(1)[0][:6]]
    c = strengths(6, 7)
    errors = [complex(abs(v.real), abs(v.imag)) for v in strengths(6, 8)]
    for moved in ([0.0] * 6, [abs(v) / 64 for v in numbers(6, 9, 64, 64)]):
        found, big = [], 1.0
        for k in range(-4, 4):
            sums = [mp.mpf(0)] * 3
            for x, v, e, p in zip(points, c, errors, moved, strict=True):
                w = mp.expj(mp.mpf(k) * x)
                slope = 1j * k * mp.mpc(v) * w * p
                for part in (w * e.real, 1j * w * e.imag, slope):
                    sums[0] += part.real**2
                    sums[1] += part.imag**2
                    sums[2] += part.real * part.imag
            found += [float(s) for s in sums]
            big = max(big, float(sums[0] + sums[1]))
        flat = [[q for v in part for q in (v.real, v.imag)] for part in (c, errors)]
        row("type1_1d_u", [8, points, *flat, moved], found, scale=repr(big * 16))


def polar() -> None:
    """Rows of polar: re, im, var re, var im, covariance; amplitude, u, phase, u."""
    for re, im in ((3.0, 4.0), (-2.0, 0.5), (0.0, -7.0), (-1.5, -1.5)):
        for a, b, c in ((0.25, 0.25, 0.0), (0.5, 0.125, 0.125), (0.0, 0.0625, 0.0)):
            size = mp.sqrt(mp.mpf(re) ** 2 + mp.mpf(im) ** 2)
            spreads = []
            for f in (lambda x, y: mp.sqrt(x * x + y * y), lambda x, y: mp.arg(mp.mpc(x, y))):
                dx, dy = mp.diff(f, (re, im), (1, 0)), mp.diff(f, (re, im), (0, 1))
                spreads.append(float(mp.sqrt(a * dx**2 + b * dy**2 + 2 * c * dx * dy)))
            value = [float(size), spreads[0], float(mp.arg(mp.mpc(re, im))), spreads[1]]
            row("polar", [re, im, a, b, c], value)


GROUPS = (types, variances, polar)


def main() -> None:
    """Make every group of rows and write the two files."""
    for group in GROUPS:
        group()
    made_with = f"Python {platform.python_version()}, mpmath {mp.__version__}"
    head = [
        f"# generator: tools/oracle/gen_fixtures.py ({made_with})",
        "function\targs\terror\tvalue\tscale",
    ]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(head + ROWS) + "\n", encoding="utf-8")
    lines = ["# sha256, data rows, file"]
    for path, count in ((OUT, len(ROWS)), (Path(__file__).resolve(), 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        lines.append(f"{digest} {count} {path.relative_to(ROOT)}")
    (OUT.parent / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
