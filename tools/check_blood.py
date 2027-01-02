"""Check native Blood sources and require a complete, fresh test summary."""

import re
import sys
import tomllib
from pathlib import Path

MATH = frozenset(
    [
        "exp",
        "exp2",
        "expm1",
        "ln",
        "log1p",
        "log2",
        "log10",
        "pow",
        "sin",
        "cos",
        "sin_cos",
        "tan",
        "asin",
        "acos",
        "atan",
        "atan2",
        "sinh",
        "cosh",
        "tanh",
        "cbrt",
        "hypot",
        "erf",
        "erfc",
    ],
)
TOKEN = re.compile(r'"(?:\\.|[^"\\])*"|[A-Za-z_]\w*|[^\s]')


def uncomment(text: str) -> str:
    """Remove line and nested block comments while preserving quoted strings."""
    out, pos, depth = [], 0, 0
    while pos < len(text):
        pair = text[pos : pos + 2]
        if pair == "/*":
            depth += 1
            pos += 2
        elif depth:
            if pair == "*/":
                depth -= 1
                pos += 2
                out.append(" ")
            else:
                pos += 1
        elif pair == "//":
            end = text.find("\n", pos)
            pos = len(text) if end < 0 else end
            out.append("\n")
        elif text[pos] == '"':
            match = TOKEN.match(text, pos)
            if match is None:
                sys.exit("Blood: unterminated string")
            out.append(match[0])
            pos = match.end()
        else:
            out.append(text[pos])
            pos += 1
    if depth:
        sys.exit("Blood: unterminated block comment")
    return "".join(out)


def tokens(text: str) -> list[str]:
    """Return the non-comment tokens; optional trailing commas are immaterial."""
    return TOKEN.findall(uncomment(text))


def normalized(text: str) -> list[str]:
    """Return tokens without optional trailing commas."""
    return tokens(re.sub(r",\s*([}\]])", r"\1", uncomment(text)))


def source(path: Path, root: Path) -> int:
    """Check one source and count its test declarations."""
    words = tokens(path.read_text())
    if path.name == "package.blood" and "ffi" in words:
        sys.exit(f"{path}: ffi is forbidden")
    if "extern" in words:
        sys.exit(f"{path}: extern is forbidden")
    native = path.is_relative_to(root / "blood/nufft")
    test = path.stem.endswith("_tests") or "tests" in path.relative_to(root / "blood").parts
    count = 0
    for index, word in enumerate(words[:-1]):
        count += int(word == "test" and words[index + 1].startswith('"'))
        if native and word in MATH and words[index + 1] == "(":
            sys.exit(f"{path}: standard math call {word} is forbidden")
        if native and not test and words[index : index + 4] == ["std", ".", "sys", "."]:
            sys.exit(f"{path}: non-test std.sys access is forbidden")
    return count


def check(root: Path) -> int:
    """Validate the manifests and native-only rules; return the positive test count."""
    workspace = root / "blood/workspace.blood"
    expected = 'Workspace { members: ["nufft", "check", "example", "bench"], toolchain: "0.0.25" }'
    if normalized(workspace.read_text()) != normalized(expected):
        sys.exit(f"{workspace}: require {expected}")
    package = root / "blood/nufft/package.blood"
    version = tomllib.loads((root / "Cargo.toml").read_text())["package"]["version"]
    expected = f'Package {{ name: "ricemath_nufft", version: "{version}", caps: [] }}'
    if normalized(package.read_text()) != normalized(expected):
        sys.exit(f"{package}: require {expected}; no deps, test_deps, ffi or other capabilities")
    bench = root / "blood/bench/package.blood"
    expected = 'Package { name: "bench", deps: [Dep { name: "ricemath_nufft" }], caps: [] }'
    if not bench.is_file() or normalized(bench.read_text()) != normalized(expected):
        sys.exit(f"{bench}: require {expected}; unpublished, no ffi, no other dependency")
    count = 0
    paths = list((root / "blood").rglob("*.blood"))
    paths += list((root / "blood").rglob("*.blood.in"))
    for path in sorted(paths):
        if ".blood" in path.relative_to(root / "blood").parts:
            continue
        count += source(path, root)
    if count == 0:
        sys.exit(f"{root}/blood/nufft: no source tests")
    return count


def test_output(count: int) -> None:
    """Forward live output, then reject cached, partial or nonzero test results."""
    summaries, cached = [], False
    for line in sys.stdin:
        print(line, end="", flush=True)
        fields = dict(
            re.findall(r"\b(picked|executed|passed|failed|skipped|refused)=(\d+)\b", line)
        )
        if "picked" in fields:
            summaries.append(fields)
        cached |= any(int(n) > 0 for n in re.findall(r"\bcached=(\d+)", line))
    expected = dict(
        zip(
            ("picked", "executed", "passed", "failed", "skipped", "refused"),
            map(str, (count, count, count, 0, 0, 0)),
            strict=True,
        )
    )
    if summaries != [expected] or cached:
        sys.exit(f"Blood: require fresh tests {expected}; cached or incomplete execution rejected")
    print(f"Blood: {count} source tests executed and passed")


def main() -> None:
    """Check a repository tree, or check its live test output from stdin."""
    count = check(Path(sys.argv[1]) if len(sys.argv) > 1 else Path.cwd())
    if sys.argv[-1] == "--test-output":
        test_output(count)
    else:
        print(f"Blood source and manifest checks: ok ({count} tests)")


if __name__ == "__main__":
    main()
