#!/usr/bin/env bash
# Gate of the Visual Basic package: build the C library and the C# assembly, build the Visual Basic
# tests and example with no package source, run the tests and the example of the page.
# Works alone in a new clone.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

case "$(uname -s)" in Darwin) LIB=libricemath_nufft_capi.dylib;; *) LIB=libricemath_nufft_capi.so;; esac
cargo build --release --offline --locked -p ricemath-nufft-capi
[ -f "target/release/$LIB" ] || { echo "FAILED: target/release/$LIB was not made"; exit 1; }

OUT="$PWD/target/vb"
mkdir -p "$OUT"
mkdir -p "$OUT/nosrc" "$OUT/example-check"

# The replay data is the file tests/fixtures/values.tsv of the repository. The C# step reads the
# same file and no command writes it, so no step has to leave it for this one.
[ -f tests/fixtures/values.tsv ] || { echo "FAILED: tests/fixtures/values.tsv is missing"; exit 1; }

# The example and its output come from the page.
python3 -I - "$OUT/example-check" <<'PY'
import pathlib
import re
import sys

out = pathlib.Path(sys.argv[1])
text = pathlib.Path("vb/README.md").read_text(encoding="utf-8")
example = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```vb\n(.*?)```", example, re.S)
shown = re.search(r"\nOutput:\n\n```\n(.*?)```", example, re.S)
if not code or not shown:
    sys.exit("vb/README.md: the example or its output is missing")
(out / "Program.vb").write_text(code.group(1), encoding="utf-8")
(out / "expected.txt").write_text(shown.group(1), encoding="utf-8")
PY
diff -u "$OUT/example-check/Program.vb" vb/example/Program.vb

RESTORE=(-p:RestoreSources="$OUT/nosrc")
for proj in vb/tests/RiceMath.Nufft.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$proj" "${RESTORE[@]}"
  dotnet build "$proj" -c Release --no-restore -warnaserror
done

export RICEMATH_NUFFT_LIB="$PWD/target/release/$LIB"
dotnet "$OUT/bin/RiceMath.Nufft.Vb.Tests/release/RiceMath.Nufft.Vb.Tests.dll"
dotnet "$OUT/bin/RiceMath.Nufft.Vb.Example/release/RiceMath.Nufft.Vb.Example.dll" > "$OUT/example-check/actual.txt"
diff -u "$OUT/example-check/expected.txt" "$OUT/example-check/actual.txt"
echo "Visual Basic: all tests and the example passed"
