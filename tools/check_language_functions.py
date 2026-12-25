#!/usr/bin/env python3
"""Check that each language folder has each function of the C header.

Standard library only. Run from anywhere: python3 -I tools/check_language_functions.py [--self-test]

The function names come from capi/include/*.h (no fixed count). Each language folder is read as
source text (README files do not count, except for cobol/). A name matches when one of its
spellings (see RULES below) is an identifier of the language source. Exceptions are in the one
table of docs/language-coverage.md: language | function | other name or reason.
"""

from __future__ import annotations

import pathlib
import re
import shutil
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent

LANGUAGES = [
    "go", "python", "wasm", "r", "perl", "java", "csharp", "ada",
    "fortran", "matlab", "excel", "excel-xll", "cobol",
]

# ---- RULES: the one table of naming rules ----------------------------------------------------
HEADER_PREFIX = "rm_nufft_"
# Functions that a user does not call (status text, error kind, work length, struct size).
NOT_USER_CALLED = {
    "status_text", "error_kind", "work_len", "struct_size", "error_size", "version",
}
# Endings that a language can spell in another way. Each entry: ending -> spellings (normalized).
ENDING_SPELLINGS = {
    "f32": ["f32", "float", "single", "float32"],
    "u": ["u", "withvariance", "with", "uncertainty", "var", "variance"],
    "propagate": ["propagate", "u", "withvariance"],
    "with": ["with", "withvariance", "u"],
    "batch": ["batch"],
    "detail": ["detail", "details"],
}
# Extra prefixes a language can put before a function name (normalized).
EXTRA_PREFIXES = ["", "nufft", "rmnufft", "xll", "xllnufft", "rm", "nufft"]
# Folders that are not language source.
SKIP_DIRS = {
    "tests", "test", "t", "examples", "example", "node_modules", "target", "build", "dist",
    "docs", "man", ".git", "worker-notes",
}
SOURCE_EXT = {
    ".go", ".py", ".rs", ".js", ".mjs", ".ts", ".d.ts", ".r", ".c", ".h", ".pl", ".pm", ".java",
    ".cs", ".adb", ".ads", ".f90", ".m", ".cob", ".cpy", ".json", ".xml", ".html", ".toml",
    ".gpr", ".sh", ".rd",
}
IDENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")


def norm(name: str) -> str:
    return name.replace("_", "").lower()


def header_functions(root: pathlib.Path) -> list[str]:
    names: list[str] = []
    inc = root / "capi" / "include"
    for header in sorted(inc.glob("*.h")):
        text = re.sub(r"/\*.*?\*/", "", header.read_text(encoding="utf-8"), flags=re.S)
        for m in re.finditer(r"\b(" + HEADER_PREFIX + r"[a-z0-9_]+)\s*\(", text):
            if m.group(1) not in names:
                names.append(m.group(1))
    if not names:
        raise SystemExit("ERROR: no function name found in capi/include/*.h")
    return names


def source_files(root: pathlib.Path, lang: str) -> list[pathlib.Path]:
    base = root / lang
    out = []
    if not base.is_dir():
        return out
    for p in sorted(base.rglob("*")):
        if not p.is_file():
            continue
        rel = p.relative_to(base).parts
        if lang != "cobol" and any(part in SKIP_DIRS for part in rel[:-1]):
            continue
        if p.suffix.lower() == ".md":
            if lang == "cobol" and p.name == "README.md":
                out.append(p)
            continue
        if "test" in p.stem.lower() and lang != "cobol":
            continue
        if p.suffix.lower() in SOURCE_EXT:
            out.append(p)
    return out


def identifiers(root: pathlib.Path, lang: str) -> set[str]:
    ids: set[str] = set()
    for p in source_files(root, lang):
        try:
            text = p.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        ids.update(norm(m) for m in IDENT.findall(text))
        ids.add(norm(p.stem))  # one function per file (matlab)
        for m in re.finditer(r'"([A-Za-z0-9_.]+)"', text):  # names in JSON / strings
            ids.add(norm(m.group(1).split(".")[-1]))
    return ids


