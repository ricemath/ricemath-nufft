"""Check that each listed language page covers every function of the functions page.

Standard library only. Run from anywhere:
python3 -I tools/check_pages.py [--self-test | --user-pages]

With --user-pages it checks the form of each user page (a page with the user-page mark).

Each function in docs/pages/functions.md must either have a `###` section on the page (with the
same `**In plain words:**` text as in docs/pages/functions.md) or appear on a
`Not in this language:` line.
"""

from __future__ import annotations

import contextlib
import io
import pathlib
import re
import shutil
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent

PAGES = [
    "python/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
]
PREP = "<!-- package: in preparation -->"

MARK = "<!-- user-page -->"
NEEDED = ("README.md", "docs/pages/functions.md", "docs/pages/under-construction.md")
FOLDERS = {
    "capi": ("docs/c-api.md",),
    "wasm": ("wasm/js/README.md",),
    "python": ("python/README.md",),
    "go": ("go/README.md",),
    "ada": ("ada/README.md", "docs/ada.md"),
    "r": ("r/README.md",),
    "java": ("java/README.md",),
    "kotlin": ("kotlin/README.md",),
    "php": ("php/README.md",),
    "swift": ("swift/README.md",),
    "vb": ("vb/README.md",),
    "csharp": ("csharp/README.md",),
    "fortran": ("fortran/README.md",),
    "cobol": ("cobol/README.md",),
    "perl": ("perl/README.md", "docs/perl.md"),
    "matlab": ("matlab/README.md", "docs/matlab.md"),
    "excel": ("excel/README.md", "docs/excel.md"),
    "excel-xll": ("excel-xll/README.md", "docs/excel-xll.md"),
}
PARTS = ("**Languages:**", "justanyone.com", "LICENSE-MIT", "LICENSE-APACHE")
BANNED = re.compile(r"factory-progress|\bdev-0\d\d\b|PLAN\.md|/home/")
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)

HEADING_RE = re.compile(r"(?m)^###\s+(.+?)\s*$")
PLAIN_PREFIX = "**In plain words:**"
NOT_IN_LANG_RE = re.compile(r"(?m)^Not in this language:\s*(.+?)\s*$")
BACKTICK_RE = re.compile(r"`([^`]+)`")


def norm(name: str) -> str:
    """Normalize a function name by removing underscores, colons, dots, and case."""
    return re.sub(r"[_:.]", "", name).lower()


def canonical_aliases(name: str) -> set[str]:
    """Return normalized aliases accepted for a canonical function name."""
    aliases = {norm(name)}
    if name.endswith("::new"):
        aliases.add(norm(name[: -len("::new")]))
    return aliases


def parse_sections(text: str) -> list[tuple[str, str]]:
    """Return (heading, plain_words_text) for every `###` section in markdown text."""
    matches = list(HEADING_RE.finditer(text))
    sections: list[tuple[str, str]] = []
    for idx, match in enumerate(matches):
        heading = match.group(1).strip().strip("`")
        start = match.end()
        end = matches[idx + 1].start() if idx + 1 < len(matches) else len(text)
        body = text[start:end]
        plain = ""
        for line in body.splitlines():
            stripped = line.strip()
            if stripped.startswith(PLAIN_PREFIX):
                plain = stripped[len(PLAIN_PREFIX) :].strip()
                break
        sections.append((heading, plain))
    return sections


def parse_not_in_language(text: str) -> set[str]:
    """Return normalized function names listed on `Not in this language:` lines."""
    names: set[str] = set()
    for match in NOT_IN_LANG_RE.finditer(text):
        rest = match.group(1).strip().rstrip(".")
        backticked = BACKTICK_RE.findall(rest)
        items = backticked or [part.strip() for part in rest.split(",")]
        for item in items:
            if item:
                names.add(norm(item))
    return names


def check_page(
    canonical: list[tuple[str, str]],
    page_path: pathlib.Path,
    rel_label: str,
) -> list[str]:
    """Check one language page against canonical functions; return a list of errors."""
    if not page_path.is_file():
        return [f"{rel_label}: file is missing"]
    text = page_path.read_text(encoding="utf-8")
    if PREP in text:
        # A package in preparation has no functions yet: check only the form of the page.
        return faults(rel_label, text)
    sections = parse_sections(text)
    by_norm: dict[str, tuple[str, str, int]] = {}
    for pos, (heading, plain) in enumerate(sections):
        by_norm[norm(heading)] = (heading, plain, pos)
    not_in_lang = parse_not_in_language(text)

    errors: list[str] = []
    last_pos = -1
    for func_name, expected_plain in canonical:
        aliases = canonical_aliases(func_name)
        found_section = next((by_norm[a] for a in aliases if a in by_norm), None)
        found_absent = any(a in not_in_lang for a in aliases)

        if found_section is None and not found_absent:
            errors.append(
                f"{rel_label}: missing function '{func_name}' "
                "(no ### section and not on 'Not in this language:' line)"
            )
            continue

        if found_section is not None:
            heading, actual_plain, pos = found_section
            if pos < last_pos:
                errors.append(
                    f"{rel_label}: section '{heading}' is out of order "
                    f"(expected after previous canonical function)"
                )
            last_pos = pos
            if not actual_plain:
                errors.append(f"{rel_label}: section '{heading}' lacks '{PLAIN_PREFIX}'")
            elif actual_plain != expected_plain:
                errors.append(
                    f"{rel_label}: section '{heading}' has different '{PLAIN_PREFIX}' text"
                )

    return errors


