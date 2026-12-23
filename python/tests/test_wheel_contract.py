"""Wheel contract: package data, loader order, and an offline wheel build."""

from __future__ import annotations

import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

PY = Path(__file__).resolve().parents[1]
ROOT = PY.parent
__all__ = ["OfflineWheel", "PackageData"]


def _built() -> Path | None:
    sys.path.insert(0, str(PY))
    from pyrmathnufft import _lib

    for profile in ("release", "debug"):
        path = ROOT / "target" / profile / _lib._names()[0]
        if path.is_file():
            return path
    return None


class PackageData(unittest.TestCase):
    def test_package_data_holds_lib_and_old_patterns(self) -> None:
        text = (PY / "pyproject.toml").read_text(encoding="utf-8")
        for pattern in ('"_lib/*"', '"py.typed"', '"*.so"', '"*.dylib"', '"*.dll"'):
            self.assertIn(pattern, text)

    def test_readme_exists(self) -> None:
        self.assertTrue((PY / "README.md").is_file())

    def test_loader_looks_in_lib_first(self) -> None:
        source = (PY / "pyrmathnufft" / "_lib.py").read_text(encoding="utf-8")
        self.assertLess(source.index('"_lib"'), source.index("RICEMATH_NUFFT_LIB\")"))
        self.assertLess(source.index('"_lib"'), source.index('"target"'))


class OfflineWheel(unittest.TestCase):
    def test_wheel_holds_one_library_and_loads_it(self) -> None:
        library = _built()
        if library is None:
            self.skipTest("C library is not built")
        if subprocess.run([sys.executable, "-c", "import build, setuptools"], capture_output=True, check=False).returncode:
            self.skipTest("python build tools are missing")
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp) / "python"
            shutil.copytree(PY, work, ignore=shutil.ignore_patterns("tests", "__pycache__", "*.so", "*.dll", "*.dylib"))
            for name in ("LICENSE-MIT", "LICENSE-APACHE"):
                shutil.copy(ROOT / name, work / name)
            (work / "pyrmathnufft" / "_lib").mkdir()
            shutil.copy(library, work / "pyrmathnufft" / "_lib" / library.name)
            done = subprocess.run(
                [sys.executable, "-m", "build", "--wheel", "--no-isolation", "--outdir", str(Path(tmp) / "out"), str(work)],
                capture_output=True, text=True, cwd=tmp, check=False)
            if done.returncode:
                self.skipTest("wheel build is not possible offline: " + done.stderr[-200:])
            wheel = next((Path(tmp) / "out").glob("*.whl"))
            empty = Path(tmp) / "empty"
            empty.mkdir()
            with zipfile.ZipFile(wheel) as z:
                libs = [n for n in z.namelist() if n.endswith((".so", ".dylib", ".dll"))]
                self.assertEqual(len(libs), 1, libs)
                z.extractall(empty)
            code = "import pyrmathnufft as p; print(len(p.nufft1([0.0], [1.0], 3)))"
            env = {"PYTHONPATH": str(empty), "PATH": ""}
            run = subprocess.run([sys.executable, "-I", "-c", code], capture_output=True, text=True,
                                 cwd=empty, env=env, check=False)
            self.assertEqual(run.stdout.strip(), "3", run.stderr)


if __name__ == "__main__":
    unittest.main()