def spellings(func: str) -> set[str]:
    """All normalized spellings of one header function in a language source."""
    base = func[len(HEADER_PREFIX):] if func.startswith(HEADER_PREFIX) else func
    tokens = base.split("_")
    variants: list[list[str]] = [[]]
    for i, tok in enumerate(tokens):
        spell = ENDING_SPELLINGS.get(tok) if i >= 1 else None
        options = spell if spell else [tok]
        if tok in ("f32", "u") or spell:
            options = list(options) + [""]  # a language can fold the ending into a type or overload
        variants = [v + [o] for v in variants for o in options]
    out: set[str] = set()
    for v in variants:
        core = "".join(v)
        for pre in EXTRA_PREFIXES:
            out.add(pre + core)
    return out


# Folded languages: one function covers the 32-bit form (by type), the uncertainty form (by extra
# arguments) or the dimension (by argument). A marker word must then be in the language source, so
# the fold is checked, not assumed. Key: language -> {fold kind: marker spellings (normalized)}.
FOLD = {
    "python": {"f32": ["float32", "f32"], "u": ["stdstrengths", "variance"], "dim": True},
    "wasm": {"f32": ["float32array", "f32"], "u": ["stdstrengths", "variance"], "dim": True},
    "r": {"u": ["stdstrengths", "variance"], "dim": True},
    "excel": {"u": ["stdstrengths", "variance"], "dim": True},
    # Typed or overloaded languages: the 32-bit form is the same name with a 32-bit type.
    "go": {"f32": ["f32"], "dim": True},
    "java": {"f32": ["f32"]},
    "csharp": {"f32": ["f32"]},
    "fortran": {"f32": ["f32"]},
    "matlab": {"f32": ["f32"]},
    "perl": {"f32": ["f32"], "dim": True},
    "ada": {"f32": ["f32", "float"], "dim": True},
    "excel-xll": {"dim": True},
}


def fold_func(func: str, lang: str, ids: set[str]) -> str | None:
    """The header name after the folds of lang, or None when no fold applies or a marker is absent."""
    fold = FOLD.get(lang)
    if not fold:
        return None
    toks = func[len(HEADER_PREFIX):].split("_")
    changed = False
    if "f32" in toks and "f32" in fold:
        if not any(i.endswith(m) or i == m for m in fold["f32"] for i in ids):
            return None
        toks.remove("f32")
        changed = True
    if toks[-1] == "u" and "u" in fold:
        if not any(m in ids for m in fold["u"]):
            return None
        toks.pop()
        changed = True
    dims = [t for t in toks if t in ("1d", "2d", "3d")]
    if fold.get("dim") and dims and (toks[0] == "nufft3" or "scratch" in toks):
        toks.remove(dims[0])
        changed = True
    return HEADER_PREFIX + "_".join(toks) if changed else None


def is_exact(func: str, ids: set[str], lang: str = "") -> bool:
    """True when the language source has the function, under the rules of this table."""
    folded = fold_func(func, lang, ids)
    if folded and is_exact(folded, ids, lang):
        return True
    base = func[len(HEADER_PREFIX):]
    toks = base.split("_")
    f32 = "f32" in toks
    unc = any(t in ("u", "propagate", "with") for t in toks[1:])
    # The form with an uncertainty is compared separately: a bare name must not stand for it.
    return any(s in ids and _marked(s, f32, unc) for s in spellings(func))


def _marked(spelling: str, f32: bool, unc: bool) -> bool:
    """A spelling stands for the header name only when it keeps the f32 and uncertainty marks."""
    if f32 != bool(re.search(r"(f32|float|single|float32)$", spelling)) and f32:
        return False
    core = re.sub(r"(f32|float32|float|single)$", "", spelling)
    has_u = bool(re.search(r"(u|variance|uncertainty|with\w*|propagate)$", core))
    return has_u if unc else True


def missing_for(root: pathlib.Path, lang: str, funcs: list[str]) -> list[str]:
    ids = identifiers(root, lang)
    return [f for f in funcs if f[len(HEADER_PREFIX):] not in NOT_USER_CALLED and not is_exact(f, ids, lang)]


BAD_REASON = re.compile(r"not\s+written\s+yet|todo|tbd|later|missing|not\s+done|wip", re.I)


