#!/usr/bin/env bash
# Gate of the Swift package: build the C library, build the package with warnings as errors, run the
# XCTest tests and the example of the page. Works alone in a new clone.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

case "$(uname -s)" in Darwin) LIB=libricemath_nufft_capi.dylib;; *) LIB=libricemath_nufft_capi.so;; esac
cargo build --release --offline --locked -p ricemath-nufft-capi
[ -f "target/release/$LIB" ] || { echo "FAILED: target/release/$LIB was not made"; exit 1; }

python3 -I swift/tools/gen_swift.py --check

# The replay data is the file tests/fixtures/values.tsv of the repository. The Java step reads the
# same file and no command writes it, so no step has to leave it for this one.
[ -f tests/fixtures/values.tsv ] || { echo "FAILED: tests/fixtures/values.tsv is missing"; exit 1; }

OUT="$PWD/target/swift"
mkdir -p "$OUT"
LIBDIR="$PWD/target/release"
SWIFT_FLAGS=(--package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors
  -Xlinker "-L$LIBDIR" -Xlinker -rpath -Xlinker "$LIBDIR")

# The example and its output come from the page.
python3 -I - "$OUT" <<'PY'
import pathlib
import re
import sys

out = pathlib.Path(sys.argv[1])
text = pathlib.Path("swift/README.md").read_text(encoding="utf-8")
example = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```swift\n(.*?)```", example, re.S)
shown = re.search(r"\nOutput:\n\n```\n(.*?)```", example, re.S)
if not code or not shown:
    sys.exit("swift/README.md: the example or its output is missing")
(out / "page-example.swift").write_text(code.group(1), encoding="utf-8")
(out / "expected.txt").write_text(shown.group(1), encoding="utf-8")
PY
diff -u "$OUT/page-example.swift" swift/Sources/RiceMathNufftExample/main.swift

swift test "${SWIFT_FLAGS[@]}" 2>&1 | tee "$OUT/test-output.txt"
if grep -q 'skipped' "$OUT/test-output.txt"; then
  echo "FAILED: a Swift test was skipped"; exit 1
fi
COUNT="$(grep -E '^[[:space:]]*Executed [0-9]+ tests?,' "$OUT/test-output.txt" | tail -n 1 | sed -E 's/^[[:space:]]*Executed ([0-9]+) tests?,.*/\1/')"
if [ -z "$COUNT" ] || [ "$COUNT" -lt 1 ]; then
  echo "FAILED: no XCTest test ran"; exit 1
fi
grep -Eq 'with 0 failures' "$OUT/test-output.txt" || { echo "FAILED: the XCTest summary has no 'with 0 failures'"; exit 1; }

swift run "${SWIFT_FLAGS[@]}" RiceMathNufftExample > "$OUT/actual.txt"
diff -u "$OUT/expected.txt" "$OUT/actual.txt"
echo "Swift: $COUNT tests and the example passed"
