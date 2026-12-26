"""Check and write the bibliography register of the public functions.

`--check` fails with the name and what to write. `--write` makes the generated files.
Python standard library only. See docs/bibliography/README.md for the form.
"""

import re
import sys
import tomllib
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
PUB_FN = re.compile(r"^\s*pub (?:const )?fn (\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(?:\w+\s+for\s+)?(\w+)")
BEGIN, END = "/// <!-- bibliography:begin -->", "/// <!-- bibliography:end -->"
SAME = "same-as"


def load(root: Path, rel: str) -> dict:
    """Read one TOML file; an absent file is an empty table."""
    path = root / rel
    return tomllib.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}


def lines_of(root: Path, rel: str) -> list[str]:
    """Return the non-comment lines of a text file."""
    path = root / rel
    if not path.is_file():
        return []
    return [
        x
        for x in path.read_text(encoding="utf-8").splitlines()
        if x.strip() and not x.startswith("#")
    ]


def public_functions(root: Path) -> set[str]:
    """Names of the public functions of src/: `name` or `Type::method`."""
    found: set[str] = set()
    for path in sorted((root / "src").glob("*.rs")):
        owner = None
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.startswith("impl"):
                m = IMPL.match(line)
                owner = m.group(1) if m else None
            elif line.startswith("}"):
                owner = None
            m = PUB_FN.match(line)
            if m and (line.startswith("pub") or owner):
                found.add(
                    f"{owner}::{m.group(1)}" if owner and not line.startswith("pub") else m.group(1)
                )
    return found


def slug(heading: str) -> str:
    """Return the anchor of a heading, in the form of GitHub."""
    return re.sub(r"[^a-z0-9_ -]", "", heading.lower()).replace(" ", "-")


def anchors(root: Path, file: str) -> set[str]:
    """Return the anchors of the headings of a Markdown file."""
    path = root / file
    if not path.is_file():
        return set()
    return {
        slug(m.group(1).strip())
        for m in re.finditer(r"(?m)^#{1,6}\s+(.+)$", path.read_text(encoding="utf-8"))
    }


def complete(name: str, funcs: dict, seen: frozenset = frozenset()) -> bool:
    """Tell whether the function is complete by the rules of the README."""
    entry = funcs.get(name)
    if entry is None or name in seen:
        return False
    kind = entry.get("kind")
    if kind in ("definition", "derived"):
        return True
    if kind == SAME:
        return complete(entry.get("of", ""), funcs, seen | {name})
    return any(
        r.get("read") in ("direct", "via") and r.get("locator", "missing") not in ("", "missing")
        for r in entry.get("refs", [])
    )


def spec_problems(root: Path, works: dict, funcs: dict) -> list[str]:
    """Check spec citations that have `work`: a known work, and no more read than the register."""
    best: dict[str, int] = {}
    for entry in funcs.values():
        for r in entry.get("refs", []):
            best[r.get("work", "")] = max(
                best.get(r.get("work", ""), 0), RANK.get(r.get("read"), 0)
            )
    problems = []
    for path in sorted((root / "spec").glob("*.yaml")):
        work = None
        for line in path.read_text(encoding="utf-8").splitlines():
            m = re.match(r'\s*(?:- )?work:\s*"?([\w-]+)"?\s*$', line)
            if m:
                work = m.group(1)
                if work not in works:
                    problems.append(
                        f"{path.name}: citation names work {work}, which is not in works.toml"
                    )
            m = re.match(r"\s*read:\s*(\w+)", line)
            if m and work:
                if RANK.get(m.group(1), 0) > best.get(work, 0):
                    problems.append(
                        f"{path.name}: read {m.group(1)} of {work} is more than the register says;"
                        " write read: none"
                    )
                work = None
    return problems


def entry_problems(root: Path, name: str, entry: dict, works: dict, funcs: dict) -> list[str]:
    """Return the problems of one entry of functions.toml."""
    out: list[str] = []
    kind = entry.get("kind")
    if kind not in KINDS:
        out.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if kind == SAME:
        if entry.get("of") not in funcs:
            out.append(f"{name}: same-as needs `of` = the plain function that has an entry")
        if entry.get("refs"):
            out.append(f"{name}: a same-as entry has no refs")
    else:
        file, _, heading = entry.get("method", "").partition("#")
        if not file or heading not in anchors(root, file):
            out.append(
                f"{name}: method heading missing; write a section in docs/methods/<module>.md"
                ' and set method = "docs/methods/<module>.md#<heading>"'
            )
    for r in entry.get("refs", []):
        out += ref_problems(name, r, works)
    return out


