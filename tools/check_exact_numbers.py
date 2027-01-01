"""Check that new numbers in the files of tools/exact_scope.txt stay exact."""

# Rule: an exact number is a fraction of two integers (`1.0 / 3.0`), never rounded
# decimal text. A decimal literal in the code (up to `#[cfg(test)]`) passes when its
# value is an integer or has a power of two as denominator, or when it has a mark:
#   // cited: <source>            measured or fitted number, as the source prints it
#   // cited-begin: <source> ... // cited-end
#   // exact-ok: <reason>         a tolerance or a limit of an algorithm
#   // exact-ok-begin: <reason> ... // exact-ok-end   a table of exact constants
# A mark must start the comment and must have text after the colon.
# Options: --self-test checks text in memory. Run with `python3 -I`.

import re
import sys
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
RAW = re.compile(r'b?r(#*)"')
NUMBER = re.compile(
    r"(?<![\w.])(0[xob][0-9a-zA-Z_]*"
    r"|\d[\d_]*(?:\.(?!\.|[A-Za-z_])[\d_]*)?(?:[eE][+-]?[\d_]+)?"
    r"(?:_?(?:f32|f64|[ui]\w*))?)"
)
SUFFIX = re.compile(r"_?f(?:32|64)$")
TAGS = ("cited-begin", "exact-ok-begin", "cited", "exact-ok")
ENDS = ("cited-end", "exact-ok-end")


def blank(segment: str) -> str:
    """Return the segment with each character but a newline made a space."""
    return "".join(ch if ch == "\n" else " " for ch in segment)


def block_end(text: str, start: int) -> int:
    """Return the index after the (nested) block comment that starts at start."""
    depth = 0
    i = start
    while i < len(text):
        if text.startswith("/*", i):
            depth += 1
            i += 2
        elif text.startswith("*/", i):
            depth -= 1
            i += 2
            if depth == 0:
                return i
        else:
            i += 1
    return len(text)


def string_end(text: str, start: int) -> int:
    """Return the index after the string that starts at start."""
    i = start + 1
    while i < len(text) and text[i] != '"':
        i += 2 if text[i] == "\\" else 1
    return min(i + 1, len(text))


def char_end(text: str, start: int) -> int:
    """Return the index after a character literal, or start + 1 for a lifetime."""
    if text.startswith("\\", start + 1):
        close = text.find("'", start + 3)
        return len(text) if close < 0 else close + 1
    if text[start + 2 : start + 3] == "'":
        return start + 3
    return start + 1


def is_word(text: str, i: int) -> bool:
    """Tell if the character before index i is part of a name."""
    return i > 0 and (text[i - 1].isalnum() or text[i - 1] == "_")


def raw_end(text: str, i: int) -> int:
    """Return the end of a raw string at i, or -1 when none starts there."""
    match = None if is_word(text, i) else RAW.match(text, i)
    if match is None:
        return -1
    close = text.find('"' + match.group(1), match.end())
    return len(text) if close < 0 else close + 1 + len(match.group(1))


def next_end(text: str, i: int) -> int:
    """Return the end of the comment or literal that starts at i, or i."""
    if text.startswith("/*", i):
        return block_end(text, i)
    if text[i] == '"':
        return string_end(text, i)
    if text[i] == "'":
        end = char_end(text, i)
        return end if end > i + 1 else i
    return raw_end(text, i) if text[i] in "rb" else i


def scan(text: str) -> tuple[list[str], dict[int, str]]:
    """Return the code lines without comments or literals and the `//` comments."""
    out: list[str] = []
    comments: dict[int, str] = {}
    line = 0
    i = 0
    while i < len(text):
        if text.startswith("//", i):
            end = text.find("\n", i)
            end = len(text) if end < 0 else end
            comments[line + 1] = text[i + 2 : end]
            i = end
            continue
        end = next_end(text, i)
        if end > i:
            seg = blank(text[i:end])
            out.append(seg)
            line += seg.count("\n")
            i = end
        else:
            out.append(text[i])
            line += text[i] == "\n"
            i += 1
    return "".join(out).split("\n"), comments


