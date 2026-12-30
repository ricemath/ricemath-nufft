"""Each failure of `tools/bibliography.py --check` on a small sample tree.

Run: python3 -I tests/bibliography/test_bibliography.py
"""

import importlib.util
import shutil
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location(
    "bibliography", HERE.parent.parent / "tools" / "bibliography.py"
)
assert spec is not None
assert spec.loader is not None
bib = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bib)

SRC = (
    "pub fn alpha() {}\npub fn beta() {}\npub struct S;\nimpl S {\n    pub fn gamma(&self) {}\n}\n"
)
WORKS = '[w1]\nkind = "paper"\nauthors = ["A, B."]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
METHOD = "# M\n\n## alpha\n\ntext\n\n## beta\n\ntext\n\n## S::gamma\n\ntext\n"


def entry(name: str, kind: str = "definition", refs: str = "", extra: str = "") -> str:
    """Return one table of functions.toml."""
    method = f"docs/methods/m.md#{bib.slug(name)}"
    return f'["{name}"]\nkind = "{kind}"\nmethod = "{method}"\n{refs}{extra}\n'


class Sample:
    """A small tree in a temporary folder."""

    def __init__(self) -> None:
        """Make the tree and write its generated files."""
        self.dir = Path(tempfile.mkdtemp())
        self.put("src/lib.rs", SRC)
        self.put("docs/bibliography/works.toml", WORKS)
        self.put("docs/methods/m.md", METHOD)
        self.put("README.md", "# R\n")
        self.functions(entry("alpha") + entry("beta") + entry("S::gamma"))
        self.put("docs/missing-citations.txt", "")
        self.put("docs/bibliography/first-gaps.txt", "")
        bib.write(self.dir)

    def put(self, rel: str, text: str) -> None:
        """Write one file of the tree."""
        path = self.dir / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def functions(self, text: str) -> None:
        """Write functions.toml."""
        self.put("docs/bibliography/functions.toml", text)

    def messages(self) -> list[str]:
        """Write the generated files, then return the problems."""
        bib.write(self.dir)
        return bib.check(self.dir)

    def has(self, text: str) -> bool:
        """Tell whether a problem contains the text."""
        return any(text in m for m in bib.check(self.dir))


def test_clean_sample_passes() -> None:
    """Check: test clean sample passes."""
    sample = Sample()
    try:
        assert bib.check(sample.dir) == []

    finally:
        shutil.rmtree(sample.dir)


def test_new_function_without_entry_fails_and_is_named() -> None:
    """Check: test new function without entry fails and is named."""
    sample = Sample()
    try:
        sample.put("src/lib.rs", SRC + "pub fn delta() {}\n")
        assert any(m.startswith("delta: no entry") for m in bib.check(sample.dir))

    finally:
        shutil.rmtree(sample.dir)


def test_complete_function_in_gap_list_fails() -> None:
    """Check: test complete function in gap list fails."""
    sample = Sample()
    try:
        sample.put("docs/missing-citations.txt", "alpha\tbecause\n")
        sample.put("docs/bibliography/first-gaps.txt", "alpha\n")
        assert sample.has("alpha: complete; remove")

    finally:
        shutil.rmtree(sample.dir)


def test_gap_name_not_in_first_gaps_fails() -> None:
    """Check: test gap name not in first gaps fails."""
    sample = Sample()
    try:
        ref = 'refs = [{ work = "w1", locator = "missing", read = "none", role = "algorithm" }]\n'
        sample.functions(entry("alpha", "algorithm", ref) + entry("beta") + entry("S::gamma"))
        sample.put("docs/missing-citations.txt", "alpha\tno source was read\n")
        assert sample.has("alpha: not in docs/bibliography/first-gaps.txt")
        sample.put("docs/bibliography/first-gaps.txt", "alpha\n")
        assert not sample.messages()

    finally:
        shutil.rmtree(sample.dir)


