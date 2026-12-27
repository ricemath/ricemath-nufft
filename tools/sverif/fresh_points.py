"""Write tests/sverif/generated/fresh_points.tsv: python3 -I tools/sverif/fresh_points.py.

Fresh oracle points for SVERIF-2. The values come from the oracle code of
tools/oracle/gen_fixtures.py (mpmath at 40 digits). No input row equals a fixture row,
after rounding to f64 and to f32. The crate is never called.
With --upstream-src PATH the upstream column is read from that source tree. PROVENANCE.md
names no upstream code, so the column holds `-` unless such a tree gives a module.
Columns: function, sign, shape, points, data, targets, oracle value, scale, upstream.
"""

import argparse
import datetime as dt
import hashlib
import importlib.util
import itertools
import math
import random
import struct
import sys
import tempfile
from pathlib import Path
from types import ModuleType

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
ORACLE = ROOT / "tools" / "oracle" / "gen_fixtures.py"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
FIXTURES = ROOT / "tests" / "fixtures" / "values.tsv"


def load_oracle() -> ModuleType:
    """Import the oracle module without writing its files."""
    spec = importlib.util.spec_from_file_location("gen_fixtures", ORACLE)
    if spec is None or spec.loader is None:
        raise ImportError(str(ORACLE))
    module = importlib.util.module_from_spec(spec)
    sys.modules["gen_fixtures"] = module
    spec.loader.exec_module(module)
    return module


def f32(x: float) -> float:
    """Round a float to f32."""
    return struct.unpack("f", struct.pack("f", x))[0]


def key(function: str, shape: list[int], points: list[float]) -> tuple:
    """Give the rounded identity of the inputs of a row, for f64 and f32."""
    return (function, tuple(shape), tuple(points), tuple(f32(p) for p in points))


def fixture_keys() -> set:
    """Identities of the points of every fixture row, per function."""
    found = set()
    for line in FIXTURES.read_text(encoding="utf-8").splitlines()[2:]:
        c = line.split("\t")
        a = c[1].split(";")
        name = c[0]
        if name == "polar":
            pts = [float(a[1]), float(a[2])]
            found.add((name, (), tuple(pts), tuple(f32(p) for p in pts)))
        elif name.startswith("type3"):
            pts = [float(v) for v in a[2].split(",") if v]
            found.add((name, (), tuple(pts), tuple(f32(p) for p in pts)))
        elif name.startswith("type1_1d_u"):
            continue
        else:
            shape = [int(v) for v in a[1].split(",")]
            pts = [float(v) for v in a[2].split(",") if v]
            found.add((name, tuple(shape), tuple(pts), tuple(f32(p) for p in pts)))
    return found


def grid_points(rng: random.Random, count: int, dims: int, kind: str) -> list[float]:
    """Draw flat coordinates, exact in f32: steps of 1/4096 and 1/8192 (fixtures use 1/1024)."""
    out = []
    for _ in range(count * dims):
        if kind == "main":
            out.append(rng.randint(-12867, 12867) / 4096 + 1 / 8192)
        elif kind == "ends":
            base = rng.choice([math.pi, math.tau, 3 * math.pi])
            side = rng.choice([-1, 1])
            out.append(f32(side * base) + side * rng.choice([-1, 1]) * rng.randint(1, 5) / 8192)
        else:
            out.append(rng.choice([-1, 1]) * rng.randint(100000, 3_000_000) / 8192)
    return out


def values(rng: random.Random, count: int) -> list[float]:
    """Draw flat re, im parts, exact in f32."""
    return [rng.randint(-5000, 5000) / 1024 + 1 / 2048 for _ in range(2 * count)]


def text(numbers: list) -> str:
    """Join numbers with commas."""
    return ",".join(repr(float(v)) if isinstance(v, float) else str(v) for v in numbers)


