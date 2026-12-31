"""Run the complete examples of the task guides and check their printed results."""

import asyncio
import os
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FENCE = re.compile(r"^```(\w+)\n(.*?)^```", re.MULTILINE | re.DOTALL)


async def execute(args: list[str], cwd: Path) -> str:
    """Execute a local program without a shell and limit its run time."""
    process = await asyncio.create_subprocess_exec(
        *args, cwd=cwd, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE,
    )
    try:
        stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=45)
    except TimeoutError:
        process.kill()
        await process.wait()
        raise
    if process.returncode:
        message = f"example failed: {stderr.decode()}"
        raise RuntimeError(message)
    return stdout.decode()


def run(args: list[str], cwd: Path) -> str:
    """Run a checked example and return its output."""
    return asyncio.run(execute(args, cwd))


def compare(actual: str, expected: str) -> None:
    """Require the printed result to match every character of the page."""
    if actual != expected:
        message = f"guide result differs: expected {expected!r}, got {actual!r}"
        raise ValueError(message)


def blocks(path: Path) -> dict[str, str]:
    """Read one complete Rust program, Python program and shared printed result."""
    text = path.read_text(encoding="utf-8")
    found = FENCE.findall(text)
    if sorted(language for language, _ in found) != ["python", "rust", "text"]:
        message = f"{path.name}: need exactly one rust, python and text block"
        raise ValueError(message)
    for heading in ("## Inputs", "## Errors", "## Pitfalls", "## Related"):
        if heading not in text:
            message = f"{path.name}: missing {heading}"
            raise ValueError(message)
    return dict(found)


def reject_wrong_number(actual: str, expected: str) -> None:
    """Prove that changing a printed number fails the same check used for the page."""
    wrong, count = re.subn(r"\d", "9", expected, count=1)
    if not count or wrong == expected:
        message = "example needs a number that the mutation can change"
        raise ValueError(message)
    try:
        compare(actual, wrong)
    except ValueError:
        return
    message = "wrong guide number was accepted"
    raise AssertionError(message)


def check(directory: Path, *, rust_only: bool) -> None:
    """Check guide links, compile Rust examples and run both language examples."""
    guides = ROOT / "docs/guide"
    index = (guides / "index.md").read_text(encoding="utf-8")
    names = re.findall(r"\]\(([a-z0-9-]+\.md)\)", index)
    pages = sorted(path for path in guides.glob("*.md")
                   if path.name not in ("index.md", "numbers-with-an-uncertainty.md"))
    if not 4 <= len(pages) <= 8 or any(path.name not in names for path in pages):
        message = "index must link to four to eight complete task guides"
        raise ValueError(message)
    if "numbers-with-an-uncertainty.md" not in names:
        message = "index must retain the uncertainty guide"
        raise ValueError(message)
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    install, link = readme.index("## Install"), readme.index("](docs/guide/index.md)")
    if link < install:
        message = "README guide link must follow Install"
        raise ValueError(message)
    (directory / "src/bin").mkdir(parents=True)
    manifest = ('[package]\nname = "guide-examples"\nversion = "0.0.0"\nedition = "2024"\n'
                '[dependencies]\nricemath-nufft = { path = "'
                + ROOT.as_posix() + '" }\n[workspace]\n'
                '[patch.crates-io]\nricemath-core = { path = "'
                + (ROOT / "vendor/generated/num-core").as_posix() + '" }\n')
    (directory / "Cargo.toml").write_text(manifest, encoding="utf-8")
    examples = [(path, blocks(path)) for path in pages]
    for path, code in examples:
        (directory / "src/bin" / path.with_suffix(".rs").name).write_text(
            code["rust"], encoding="utf-8",
        )
    for path, code in examples:
        actual = run(["/usr/bin/env", "cargo", "run", "--offline", "--quiet",
                      "--target-dir", str(ROOT / "target/guide-examples"),
                      "--bin", path.stem], directory)
        compare(actual, code["text"])
        reject_wrong_number(actual, code["text"])
        if not rust_only:
            program = directory / "example.py"
            program.write_text(code["python"], encoding="utf-8")
            actual = run([sys.executable, str(program)], ROOT)
            compare(actual, code["text"])
            reject_wrong_number(actual, code["text"])
        print(f"{path.name}: examples pass; wrong number rejected")


def main() -> None:
    """Use a temporary package so no generated source enters the repository."""
    os.environ["PYTHONPATH"] = str(ROOT / "python")
    with tempfile.TemporaryDirectory(prefix="nufft-guides-") as temporary:
        check(Path(temporary), rust_only="--rust-only" in sys.argv)


if __name__ == "__main__":
    main()