def test_incomplete_function_must_be_in_gap_list() -> None:
    """Check: test incomplete function must be in gap list."""
    sample = Sample()
    try:
        ref = 'refs = [{ work = "w1", locator = "missing", read = "none", role = "algorithm" }]\n'
        sample.functions(entry("alpha", "algorithm", ref) + entry("beta") + entry("S::gamma"))
        assert sample.has("alpha: not complete and not in docs/missing-citations.txt")

    finally:
        shutil.rmtree(sample.dir)


def test_name_not_in_src_fails() -> None:
    """Check: test name not in src fails."""
    sample = Sample()
    try:
        sample.put("docs/missing-citations.txt", "ghost\tno such function\n")
        assert any(
            m.startswith("ghost: in docs/missing-citations.txt but not")
            for m in bib.check(sample.dir)
        )
        sample.functions(entry("alpha") + entry("beta") + entry("S::gamma") + entry("ghost"))
        assert any(m.startswith("ghost: not a public function") for m in bib.check(sample.dir))

    finally:
        shutil.rmtree(sample.dir)


def test_ref_names_no_work() -> None:
    """Check: test ref names no work."""
    sample = Sample()
    try:
        ref = 'refs = [{ work = "nope", locator = "p. 1", read = "direct", role = "formula" }]\n'
        sample.functions(entry("alpha", "published", ref) + entry("beta") + entry("S::gamma"))
        assert sample.has("ref names work nope")

    finally:
        shutil.rmtree(sample.dir)


def test_via_and_heading_missing() -> None:
    """Check: test via and heading missing."""
    sample = Sample()
    try:
        ref = 'refs = [{ work = "w1", locator = "p. 1", read = "via", role = "formula" }]\n'
        sample.functions(entry("alpha", "published", ref) + entry("beta") + entry("S::gamma"))
        assert sample.has("via must be the key")
        sample.put("docs/methods/m.md", "# M\n")
        assert sample.has("beta: method heading missing")

    finally:
        shutil.rmtree(sample.dir)


def test_direct_ref_without_locator_fails() -> None:
    """Check: test direct ref without locator fails."""
    sample = Sample()
    try:
        ref = 'refs = [{ work = "w1", locator = "missing", read = "direct", role = "formula" }]\n'
        sample.functions(entry("alpha", "published", ref) + entry("beta") + entry("S::gamma"))
        assert sample.has("needs a locator")

    finally:
        shutil.rmtree(sample.dir)


def test_made_files_are_written_and_not_compared() -> None:
    """Check: the two files that are not in git are written by the check, never compared."""
    sample = Sample()
    try:
        page = sample.dir / "docs/pages/bibliography.md"
        page.write_text("old\n", encoding="utf-8")
        (sample.dir / "docs/bibliography/works.bib").unlink()
        assert bib.check(sample.dir) == []
        assert page.read_text(encoding="utf-8").startswith("# Bibliography")
        assert (sample.dir / "docs/bibliography/works.bib").is_file()
    finally:
        shutil.rmtree(sample.dir)


def test_rust_block_that_differs_fails() -> None:
    """Check: a doc block in src/ that differs from the generated text fails."""
    sample = Sample()
    try:
        sample.put("src/lib.rs", SRC + "\n")
        bib.write(sample.dir)
        path = sample.dir / "src/lib.rs"
        path.write_text(path.read_text(encoding="utf-8") + "// x\n", encoding="utf-8")
        assert not sample.has("never") and sample.has("src/lib.rs: differs")
    finally:
        shutil.rmtree(sample.dir)


def test_spec_read_may_not_exceed_register() -> None:
    """Check: test spec read may not exceed register."""
    sample = Sample()
    try:
        sample.put(
            "spec/a.yaml",
            'citations:\n  - source: "x"\n    work: w1\n    locator: "p. 1"\n    read: direct\n',
        )
        assert sample.has("more than the register says")

    finally:
        shutil.rmtree(sample.dir)


def main() -> int:
    """Run every test function and print the failures."""
    failed = 0
    for name, test in sorted(globals().items()):
        if name.startswith("test_") and callable(test):
            try:
                test()
            except AssertionError:
                failed += 1
                print(f"FAILED: {name}")
    print("bibliography tests: " + ("FAILED" if failed else "ok"))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