def run(root: pathlib.Path, pages: list[str] | None = None, *, quiet: bool = False) -> int:
    """Check all listed pages under root; return exit code 0 or 1."""
    ref_path = root / "docs" / "pages" / "functions.md"
    if not ref_path.is_file():
        print("ERROR: docs/pages/functions.md is missing")
        return 1
    canonical = parse_sections(ref_path.read_text(encoding="utf-8"))
    if not canonical:
        print("ERROR: no ### sections found in docs/pages/functions.md")
        return 1

    target_pages = pages if pages is not None else PAGES
    errors: list[str] = []
    for rel in target_pages:
        page_errors = check_page(canonical, root / rel, rel)
        errors.extend(page_errors)
        if not quiet and not page_errors:
            print(f"{rel}: ok ({len(canonical)} functions checked)")

    for err in errors:
        print("ERROR: " + err)
    if not errors and not quiet:
        print("check_pages: ok")
    return 1 if errors else 0


def _expect_fail(tmp_root: pathlib.Path, needle: str, label: str) -> bool:
    """Run check on tmp_root and verify it fails with needle in output."""
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        code = run(tmp_root, quiet=True)
    out = buf.getvalue()
    if code != 1 or needle not in out:
        print(f"SELF-TEST FAILED ({label}): code={code}, output={out!r}")
        return False
    return True


def self_test() -> int:
    """Verify check_pages passes on the repo and catches missing or altered entries."""
    with tempfile.TemporaryDirectory() as tmp:
        tmp_root = pathlib.Path(tmp)
        (tmp_root / "docs" / "pages").mkdir(parents=True)
        shutil.copy2(
            ROOT / "docs" / "pages" / "functions.md",
            tmp_root / "docs" / "pages" / "functions.md",
        )
        for rel in PAGES:
            dst = tmp_root / rel
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / rel, dst)

        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            code = run(tmp_root, quiet=True)
        if code != 0:
            print(f"SELF-TEST FAILED (clean copy): {buf.getvalue()}")
            return 1

        page_path = tmp_root / PAGES[0]
        original = page_path.read_text(encoding="utf-8")

        # 1. Removing a ### section must fail and name the function.
        removed_sec = re.sub(
            r"(?ms)^### polar\n.*?(?=^### |\Z)",
            "",
            original,
            count=1,
        )
        page_path.write_text(removed_sec, encoding="utf-8")
        if not _expect_fail(tmp_root, "polar", "removed section"):
            return 1

        # 2. Removing an entry from 'Not in this language:' must fail and name it.
        removed_absent = original.replace("`nufft1_u`, ", "", 1)
        page_path.write_text(removed_absent, encoding="utf-8")
        if not _expect_fail(tmp_root, "nufft1_u", "removed not-in-language"):
            return 1

        # 3. Changing 'In plain words' must fail and name the section.
        changed_plain = original.replace(
            "Turns a complex result and its variance into an amplitude",
            "Changed wording for polar",
            1,
        )
        page_path.write_text(changed_plain, encoding="utf-8")
        plain_fails = _expect_fail(tmp_root, "In plain words", "altered plain words")
        page_path.write_text(original, encoding="utf-8")

        # 4. A page in preparation passes with no functions; without the line it is a fault.
        # No shipped page is in preparation now: make one from a copy of a finished page.
        prep_path = tmp_root / PAGES[-1]
        prep = prep_path.read_text(encoding="utf-8")
        bare = re.sub(r"(?ms)^### .*?(?=^## |\Z)", "", prep)
        bare = NOT_IN_LANG_RE.sub("", bare)
        with_line = bare.replace("\n\n", "\n\n" + PREP + "\n\n", 1)
        prep_path.write_text(with_line, encoding="utf-8")
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            prep_code = run(tmp_root, quiet=True)
        if prep_code != 0:
            print(f"SELF-TEST FAILED (page in preparation): {buf.getvalue()}")
            return 1
        prep_path.write_text(bare, encoding="utf-8")
        prep_fails = _expect_fail(tmp_root, f"{PAGES[-1]}: missing function", "no prep line")
        prep_path.write_text(prep, encoding="utf-8")
        if not (plain_fails and prep_fails):
            return 1

    sample = "The package is not on NuGet yet."
    match = REGISTRY_ABSENCE.search(sample)
    if match is None or "NuGet" not in match.group(0):
        print("SELF-TEST FAILED (registry absence wording)")
        return 1
    print("check_pages self-test: ok")
    return 0


def faults(label: str, text: str) -> list[str]:
    """Return the faults of one page."""
    out = [f"{label}: missing: {part}" for part in (MARK, *PARTS) if part not in text]
    out += [
        f"{label}: registry absence claim: {match.group(0)}"
        for match in REGISTRY_ABSENCE.finditer(text)
    ]
    out += [f"{label}: registry absence claim: {match.group(0)}" for match in REGISTRY_ABSENCE.finditer(text)]
    out += [f"{label}: not for a user page: {m}" for m in sorted(set(BANNED.findall(text)))]
    if not label.startswith("docs/pages/") and "\n## Release notes" not in text:
        out.append(f"{label}: missing: ## Release notes")
    return out


def user_pages() -> int:
    """Check the needed pages and the page of each language folder."""
    pages = list(NEEDED)
    out = []
    for folder, names in FOLDERS.items():
        if (ROOT / folder).is_dir():
            here = [name for name in names if (ROOT / name).is_file()]
            pages += here[:1]
            if not here:
                out.append(f"{names[0]}: missing: the page of {folder}/")
    for name in pages:
        path = ROOT / name
        if path.is_file():
            out += faults(name, path.read_text(encoding="utf-8"))
        else:
            out.append(f"{name}: missing")
    if out:
        sys.exit("\n".join(out))
    print(f"user pages: ok, {len(pages)} pages")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check the configured pages."""
    if "--user-pages" in argv:
        return user_pages()
    if "--self-test" in argv:
        return self_test()
    pages = [a for a in argv if not a.startswith("-")]
    return run(ROOT, pages or None)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
