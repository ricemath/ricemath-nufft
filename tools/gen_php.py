"""Write php/src/declarations.h from the C header.

The output holds the types and the functions for FFI::cdef. It has no preprocessor line.
Use --check to compare the file on disk with the output (no write).
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_nufft.h"
OUT = ROOT / "php/src/declarations.h"

TYPE_RE = re.compile(r"typedef\s+struct\s+(\w+)\s*\{(.*?)\}\s*(\w+)\s*;", re.DOTALL)
FUNC_RE = re.compile(r"\bint32_t\s+(rm_nufft_\w+)\s*\(([^)]*)\)\s*;", re.DOTALL)


def strip_comments(text: str) -> str:
    """Remove block comments and line comments from C text."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    return re.sub(r"//[^\n]*", "", text)


def squash(text: str) -> str:
    """Return the text with each run of white space replaced by one space."""
    return " ".join(text.split())


def fields(body: str) -> list[str]:
    """Return the field lines of a struct body, one per declaration."""
    return [squash(part) + ";" for part in body.split(";") if part.strip()]


def render(text: str) -> str:
    """Return the cdef text for the header text."""
    clean = strip_comments(text)
    lines: list[str] = []
    seen: set[str] = set()
    for match in TYPE_RE.finditer(clean):
        name = match.group(3)
        if name in seen:
            continue
        seen.add(name)
        lines.append(f"typedef struct {match.group(1)} {{")
        lines.extend("    " + item for item in fields(match.group(2)))
        lines.append(f"}} {name};")
        lines.append("")
    for match in FUNC_RE.finditer(clean):
        params = [squash(p) for p in match.group(2).split(",")]
        lines.append(f"int32_t {match.group(1)}(")
        lines.append(",\n".join("    " + p for p in params) + ");")
        lines.append("")
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    """Write the file, or with --check compare it."""
    text = render(HEADER.read_text(encoding="utf-8"))
    if "--check" in argv:
        current = OUT.read_text(encoding="utf-8") if OUT.is_file() else None
        if current != text:
            print(f"{OUT} differs from the generator output")
            return 1
        return 0
    OUT.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
