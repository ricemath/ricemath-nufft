"""Check the spec files in spec/ against the public functions of the source."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MODULES = ("complex", "grid", "line", "nudft", "plan", "targets", "uncertainty")
KEYS = (
    "name",
    "module",
    "status",
    "functions",
    "signatures",
    "summary",
    "fixture",
    "formula",
    "range_note",
    "citations",
    "validation",
    "types",
)
PUB_FN = re.compile(r"^\s*pub (?:const )?fn (\w+)")


def unquote(text: str) -> str:
    """Return a scalar without its double quotes."""
    text = text.strip()
    if len(text) >= 2 and text[0] == text[-1] == '"':
        return text[1:-1].replace('\\"', '"').replace("\\\\", "\\")
    return text


def parse(path: Path) -> dict:
    """Read the small YAML subset of the spec files: scalars, block text, lists."""
    data: dict = {}
    key = ""
    for raw in path.read_text(encoding="utf-8").splitlines():
        top = re.match(r"^(\w+):(?: (.*))?$", raw)
        if top:
            key, rest = top.group(1), top.group(2)
            if rest in (None, "[]"):
                data[key] = []
            elif rest == "|":
                data[key] = ""
            else:
                data[key] = unquote(rest)
        elif key and isinstance(data.get(key), str) and raw.startswith("  "):
            data[key] += raw[2:] + "\n"
        elif key and isinstance(data.get(key), list):
            item = re.match(r"^  - (?:(\w+): )?(.*)$", raw)
            more = re.match(r"^    (\w+): (.*)$", raw)
            if item and item.group(1):
                data[key].append({item.group(1): unquote(item.group(2))})
            elif item:
                data[key].append(unquote(item.group(2)))
            elif more and data[key] and isinstance(data[key][-1], dict):
                data[key][-1][more.group(1)] = unquote(more.group(2))
    return data


def public_functions() -> dict[str, set[str]]:
    """Return the names of the `pub fn` items of each module."""
    found: dict[str, set[str]] = {}
    for module in MODULES:
        text = (ROOT / "src" / f"{module}.rs").read_text(encoding="utf-8")
        found[module] = {m.group(1) for line in text.splitlines() if (m := PUB_FN.match(line))}
    return found


def check_one(path: Path, spec: dict, public: dict[str, set[str]]) -> tuple[list[str], set[str]]:
    """Return the problems of one spec and the functions it names."""
    problems = [f"{path.name}: key {k} is missing" for k in KEYS if k not in spec]
    module = spec.get("module", "")
    names = {f.rsplit("::", 1)[-1] for f in spec.get("functions", [])}
    if module not in public:
        problems.append(f"{path.name}: module {module!r} is not one of the checked modules")
    problems += [
        f"{path.name}: function {f} does not exist in src/{module}.rs"
        for f in sorted(names)
        if f not in public.get(module, set())
    ]
    for entry in spec.get("validation", []):
        test = entry.get("test", "") if isinstance(entry, dict) else ""
        file, _, test_name = test.partition("::")
        target = ROOT / file
        if not file or not target.is_file():
            problems.append(f"{path.name}: test file {file!r} does not exist")
        elif test_name and f"fn {test_name}(" not in target.read_text(encoding="utf-8"):
            problems.append(f"{path.name}: test {test_name} is not in {file}")
    return problems, {f"{module}:{n}" for n in names}


def main() -> int:
    """Run the checks and print each problem."""
    public = public_functions()
    problems: list[str] = []
    covered: set[str] = set()
    files = sorted((ROOT / "spec").glob("*.yaml"))
    for path in files:
        found, names = check_one(path, parse(path), public)
        problems += found
        covered |= names
    for module, names in public.items():
        problems += [
            f"src/{module}.rs: pub fn {n} is in no spec"
            for n in sorted(names)
            if f"{module}:{n}" not in covered
        ]
    for line in problems:
        print(line)
    print(f"check_specs: {len(files)} spec files, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
