"""Check the user page of the Blood package against its sources.

Standard library only. Run from anywhere:
  python3 -I tools/check_blood_page.py ROOT names
  python3 -I tools/check_blood_page.py ROOT example ACTUAL_OUTPUT_FILE
  python3 -I tools/check_blood_page.py --self-test

names: each public function of src/ is a public function of blood/nufft/ or is named on the line
`Not in this language:` of blood/README.md, and each `// Not ported:` name is on that line.
example: the code block of the page is blood/example/main.blood, and the output block is the output.
"""

from __future__ import annotations

import re
import sys
import tempfile
from pathlib import Path

ENDINGS = ("_ratio", "_i64", "_propagate")
LINE = re.compile(r"(?m)^Not in this language:\s*(.+?)\s*$")


def src_names(root: Path) -> set[str]:
    """Public function names of src/, with `Plan1::` before the methods of Plan1."""
    names: set[str] = set()
    files = sorted((root / "src").glob("*.rs")) + sorted((root / "src/generated").glob("*.rs"))
    for path in files:
        text = path.read_text(encoding="utf-8")
        for match in re.finditer(r"(?m)^( *)pub (?:const )?fn ([A-Za-z0-9_]+)", text):
            name = match.group(2)
            names.add(f"Plan1::{name}" if match.group(1) else name)
    return names


def blood_names(root: Path) -> set[str]:
    """Public function names of blood/nufft/, as the Rust names (no _f32 ending)."""
    names: set[str] = set()
    for path in sorted((root / "blood/nufft").glob("*.blood")):
        text = path.read_text(encoding="utf-8")
        for match in re.finditer(r"(?m)^pub fn ([A-Za-z0-9_.]+)\(", text):
            name = match.group(1).replace(".", "::")
            names.add(name)
            names.add(name.removesuffix("_f32"))
    return names


def not_ported(root: Path) -> set[str]:
    """Names of the lines `// Not ported: NAME: reason` in blood/nufft/."""
    names: set[str] = set()
    for path in sorted((root / "blood/nufft").glob("*.blood")):
        text = path.read_text(encoding="utf-8")
        names.update(re.findall(r"(?m)^// Not ported: ([A-Za-z0-9_:]+):", text))
    return names


def page_items(root: Path) -> set[str]:
    """Backticked items of the line `Not in this language:` of the page."""
    text = (root / "blood/README.md").read_text(encoding="utf-8")
    items: set[str] = set()
    for match in LINE.finditer(text):
        items.update(re.findall(r"`([^`]+)`", match.group(1)))
    return items


def names_faults(root: Path) -> list[str]:
    """Return the faults of the public names."""
    items = page_items(root)
    twins = blood_names(root)
    out = []
    for name in sorted(src_names(root)):
        if name in twins or name in items or name.endswith(ENDINGS) and any(
            i in ENDINGS and name.endswith(i) for i in items
        ):
            continue
        out.append(f"{name}: public function of src/ with no Blood twin and not on the line 'Not in this language:' of blood/README.md")
    for name in sorted(not_ported(root) - items):
        out.append(f"{name}: has a line '// Not ported:' but is not on the line 'Not in this language:' of blood/README.md")
    for ending in ENDINGS:
        if ending not in items:
            out.append(f"{ending}: the ending is not on the line 'Not in this language:' of blood/README.md")
    return out


def example_faults(root: Path, actual: Path) -> list[str]:
    """Return the faults of the example of the page."""
    page = (root / "blood/README.md").read_text(encoding="utf-8")
    part = page.split("\n## Example", 1)[-1].split("\n## ", 1)[0]
    code = re.search(r"```blood\n(.*?)```", part, re.DOTALL)
    shown = re.search(r"\nOutput:\n\n```\n(.*?)```", part, re.DOTALL)
    if not code or not shown:
        return ["blood/README.md: the example or its output is missing"]
    out = []
    source = (root / "blood/example/main.blood").read_text(encoding="utf-8")
    if code.group(1) != source:
        out.append("blood/README.md: the code of the example differs from blood/example/main.blood")
    if shown.group(1) != actual.read_text(encoding="utf-8"):
        out.append("blood/README.md: the output of the example differs from the output of the program")
    return out


def self_test() -> int:
    """Check that a missing name, a changed code and a changed output are found."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        for rel in ("src", "blood/nufft", "blood/example"):
            (root / rel).mkdir(parents=True)
        (root / "src/a.rs").write_text("pub fn one() {}\npub fn two_ratio() {}\npub fn three() {}\n")
        (root / "blood/nufft/a.blood").write_text("pub fn one(x: f64) {}\n// Not ported: three: reason\n")
        page = "## Example\n\n```blood\nA\n```\n\nOutput:\n\n```\nB\n```\n"
        page = "Not in this language: `three`, `_ratio`, `_i64`, `_propagate`.\n\n" + page
        (root / "blood/README.md").write_text(page)
        (root / "blood/example/main.blood").write_text("A\n")
        (root / "out.txt").write_text("B\n")
        if names_faults(root) or example_faults(root, root / "out.txt"):
            print("SELF-TEST FAILED: clean tree")
            return 1
        (root / "src/a.rs").write_text("pub fn one() {}\npub fn four() {}\n")
        if not any(f.startswith("four:") for f in names_faults(root)):
            print("SELF-TEST FAILED: missing name")
            return 1
        (root / "out.txt").write_text("C\n")
        if not example_faults(root, root / "out.txt"):
            print("SELF-TEST FAILED: changed output")
            return 1
        (root / "blood/example/main.blood").write_text("X\n")
        if not example_faults(root, root / "out.txt"):
            print("SELF-TEST FAILED: changed code")
            return 1
    print("check_blood_page self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or one check."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) < 2 or argv[1] not in ("names", "example"):
        sys.exit(__doc__)
    root = Path(argv[0])
    faults = names_faults(root) if argv[1] == "names" else example_faults(root, Path(argv[2]))
    if faults:
        sys.exit("\n".join(faults))
    print(f"check_blood_page {argv[1]}: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