def parse_mark(comment: str) -> tuple[str, str] | None:
    """Return (tag, text) when the comment starts with a mark, else None."""
    body = comment.lstrip()
    if body.rstrip() in ENDS:
        return (body.rstrip(), "x")
    for tag in TAGS:
        if body.startswith(tag + ":"):
            return (tag, body[len(tag) + 1 :].strip())
    return None


def is_decimal(token: str) -> bool:
    """Tell if the number token is a decimal literal."""
    if token[:2] in ("0x", "0o", "0b"):
        return False
    if SUFFIX.search(token):
        return True
    return any(c in token for c in ".eE") and not re.search(r"[ui]\w*$", token)


def is_exact(token: str) -> bool:
    """Tell if the decimal literal has an integer or a power-of-two-denominator value."""
    body = SUFFIX.sub("", token).replace("_", "")
    if body.endswith("."):
        body += "0"
    den = Fraction(body).denominator
    return den & (den - 1) == 0


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages for the code of one file."""
    code, comments = scan(text)
    errors: list[str] = []
    region = False
    for number, line in enumerate(code, start=1):
        if line.strip() == "#[cfg(test)]":
            break
        mark = parse_mark(comments[number]) if number in comments else None
        if mark is not None and not mark[1]:
            errors.append(f"{name}:{number}: mark {mark[0]} has no text")
        if mark is not None and mark[0] in ENDS:
            region = False
        elif mark is not None and mark[0].endswith("-begin") and mark[1]:
            region = True
        errors += literal_errors(name, number, line, marked=region or bool(mark and mark[1]))
    return errors


def literal_errors(name: str, number: int, line: str, *, marked: bool) -> list[str]:
    """Return the messages for the decimal literals of one code line."""
    if marked:
        return []
    return [
        f"{name}:{number}: literal {tok} is not exact; use a fraction or mark"
        for tok in NUMBER.findall(line)
        if is_decimal(tok) and not is_exact(tok)
    ]


PASSES = [
    "1.0 / 3.0",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 0xFF 0b1 0o7 1_000",
    "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
    'let s = "0.1"; // 0.1\n/* 0.1 /* 0.2 */ 0.3 */ let r = r#"0.3"#;',
    "3f64 + 2_f32 + 1_000.5",
    "fn t() {}\n#[cfg(test)]\nlet x = 0.3;",
    "fn f<'a>(x: &'a f64) {}",
]
FAILS = [
    "0.3333333333333333",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:\n0.1",
    "// cited-end\n0.1",
    "0.1; // note: cited: x",
]


def self_test() -> int:
    """Run the cases in memory and return the exit code."""
    bad = [f"pass case failed: {c!r}" for c in PASSES if check_text("t.rs", c)]
    bad += [f"fail case passed: {c!r}" for c in FAILS if not check_text("t.rs", c)]
    msg = check_text("t.rs", "\nlet a = 0.3333333333333333;")
    if msg != ["t.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"]:
        bad.append(f"bad message: {msg}")
    for line in bad:
        print(line)
    if not bad:
        print("check_exact_numbers self-test: ok")
    return 1 if bad else 0


def main(argv: list[str]) -> int:
    """Check each file of the scope and return the exit code."""
    if argv == ["--self-test"]:
        return self_test()
    errors: list[str] = []
    for raw in Path(SCOPE).read_text(encoding="utf-8").splitlines():
        path = raw.strip()
        if not path:
            continue
        if not Path(path).is_file():
            print(f"{SCOPE}: {path} is not a file")
            return 1
        errors += check_text(path, Path(path).read_text(encoding="utf-8"))
    for line in errors:
        print(line)
    if not errors:
        print("check_exact_numbers: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