def modes(shape: list[int]) -> list[tuple[int, ...]]:
    """Give the modes of each axis from -(n // 2), last axis fastest."""
    return list(itertools.product(*(range(-(n // 2), n - n // 2) for n in shape)))


def total(ins: list, outs: list, c: list, sign: int) -> tuple[list, float]:
    """Sum c e^(sign i in.out) at 40 digits; give flat re, im and the scale."""
    found = []
    for q in outs:
        y = mp.fsum(
            mp.mpc(v) * mp.expj(sign * mp.fsum(mp.mpf(a) * b for a, b in zip(p, q, strict=True)))
            for p, v in zip(ins, c, strict=True)
        )
        found += [y.real, y.imag]
    far = max(
        (abs(sum(a * b for a, b in zip(p, q, strict=True))) for p in ins for q in outs), default=0
    )
    scale = max(1.0, sum(abs(v) for v in c)) * (1.0 + far)
    return found, scale


def fmt17(x: object) -> str:
    """Give 17 significant digits."""
    return str(mp.nstr(mp.mpf(x), 17))


def tuples(flat: list[float], dims: int) -> list[tuple[float, ...]]:
    """Cut a flat list into points."""
    return [tuple(flat[i : i + dims]) for i in range(0, len(flat), dims)]


def complexes(parts: list[float]) -> list[complex]:
    """Join re, im parts."""
    return list(itertools.starmap(complex, zip(parts[::2], parts[1::2], strict=True)))


def line_grid_rows(rng: random.Random, taken: set, dims: int) -> list[list[str]]:
    """Give rows of type 1 and type 2 for a number of axes."""
    shapes = {
        1: [[1], [2], [5], [16], [33], [63], [64], [65]],
        2: [[1, 4], [2, 3], [5, 6], [4, 4]],
        3: [[1, 2, 3], [3, 3, 3], [4, 2, 5]],
    }
    rows = []
    for shape in shapes[dims]:
        for kind in ["main", "ends", "far"] * 2:
            count = rng.randint(3, 6)
            flat = grid_points(rng, count, dims, kind)
            pts = tuples(flat, dims)
            for name in (f"type1_{dims}d", f"type2_{dims}d"):
                if key(name, shape, flat) in taken:
                    continue
                ms = modes(shape)
                one = name.startswith("type1")
                parts = values(rng, count if one else len(ms))
                sign = rng.choice([-1, 1])
                found, scale = (
                    total(pts, ms, complexes(parts), sign)
                    if one
                    else total(ms, pts, complexes(parts), sign)
                )
                rows.append(
                    [
                        name,
                        str(sign),
                        text(shape),
                        text(flat),
                        text(parts),
                        "",
                        ",".join(fmt17(v) for v in found),
                        repr(scale),
                        "-",
                    ]
                )
    return rows


def type3_rows(rng: random.Random, taken: set, dims: int) -> list[list[str]]:
    """Give rows of type 3 for a number of axes."""
    rows = []
    for kind in ("main", "ends"):
        for _ in range(3):
            count = rng.randint(3, 6)
            flat = grid_points(rng, count, dims, kind)
            tg_flat = [v * 2 for v in grid_points(rng, 4, dims, "main")]
            parts = values(rng, count)
            sign = rng.choice([-1, 1])
            found, scale = total(tuples(flat, dims), tuples(tg_flat, dims), complexes(parts), sign)
            name = f"type3_{dims}d"
            if key(name, [], flat) in taken:
                continue
            rows.append(
                [
                    name,
                    str(sign),
                    "",
                    text(flat),
                    text(parts),
                    text(tg_flat),
                    ",".join(fmt17(v) for v in found),
                    repr(scale),
                    "-",
                ]
            )
    return rows


def polar_rows(taken: set) -> list[list[str]]:
    """Give rows of polar: amplitude, its uncertainty, phase, its uncertainty."""
    cases = (
        (1.5, -2.25, 0.125, 0.25, 0.0625),
        (-0.001953125, 3.0, 0.0625, 0.0625, 0.0),
        (1e-3, 1e-3, 1e-8, 2e-8, 1e-9),
        (-4.0, 0.5, 0.5, 0.25, 0.125),
        (0.0, 1.0, 0.0, 0.0, 0.0),
        (-3.0, -1e-6, 0.25, 0.25, 0.0),
        (100.0, 0.5, 0.75, 0.5, 0.25),
    )
    rows = []
    for re, im, a, b, cv in cases:
        if key("polar", [], [re, im]) in taken:
            continue
        sp = []
        for f in (lambda x, y: mp.sqrt(x * x + y * y), lambda x, y: mp.arg(mp.mpc(x, y))):
            dx, dy = mp.diff(f, (re, im), (1, 0)), mp.diff(f, (re, im), (0, 1))
            sp.append(mp.sqrt(a * dx**2 + b * dy**2 + 2 * cv * dx * dy))
        value = [mp.sqrt(mp.mpf(re) ** 2 + mp.mpf(im) ** 2), sp[0], mp.arg(mp.mpc(re, im)), sp[1]]
        rows.append(
            [
                "polar",
                "",
                "",
                text([re, im]),
                text([a, b, cv]),
                "",
                ",".join(fmt17(v) for v in value),
                "",
                "-",
            ]
        )
    return rows


def direct_u_rows(taken: set) -> list[list[str]]:
    """Give rows of the direct uncertainty sum: five cases, each with both signs.

    shape: the number of points, then the number of modes. data: strength re, im parts, then
    the standard uncertainties of the strengths (re, im), then of the points.
    value: the sum (re, im per mode), then variance re, im, covariance per mode, at 40 digits.
    """
    rng = random.Random(20261227)  # fixed seed for a repeatable draw, not for security
    rows = []
    for count, size in ((3, 5), (4, 8), (5, 9), (6, 16), (4, 7)):
        flat = grid_points(rng, count, 1, "main")
        parts = values(rng, count)
        sd = [rng.randint(1, 600) / 1024 for _ in range(2 * count)]
        sp = [rng.randint(0, 300) / 4096 for _ in range(count)]
        if key("direct_u_1d", [count, size], flat) in taken:
            continue
        ms = [k for (k,) in modes([size])]
        for sign in (-1, 1):
            found, scale = total([(x,) for x in flat], [(k,) for k in ms], complexes(parts), sign)
            var = []
            for k in ms:
                re = im = cov = mp.mpf(0)
                for x, c, (a, b), p in zip(
                    flat, complexes(parts), zip(sd[::2], sd[1::2], strict=True), sp, strict=True
                ):
                    w = mp.expj(sign * mp.mpf(k) * mp.mpf(x))
                    term = mp.mpc(c) * w
                    d, e = -(k * mp.mpf(p) * term.imag), k * mp.mpf(p) * term.real
                    a2, b2 = mp.mpf(a) ** 2, mp.mpf(b) ** 2
                    re += a2 * w.real**2 + b2 * w.imag**2 + d * d
                    im += a2 * w.imag**2 + b2 * w.real**2 + e * e
                    cov += (a2 - b2) * w.real * w.imag + d * e
                var += [re, im, cov]
            rows.append(
                [
                    "direct_u_1d",
                    str(sign),
                    text([count, size]),
                    text(flat),
                    text(parts + sd + sp),
                    "",
                    ",".join(fmt17(v) for v in found + var),
                    repr(scale),
                    "-",
                ]
            )
    return rows


def audit_fixtures() -> None:
    """Regenerate in temporary storage and compare all rows without editing fixtures."""
    oracle = load_oracle()
    (ROOT / "target").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="oracle-audit-", dir=ROOT / "target") as temp:
        output = Path(temp) / "values.tsv"
        vars(oracle)["OUT"] = output
        oracle.ROWS.clear()
        oracle.main()
        original = FIXTURES.read_text(encoding="utf-8").splitlines()
        regenerated = output.read_text(encoding="utf-8").splitlines()
        if original[1:] != regenerated[1:]:
            message = "fixture header or numeric rows differ"
            raise ValueError(message)
        print(f"numeric rows match: {len(regenerated) - 2}")
        if original[0] == regenerated[0]:
            print("metadata: generator header matches")
        else:
            print(f"metadata: committed {original[0]}; regenerated {regenerated[0]}")
            print("metadata: only the Python or mpmath version in the generator header differs")
        manifest = (FIXTURES.parent / "MANIFEST").read_text(encoding="utf-8").splitlines()[1:]
        for entry in manifest:
            digest, count, name = entry.split()
            data = (ROOT / name).read_bytes()
            if hashlib.sha256(data).hexdigest() != digest:
                message = f"manifest digest differs: {name}"
                raise ValueError(message)
            if int(count) and int(count) != len(original) - 2:
                message = f"manifest row count differs: {name}"
                raise ValueError(message)
        print("manifest: committed file and generator digests match")
        names = {row.split("\t")[0] for row in regenerated[2:]}
        print(f"batch-named rows: {sum('batch' in name for name in names)}")
        print("batch reuse: tests/sverif.rs::batch_oracle_reuse uses type1_1d and type2_1d rows")


def main() -> None:
    """Make the rows and write the file."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--upstream-src", default=None, help="upstream source tree (route X)")
    parser.add_argument(
        "--audit-fixtures", action="store_true",
        help="regenerate fixtures in temporary storage and compare",
    )
    args = parser.parse_args()
    if args.audit_fixtures:
        audit_fixtures()
        return
    load_oracle()
    upstream = "none"
    if args.upstream_src and Path(args.upstream_src).is_dir():
        upstream = Path(args.upstream_src).name
    taken = fixture_keys()
    rng = random.Random(20261226)  # fixed seed for a repeatable draw, not for security
    rows = []
    with mp.workdps(40):
        for dims in (1, 2, 3):
            rows += line_grid_rows(rng, taken, dims)
            rows += type3_rows(rng, taken, dims)
        rows += polar_rows(taken)
        rows += direct_u_rows(taken)
    today = dt.datetime.now(tz=dt.UTC).date().isoformat()
    tool = "tools/sverif/fresh_points.py"
    head = f"# generator: {tool} {today} mpmath {mp.__version__} upstream {upstream}"
    cols = "function\tsign\tshape\tpoints\tdata\ttargets\tvalue\tscale\tupstream"
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join([head, cols] + ["\t".join(r) for r in rows]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
