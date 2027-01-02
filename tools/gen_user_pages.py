"""Write the language line, the release notes line and the footer on each user page.

Run from anywhere: python3 -I tools/gen_user_pages.py
The script is safe to run again: it removes the old language line, mark and footer first.
"""

import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent
B = "https://github.com/ricemath/ricemath-nufft/blob/main/"
MARK = "<!-- user-page -->"

# name, folder (None: always there), page choices, anchor
LANGUAGES = [
    ("Rust", None, ("README.md",), "rust"),
    ("Go", "go", ("go/README.md",), "go"),
    ("Python", "python", ("python/README.md",), "python"),
    ("JavaScript and TypeScript", "wasm", ("wasm/js/README.md",), "js"),
    ("C", "capi", ("docs/c-api.md",), "c"),
    ("R", "r", ("r/README.md",), "r"),
    ("Perl", "perl", ("docs/perl.md", "perl/README.md"), "perl"),
    ("Java", "java", ("java/README.md",), "java"),
    ("Ada", "ada", ("docs/ada.md", "ada/README.md"), "ada"),
    ("Kotlin", "kotlin", ("kotlin/README.md",), "kotlin"),
    ("Fortran", "fortran", ("fortran/README.md",), "fortran"),
    ("COBOL", "cobol", ("cobol/README.md",), "cobol"),
    ("MATLAB and Octave", "matlab", ("docs/matlab.md", "matlab/README.md"), "matlab"),
    ("C# and .NET", "csharp", ("csharp/README.md",), "csharp"),
    ("Excel", "excel", ("docs/excel.md", "excel/README.md"), "excel"),
    ("PHP", "php", ("php/README.md",), "php"),
    ("Swift", "swift", ("swift/README.md",), "swift"),
    ("Visual Basic", "vb", ("vb/README.md",), "vb"),
    ("Blood", "blood", ("blood/README.md",), "blood"),
]
# Pages that get the language line and the footer.
PAGES = [
    "README.md",
    "docs/pages/functions.md",
    "docs/pages/under-construction.md",
    "docs/excel-xll.md",
]
# Pages of a language that has release notes of its own to add when they are missing.
NO_RELEASE = (
    "There is no release yet. See [CHANGELOG.md](" + B + "CHANGELOG.md) "
    "for the changes of the library."
)
NO_RELEASE_GO = (
    "There is no release yet. See [CHANGELOG.md](" + B + "go/CHANGELOG.md) "
    "for the changes of the Go package."
)
NOTES = {
    "docs/c-api.md": (
        "The C library has the version of the Rust crate. "
        "See [CHANGELOG.md](" + B + "CHANGELOG.md)."
    ),
    "docs/perl.md": NO_RELEASE,
    "docs/ada.md": NO_RELEASE,
    "docs/matlab.md": NO_RELEASE,
    "docs/excel.md": NO_RELEASE,
    "docs/excel-xll.md": NO_RELEASE,
    "wasm/js/README.md": NO_RELEASE,
    "python/README.md": NO_RELEASE,
    "go/README.md": NO_RELEASE_GO,
}
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    f"Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({B}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({B}LICENSE-APACHE), at your option.\n\n"
    f"{MARK}\n"
)


def language_pages() -> list[str]:
    """Return the page of each language folder that exists."""
    out = []
    for _, folder, choices, _ in LANGUAGES:
        if folder is None or (ROOT / folder).is_dir():
            out += [c for c in choices if (ROOT / c).is_file()][:1]
    return out


def language_line() -> str:
    """Return the one line with a link for each language."""
    items = []
    for name, folder, choices, anchor in LANGUAGES:
        here = [c for c in choices if (ROOT / c).is_file()]
        if (folder is None or (ROOT / folder).is_dir()) and here:
            items.append(f"[{name}]({B}{here[0]})")
        else:
            under = f"{B}docs/pages/under-construction.md#{anchor}"
            items.append(f"[{name} (under construction)]({under})")
    return "**Languages:** " + " | ".join(items)


def strip(text: str) -> str:
    """Remove the old language line, mark and footer."""
    text = re.sub(r"(?m)^\*\*Languages:\*\*.*\n+", "", text)
    text = text.replace(MARK, "")
    text = re.sub(r"(?s)\n---\n(?:(?!\n---\n).)*?justanyone\.com.*\Z", "\n", text)
    return text.strip("\n") + "\n"


def fix(rel: str) -> None:
    """Rewrite one page."""
    path = ROOT / rel
    text = strip(path.read_text(encoding="utf-8"))
    if not rel.startswith("docs/pages/") and "\n## Release notes" not in text:
        note = NOTES.get(rel, "There is no release yet. See [CHANGELOG.md](" + B + "CHANGELOG.md).")
        text += f"\n## Release notes\n\n{note}\n"
    first, _, rest = text.partition("\n")
    rest = rest.lstrip("\n")
    body = f"{first}\n\n{language_line()}\n\n{rest.rstrip()}\n\n{FOOTER}"
    path.write_text(body, encoding="utf-8")


def main() -> None:
    """Rewrite each user page."""
    for rel in dict.fromkeys(PAGES + language_pages()):
        fix(rel)
        print("page:", rel)


main()
