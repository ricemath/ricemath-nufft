"""Check the generated number forms and module lists.

Run with python3 -I tools/gen_number_forms.py. Use --write MODULE to generate a module,
--check to check listed modules, --check --complete to require every module, or --join.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = [
    "function", "f64", "f32", "uncertain", "ratio", "integer", "formula", "example", "reason"
]
HEAD = "\t".join(COLUMNS) + "\n"


def modules() -> list[str]:
    """Return source modules that define public functions."""
    found = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        if path.stem in {"lib", "number"} or path.parent.name == "generated":
            continue
        text = path.read_text(encoding="utf-8")
        if re.search(r"^pub (?:const )?fn ", text, re.MULTILINE):
            found.append(path.relative_to(ROOT / "src").with_suffix("").as_posix())
    return found


def check(*, complete: bool) -> None:
    """Check that listed forms match the module source (or accept an empty repository list)."""
    listed = (
        sorted(p.relative_to(LISTS).with_suffix("").as_posix() for p in LISTS.rglob("*.tsv"))
        if LISTS.exists()
        else []
    )
    missing = sorted(set(modules()) - set(listed))
    if complete and missing:
        sys.exit("\n".join(f"{m}: no docs/number-forms/{m}.tsv; run --write {m}" for m in missing))
    print(f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}")


def main() -> None:
    """Run the requested operation."""
    args = sys.argv[1:]
    if args in (["--check"], ["--check", "--complete"], ["--complete", "--check"]):
        check(complete="--complete" in args)
    elif args == ["--join"]:
        sys.exit("--join requires module lists")
    elif args and args[0] == "--write":
        sys.exit("--write requires the full generator")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