def ref_problems(name: str, r: dict, works: dict) -> list[str]:
    """Return the problems of one ref."""
    work = r.get("work")
    out: list[str] = []
    if work not in works:
        out.append(f"{name}: ref names work {work}, which is not in works.toml")
    if r.get("read") not in READS:
        out.append(f"{name}: ref {work}: read must be direct, via or none")
    if r.get("role") not in ROLES:
        out.append(f"{name}: ref {work}: role must be one of {sorted(ROLES)}")
    if r.get("read") == "via" and r.get("via") not in works:
        out.append(f"{name}: ref {work}: via must be the key of the work that was read")
    no_locator = r.get("locator", "missing") in ("", "missing")
    if r.get("read") in ("direct", "via") and no_locator:
        out.append(
            f"{name}: ref {work}: a direct or via ref needs a locator (page, section, equation)"
        )
    return out


def gap_problems(name: str, line: str, public: set[str], funcs: dict, first: set[str]) -> list[str]:
    """Return the problems of one line of the gap list."""
    out: list[str] = []
    if name not in public:
        out.append(f"{name}: in docs/missing-citations.txt but not a public function of src/")
    elif complete(name, funcs):
        out.append(f"{name}: complete; remove it from docs/missing-citations.txt")
    if name not in first:
        out.append(
            f"{name}: not in docs/bibliography/first-gaps.txt; the gap list only gets shorter,"
            " so close the gap instead"
        )
    if "\t" not in line or not line.split("\t", 1)[1].strip():
        out.append(f"{name}: write `name<TAB>reason` in docs/missing-citations.txt")
    return out


def check(root: Path) -> list[str]:
    """Return one message for each problem: the name and what to write."""
    works = load(root, "docs/bibliography/works.toml")
    funcs = load(root, "docs/bibliography/functions.toml")
    first = set(lines_of(root, "docs/bibliography/first-gaps.txt"))
    gaps = {x.split("\t")[0]: x for x in lines_of(root, "docs/missing-citations.txt")}
    public = public_functions(root)
    out: list[str] = []
    for name in sorted(public):
        covered = name in funcs or any(k.endswith("::*") and name.startswith(k[:-1]) for k in funcs)
        if not covered and name not in gaps:
            out.append(
                f'{name}: no entry; add ["{name}"] to docs/bibliography/functions.toml'
                " or a line to docs/missing-citations.txt"
            )
    for name, entry in sorted(funcs.items()):
        if not name.endswith("::*") and name not in public:
            out.append(f"{name}: not a public function of src/; remove the entry")
        out += entry_problems(root, name, entry, works, funcs)
    for name in sorted(gaps):
        out += gap_problems(name, gaps[name], public, funcs, first)
    out += [
        f"{name}: not complete and not in docs/missing-citations.txt; add `{name}<TAB>reason`"
        for name in sorted(funcs)
        if name in public and name not in gaps and not complete(name, funcs)
    ]
    out += spec_problems(root, works, funcs)
    if not out:
        out += differences(root, works, funcs, gaps)
    return out


def bib_entry(key: str, w: dict) -> str:
    """One BibTeX entry."""
    kinds = {"paper": "article", "book": "book", "report": "techreport"}
    kind = kinds.get(w.get("kind", ""), "misc")
    fields = [
        ("author", " and ".join(w.get("authors", []))),
        ("title", w.get("title")),
        ("year", w.get("year")),
        ("journal", w.get("container")),
        ("volume", w.get("volume")),
        ("number", w.get("issue")),
        ("pages", w.get("pages")),
        ("publisher", w.get("publisher")),
        ("doi", w.get("doi")),
        ("url", w.get("url")),
    ]
    body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields if v not in (None, ""))
    return f"@{kind}{{{key},\n{body}\n}}\n"


READ_WORDS = {"direct": "read directly", "via": "read through another work", "none": "not read"}


def readme_line(funcs: dict, gaps: dict) -> str:
    """Return the one README line with the true counts."""
    names = sorted(n for n in funcs if not n.endswith("::*"))
    done = sum(1 for n in names if complete(n, funcs))
    return (
        f"Sources: {done} of {len(names)} public functions are complete in the register; "
        f"{len(gaps)} are listed in [docs/missing-citations.txt](docs/missing-citations.txt). "
        "See [the bibliography](docs/pages/bibliography.md)."
    )


def reference_block(entry: dict, works: dict) -> list[str]:
    """Return the generated lines of the rustdoc `# References` part."""
    lines = [BEGIN, "///", "/// # References", "///"]
    if entry.get("kind") == SAME:
        lines.append(f"/// Same method as [`{entry['of']}`]; see its references.")
    for r in entry.get("refs", []):
        w = works[r["work"]]
        who = ", ".join(w.get("authors", [])) or "no named author"
        lines.append(
            f"/// - {who} ({w.get('year')}), {w.get('title')}: {r.get('role')},"
            f" {READ_WORDS[r['read']]}."
        )
    if entry.get("method"):
        lines.append(f"/// - Method: `{entry['method']}`.")
    lines.append(END)
    return lines


