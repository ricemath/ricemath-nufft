"""Replay the fixtures for one processor level and compare the bits with the baseline.

Usage: python3 -I tools/c_level_replay.py LEVEL TARGET

The baseline level has nothing to compare and the script ends at once. A level build
is compared with a baseline build of the same target: both print the fixture results
(`wasm/examples/fixture_results.rs`) and the two outputs must be equal byte for byte.
A machine without the level builds the archive but does not run it. The script says so
and ends with success.
"""

import ctypes
import os
import subprocess
import sys
from pathlib import Path

# Linux names of the features of each level (the level before it is included in the test).
LINUX_FLAGS = {
    "x86-64-v3": ("avx2", "bmi1", "bmi2", "fma", "movbe", "f16c", "abm"),
    "x86-64-v4": ("avx512f", "avx512bw", "avx512cd", "avx512dq", "avx512vl"),
}


def machine_has(level: str) -> bool:
    """Return True when the machine can run code of the level."""
    if level == "baseline":
        return True
    if sys.platform.startswith("linux"):
        text = Path("/proc/cpuinfo").read_text(encoding="utf-8")
        flags = set()
        for line in text.splitlines():
            if line.startswith("flags"):
                flags = set(line.split(":", 1)[1].split())
                break
        needed = list(LINUX_FLAGS["x86-64-v3"] if level == "x86-64-v3" else ())
        if level == "x86-64-v4":
            needed = list(LINUX_FLAGS["x86-64-v3"]) + list(LINUX_FLAGS["x86-64-v4"])
        # The kernel names the flag lzcnt as abm on some versions.
        return all(n in flags or (n == "abm" and "lzcnt" in flags) for n in needed)
    if sys.platform == "win32":
        kernel = ctypes.windll.kernel32
        avx2 = kernel.IsProcessorFeaturePresent(40)
        avx512 = kernel.IsProcessorFeaturePresent(41)
        return bool(avx512 if level == "x86-64-v4" else avx2)
    return False


def results(target: str, flags: str, folder: Path) -> bytes:
    """Build and run the fixture program; return its output."""
    env = os.environ | {"RUSTFLAGS": flags, "CARGO_TARGET_DIR": str(folder)}
    folder.mkdir(parents=True, exist_ok=True)
    done = subprocess.run(
        [
            "/usr/bin/env", "cargo", "run", "--offline", "--locked", "--quiet", "--release",
            "--target", target, "-p", "ricemath-nufft-wasm", "--example", "fixture_results",
        ],
        env=env,
        check=True,
        capture_output=True,
    )
    return done.stdout


def main() -> int:
    """Compare a level with the baseline."""
    level, target = sys.argv[1], sys.argv[2]
    if level == "baseline":
        print("baseline: nothing to compare")
        return 0
    if not machine_has(level):
        print(f"NOT RUN: this machine has no {level}; the archive is built and not replayed")
        return 0
    flags = os.environ.get("RUSTFLAGS", "")
    if "-fma" not in flags or "native" in flags:
        print("ERROR: the level flags must have -fma and never native", file=sys.stderr)
        return 1
    base = results(target, "", Path("target") / "level-replay" / "baseline")
    other = results(target, flags, Path("target") / "level-replay" / level)
    if base != other or not base.rstrip().splitlines()[-1].startswith(b"END"):
        print(f"ERROR: the bits of {level} differ from the baseline", file=sys.stderr)
        return 1
    print(f"{level}: fixture bits equal the baseline")
    return 0


if __name__ == "__main__":
    sys.exit(main())
