"""Each failure of `tools/bibliography.py --check` on a small sample tree. Run: python3 -I tests/bibliography/test_bibliography.py"""

import importlib.util
import shutil
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("bibliography", HERE.parent.parent / "tools" / "bibliography.py")
bib = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bib)

SRC = "pub fn alpha() {}\npub fn beta() {}\npub struct S;\nimpl S {\n    pub fn gamma(&self) {}\n}\n"
WORKS = '[w1]\nkind = "paper"\nauthors = ["A, B."]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
METHOD = "# M\n\n## alpha\n\ntext\n\n## beta\n\ntext\n\n## S::gamma\n\ntext\n"


def entry(name, kind="definition", refs="", extra=""):
    return f'["{name}"]\nkind = "{kind}"\nmethod = "docs/methods/m.md#{bib.slug(name)}"\n{refs}{extra}\n'


class Sample(unittest.TestCase):
    """Make a small tree, change one thing, and read the messages."""

    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.dir)
        self.put("src/lib.rs", SRC)
        self.put("docs/bibliography/works.toml", WORKS)
        self.put("docs/methods/m.md", METHOD)
        self.put("README.md", "# R\n")
        self.functions(entry("alpha") + entry("beta") + entry("S::gamma"))
        self.put("docs/missing-citations.txt", "")
        self.put("docs/bibliography/first-gaps.txt", "")
        bib.write(self.dir)

    def put(self, rel, text):
        path = self.dir / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def functions(self, text):
        self.put("docs/bibliography/functions.toml", text)

    def messages(self):
        bib.write(self.dir)
        return bib.check(self.dir)

    def test_clean_sample_passes(self):
        self.assertEqual(bib.check(self.dir), [])

    def test_new_function_without_entry_fails_and_is_named(self):
        self.put("src/lib.rs", SRC + "pub fn delta() {}\n")
        self.assertTrue(any(m.startswith("delta: no entry") for m in bib.check(self.dir)))

    def test_complete_function_in_gap_list_fails(self):
        self.put("docs/missing-citations.txt", "alpha\tbecause\n")
        self.put("docs/bibliography/first-gaps.txt", "alpha\n")
        self.assertTrue(any("alpha: the function is complete" in m for m in bib.check(self.dir)))

    def test_gap_name_not_in_first_gaps_fails(self):
        ref = 'refs = [{ work = "w1", locator = "missing", read = "none", role = "algorithm" }]\n'
        self.functions(entry("alpha", "algorithm", ref) + entry("beta") + entry("S::gamma"))
        self.put("docs/missing-citations.txt", "alpha\tno source was read\n")
        self.assertTrue(any("alpha: not in docs/bibliography/first-gaps.txt" in m for m in self.messages()))
        self.put("docs/bibliography/first-gaps.txt", "alpha\n")
        self.assertEqual(self.messages(), [])

    def test_incomplete_function_must_be_in_gap_list(self):
        ref = 'refs = [{ work = "w1", locator = "missing", read = "none", role = "algorithm" }]\n'
        self.functions(entry("alpha", "algorithm", ref) + entry("beta") + entry("S::gamma"))
        self.assertTrue(any("alpha: not complete and not in docs/missing-citations.txt" in m for m in self.messages()))

    def test_name_not_in_src_fails(self):
        self.put("docs/missing-citations.txt", "ghost\tno such function\n")
        self.assertTrue(any(m.startswith("ghost: in docs/missing-citations.txt but not") for m in bib.check(self.dir)))
        self.functions(entry("alpha") + entry("beta") + entry("S::gamma") + entry("ghost"))
        self.assertTrue(any(m.startswith("ghost: not a public function") for m in bib.check(self.dir)))

    def test_ref_names_no_work(self):
        ref = 'refs = [{ work = "nope", locator = "p. 1", read = "direct", role = "formula" }]\n'
        self.functions(entry("alpha", "published", ref) + entry("beta") + entry("S::gamma"))
        self.assertTrue(any("ref names work nope" in m for m in bib.check(self.dir)))

    def test_via_and_heading_missing(self):
        ref = 'refs = [{ work = "w1", locator = "p. 1", read = "via", role = "formula" }]\n'
        self.functions(entry("alpha", "published", ref) + entry("beta") + entry("S::gamma"))
        self.assertTrue(any("via must be the key" in m for m in bib.check(self.dir)))
        self.put("docs/methods/m.md", "# M\n")
        self.assertTrue(any("beta: method heading missing" in m for m in bib.check(self.dir)))

    def test_direct_ref_without_locator_fails(self):
        ref = 'refs = [{ work = "w1", locator = "missing", read = "direct", role = "formula" }]\n'
        self.functions(entry("alpha", "published", ref) + entry("beta") + entry("S::gamma"))
        self.assertTrue(any("needs a locator" in m for m in bib.check(self.dir)))

    def test_written_file_that_differs_fails(self):
        (self.dir / "docs/pages/bibliography.md").write_text("old\n", encoding="utf-8")
        self.assertTrue(any("docs/pages/bibliography.md: differs" in m for m in bib.check(self.dir)))

    def test_spec_read_may_not_exceed_register(self):
        self.put("spec/a.yaml", 'citations:\n  - source: "x"\n    work: w1\n    locator: "p. 1"\n    read: direct\n')
        self.assertTrue(any("more than the register says" in m for m in bib.check(self.dir)))


if __name__ == "__main__":
    unittest.main()