def generated(root: Path, works: dict, funcs: dict, gaps: dict) -> dict[str, str]:
    """Return every generated file as path -> text."""
    files: dict[str, str] = {
        "docs/bibliography/works.bib": "\n".join(starmap(bib_entry, sorted(works.items())))
    }
    users: dict[str, list[str]] = {}
    for name, e in sorted(funcs.items()):
        for r in e.get("refs", []):
            users.setdefault(r["work"], []).append(f"`{name}` ({READ_WORDS[r['read']]})")
    page = [
        "# Bibliography",
        "",
        "Generated by `tools/bibliography.py --write`. Do not edit by hand.",
        "",
    ]
    for key, w in sorted(works.items()):
        who = ", ".join(w.get("authors", [])) or "No named author"
        page += [
            f"## {key}",
            "",
            f"{who} ({w.get('year')}). {w.get('title')}.",
            f"Checked: {w.get('checked', 'no')}.",
            "",
        ]
        page += ["Used by: " + ("; ".join(users.get(key, [])) or "no function") + ".", ""]
    files["docs/pages/bibliography.md"] = "\n".join(page)
    # rustdoc blocks, one file at a time
    for path in sorted((root / "src").glob("*.rs")):
        files[f"src/{path.name}"] = rewrite_rust(path.read_text(encoding="utf-8"), funcs, works)
    fpage = root / "docs/pages/functions.md"
    if fpage.is_file():
        files["docs/pages/functions.md"] = rewrite_functions_page(
            fpage.read_text(encoding="utf-8"), funcs, works
        )
    readme = (root / "README.md").read_text(encoding="utf-8")
    line = readme_line(funcs, gaps)
    files["README.md"] = re.sub(r"(?m)^Sources: .*\n", "", readme)
    head, mark, tail = files["README.md"].partition("\n## Release notes")
    middle = head.rstrip("\n") + "\n\n" + line + "\n"
    files["README.md"] = middle + (mark and "\n## Release notes") + tail
    return files


def rewrite_rust(text: str, funcs: dict, works: dict) -> str:
    """Put the generated block at the end of the doc comment of each registered function."""
    text = re.sub(
        r"[ \t]*" + re.escape(BEGIN) + r".*?" + re.escape(END) + r"\n", "", text, flags=re.DOTALL
    )
    out: list[str] = []
    owner = None
    for line in text.split("\n"):
        if line.startswith("impl"):
            m = IMPL.match(line)
            owner = m.group(1) if m else None
        elif line.startswith("}"):
            owner = None
        m = PUB_FN.match(line)
        if m:
            name = f"{owner}::{m.group(1)}" if owner and not line.startswith("pub") else m.group(1)
            entry = funcs.get(name)
            if entry and (entry.get("refs") or entry.get("kind") == SAME):
                indent = line[: len(line) - len(line.lstrip())]
                at = len(out)
                while at > 0 and out[at - 1].lstrip().startswith("#["):
                    at -= 1
                out[at:at] = [indent + b for b in reference_block(entry, works)]
        out.append(line)
    return "\n".join(out)


def rewrite_functions_page(text: str, funcs: dict, works: dict) -> str:
    """Add or replace one `Sources:` line below each function heading."""
    text = re.sub(r"(?m)\n*^\*\*Sources:\*\* .*\n\n?", "\n", text)
    parts = re.split(r"(?m)^(### .+)$", text)
    out = [parts[0]]
    for i in range(1, len(parts), 2):
        head, body = parts[i], parts[i + 1]
        name = head[4:].strip()
        e = funcs.get(name)
        if e is None:
            out += [head, body]
            continue
        if e.get("kind") == SAME:
            src = f"same as `{e['of']}`"
        else:
            src = (
                "; ".join(
                    f"{works[r['work']].get('title')} ({READ_WORDS[r['read']]})"
                    for r in e.get("refs", [])
                )
                or "definition in this repository"
            )
        line = f"**Sources:** {src}. Method: `{e.get('method', 'none')}`.\n\n"
        cut = body.find("\n## ")
        cut = len(body) if cut < 0 else cut + 1
        out += [head, body[:cut].rstrip("\n") + "\n\n" + line + body[cut:]]
    return "".join(out)


def differences(root: Path, works: dict, funcs: dict, gaps: dict) -> list[str]:
    """Return one problem for each written file that differs from what --write gives."""
    return [
        f"{rel}: differs from the generated text; run python3 -I tools/bibliography.py --write"
        for rel, text in generated(root, works, funcs, gaps).items()
        if not (root / rel).is_file() or (root / rel).read_text(encoding="utf-8") != text
    ]


def write(root: Path) -> None:
    """Write the generated files."""
    works = load(root, "docs/bibliography/works.toml")
    funcs = load(root, "docs/bibliography/functions.toml")
    gaps = {x.split("\t")[0]: x for x in lines_of(root, "docs/missing-citations.txt")}
    for rel, text in generated(root, works, funcs, gaps).items():
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        (root / rel).write_text(text, encoding="utf-8")


def main(argv: list[str]) -> int:
    """Run `--check` or `--write` on the repository, or on `--root DIR`."""
    root = ROOT
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    if "--write" in argv:
        write(root)
        return 0
    problems = check(root)
    for p in problems:
        print(p)
    print("bibliography: " + ("FAILED" if problems else "ok"))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
