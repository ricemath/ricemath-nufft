"""Build an isolated reference from the locked libm private sources, offline."""

import json
import shutil
import subprocess
from pathlib import Path


def main() -> None:
    """Compile the private reference without changing either library API."""
    root = Path(__file__).resolve().parent.parent
    metadata = json.loads(
        subprocess.check_output(
            [
                "/usr/bin/env",
                "cargo",
                "metadata",
                "--offline",
                "--locked",
                "--format-version",
                "1",
            ],
            cwd=root,
        )
    )
    package = next(p for p in metadata["packages"] if p["name"] == "libm")
    assert package["version"] == "0.2.16"
    assert package["license"] == "MIT"
    source = Path(package["manifest_path"]).parent / "src/math"
    out = root / "target/blood/reference"
    out.mkdir(parents=True, exist_ok=True)
    names = [
        "k_cos",
        "k_cosf",
        "k_sin",
        "k_sinf",
        "rem_pio2_large",
        "rem_pio2",
        "rem_pio2f",
    ]
    lines = [
        "macro_rules! i { ($a:expr,$i:expr) => {$a[$i]};",
        "($a:expr,$i:expr,$op:tt,$v:expr) => {$a[$i] $op $v}; }",
        "macro_rules! div { ($a:expr,$b:expr) => {$a / $b}; }",
        "use libm::{floor, scalbn};",
    ]
    for name in names:
        text = (source / (name + ".rs")).read_text()
        text = text.replace("#![allow(unused_unsafe)]", "")
        dest = out / (name + ".rs")
        dest.write_text(text)
        lines += [
            f"#[path = {json.dumps(str(dest))}] mod source_{name};",
            f"use source_{name}::{name};",
        ]
    lines += [(root / "examples/blood_math/table.rs").read_text()]
    (out / "main.rs").write_text("\n".join(lines))
    libraries = sorted(
        (Path(metadata["target_directory"]) / "debug").rglob("liblibm*.rlib")
    )
    assert libraries, "build the Rust example before the private reference"
    shutil.copyfile(libraries[0], out / "libm.rlib")
    subprocess.run(
        [
            "/usr/bin/env",
            "rustc",
            "--edition=2024",
            "--cap-lints",
            "allow",
            "main.rs",
            "--extern",
            "libm=libm.rlib",
            "-o",
            "reference",
        ],
        cwd=out,
        check=True,
    )
    subprocess.run(["/usr/bin/env", "./reference"], cwd=out, check=True)


if __name__ == "__main__":
    main()
