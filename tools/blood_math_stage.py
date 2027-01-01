"""Stage private Blood source unchanged except for its test namespace."""

from pathlib import Path

root = Path(__file__).resolve().parent.parent
out = root / "target/blood/math"
out.mkdir(parents=True, exist_ok=True)
(out / "package.blood").write_text(
    'Package { name: "math_check", entry: "math_check.main", caps: [.Env, .Fs, .Stdio] }\n',
)
for source in (root / "blood/nufft").glob("math_*.blood"):
    if source.name != "math_tests.blood":
        (out / source.name).write_text(
            source.read_text().replace(
                "namespace ricemath_nufft",
                "namespace math_check",
            )
        )
(out / "main.blood").write_text((root / "blood/check/math_replay.blood.in").read_text())