def read_exceptions(root: pathlib.Path) -> tuple[list[tuple[str, str, str]], list[str]]:
    path = root / "docs" / "language-coverage.md"
    errors: list[str] = []
    rows: list[tuple[str, str, str]] = []
    if not path.is_file():
        return rows, ["docs/language-coverage.md is missing"]
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("|"):
            continue
        cells = [c.strip().strip("`") for c in line.strip().strip("|").split("|")]
        if len(cells) < 3 or cells[0].lower() == "language" or set(cells[0]) <= set("-: "):
            continue
        rows.append((cells[0], cells[1], cells[2]))
    for lang, func, reason in rows:
        if lang not in LANGUAGES:
            errors.append(f"exception names an unknown language: {lang} {func}")
        if not reason or BAD_REASON.search(reason):
            errors.append(f"exception has no valid reason: {lang} {func}: '{reason}'")
    return rows, errors


def run(root: pathlib.Path, quiet: bool = False) -> int:
    funcs = header_functions(root)
    rows, errors = read_exceptions(root)
    excepted = {(lang, func) for lang, func, _ in rows}
    used: set[tuple[str, str]] = set()
    for lang in LANGUAGES:
        if not (root / lang).is_dir():
            errors.append(f"{lang}: folder is missing")
            continue
        absent = missing_for(root, lang, funcs)
        count = len(funcs) - len(absent)
        for f in absent:
            short = f[len(HEADER_PREFIX):]
            if (lang, f) in excepted or (lang, short) in excepted:
                used.add((lang, f if (lang, f) in excepted else short))
            else:
                errors.append(f"{lang}: function absent: {f}")
        if not quiet:
            print(f"{lang}: {count}/{len(funcs)} functions found, {len(absent)} absent "
                  f"({sum(1 for x in absent if (lang, x) in excepted or (lang, x[len(HEADER_PREFIX):]) in excepted)} excepted)")
    for lang, func, _ in rows:
        full = func if func.startswith(HEADER_PREFIX) else HEADER_PREFIX + func
        if (lang, func) not in used and (lang, full) not in used:
            errors.append(f"unnecessary exception: {lang} {func}")
    for e in errors:
        print("ERROR: " + e)
    if errors:
        return 1
    if not quiet:
        print("check_language_functions: ok")
    return 0


def self_test() -> int:
    """Copy one folder, remove one function, and demand that the check names it."""
    funcs = header_functions(ROOT)
    lang = "python"
    target = "rm_nufft_nufft3_2d_u"
    if target not in funcs:
        target = funcs[-1]
    with tempfile.TemporaryDirectory() as tmp:
        tmp_root = pathlib.Path(tmp)
        shutil.copytree(ROOT / "capi" / "include", tmp_root / "capi" / "include")
        shutil.copytree(ROOT / lang, tmp_root / lang, ignore=shutil.ignore_patterns("__pycache__"))
        (tmp_root / "docs").mkdir()
        (tmp_root / "docs" / "language-coverage.md").write_text("| language | function | reason |\n", encoding="utf-8")
        wanted = spellings(target)
        for p in source_files(tmp_root, lang):
            text = p.read_text(encoding="utf-8", errors="replace")
            new = IDENT.sub(lambda m: m.group(0) + "_removed" if norm(m.group(0)) in wanted else m.group(0), text)
            if new != text:
                p.write_text(new, encoding="utf-8")
        absent = missing_for(tmp_root, lang, header_functions(tmp_root))
        if target not in absent:
            print(f"SELF-TEST FAILED: removed {lang} {target}; the check did not name it")
            return 1
        # The full check must exit 1 and name language and function.
        import contextlib
        import io
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            code = run(tmp_root, quiet=True)
        if code != 1 or f"{lang}: function absent: {target}" not in buf.getvalue():
            print("SELF-TEST FAILED: run() did not fail with the name")
            return 1
        # An exception with a bad reason fails, and an unnecessary exception fails.
        for reason_rows, expect in (
            (f"| {lang} | {target} | not written yet |\n", "no valid reason"),
            (f"| go | {funcs[0]} | the C function has no Go entry |\n", "unnecessary exception"),
        ):
            (tmp_root / "docs" / "language-coverage.md").write_text(
                "| language | function | reason |\n|---|---|---|\n" + reason_rows, encoding="utf-8")
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                code = run(tmp_root, quiet=True)
            if code != 1 or expect not in buf.getvalue():
                print(f"SELF-TEST FAILED: expected '{expect}'")
                return 1
    print(f"self-test ok: removed {lang} {target}; the check named it")
    return 0


def main(argv: list[str]) -> int:
    if "--self-test" in argv:
        return self_test()
    return run(ROOT)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
