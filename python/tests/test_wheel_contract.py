"""Wheel contract: package data, loader order, and an offline wheel build."""

from __future__ import annotations

import importlib.metadata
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
        import pyrmathnufft

        package = Path(pyrmathnufft.__file__).resolve().parent
        if package != (PY / "pyrmathnufft").resolve():
            # The installed-wheel gate already built the wheel; check that installed artifact.
            dist = importlib.metadata.distribution("pyrmathnufft")
            files = dist.files
            if files is None:
                self.fail("Installed wheel must have a file manifest")
            libraries = [f for f in files if str(f).endswith((".so", ".dylib", ".dll"))]
            self.assertEqual(len(libraries), 1, libraries)
            self.assertTrue(Path(str(dist.locate_file(libraries[0]))).is_file())
            self.assertEqual(len(pyrmathnufft.nufft1([0.0], [1.0], 3)), 3)
            return
        library = _built()
        if library is None:
            self.fail("C library must be built before wheel tests")
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp) / "python"
            shutil.copytree(PY, work, ignore=shutil.ignore_patterns("tests", "__pycache__", "*.so", "*.dll", "*.dylib"))
            for name in ("LICENSE-MIT", "LICENSE-APACHE"):
                shutil.copy(ROOT / name, work / name)
            (work / "pyrmathnufft" / "_lib").mkdir(exist_ok=True)
            shutil.copy(library, work / "pyrmathnufft" / "_lib" / library.name)
            done = subprocess.run(
                [sys.executable, "-m", "pip", "wheel", "--no-build-isolation", "--no-deps", "--no-index", "--wheel-dir", str(Path(tmp) / "out"), str(work)],
                capture_output=True, text=True, cwd=tmp, check=False, timeout=30)
            self.assertEqual(done.returncode, 0, done.stderr)
            wheel = next((Path(tmp) / "out").glob("*.whl"))
            empty = Path(tmp) / "empty"
            empty.mkdir()
            with zipfile.ZipFile(wheel) as z:
                libs = [n for n in z.namelist() if n.endswith((".so", ".dylib", ".dll"))]
                self.assertEqual(len(libs), 1, libs)
                z.extractall(empty)
            code = (f"import sys; sys.path.insert(0, {str(empty)!r}); "
                    "import pyrmathnufft as p; "
                    f"assert p.__file__.startswith({str(empty)!r}); "
                    "print(len(p.nufft1([0.0], [1.0], 3)))")
            env = {"PYTHONPATH": str(empty), "PATH": ""}
            run = subprocess.run([sys.executable, "-I", "-c", code], capture_output=True, text=True,
                                 cwd=empty, env=env, check=False, timeout=10)
            self.assertEqual(run.stdout.strip(), "3", run.stderr)


if __name__ == "__main__":
    unittest.main()
