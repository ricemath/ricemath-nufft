#!/usr/bin/env bash
# Gate of the Kotlin package: build the C library and the Java classes, compile the Kotlin layer,
# run the tests and the example of the page. Works alone in a new clone.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "FAILED: javac is not installed; the Kotlin step cannot run"; exit 1; }
command -v java >/dev/null 2>&1 || { echo "FAILED: java is not installed; the Kotlin step cannot run"; exit 1; }
KOTLINC_REAL="$(readlink -f "$(command -v kotlinc)")"
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "FAILED: kotlin-stdlib.jar is not in ../lib beside $KOTLINC_REAL"; exit 1; }

case "$(uname -s)" in Darwin) LIB=libricemath_nufft_capi.dylib;; *) LIB=libricemath_nufft_capi.so;; esac
cargo build --release --offline --locked -p ricemath-nufft-capi
[ -f "target/release/$LIB" ] || { echo "FAILED: target/release/$LIB was not made"; exit 1; }

python3 -I kotlin/tools/gen_kotlin.py --check

OUT="$PWD/target/kotlin"
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/example"
# The replay data is the file tests/fixtures/values.tsv of the repository. The Java step reads the
# same file and no command writes it, so no step has to leave it for this one.
[ -f tests/fixtures/values.tsv ] || { echo "FAILED: tests/fixtures/values.tsv is missing"; exit 1; }

javac --release 22 -Xlint:all,-restricted -Werror -d "$OUT/java" $(find java/src/main/java -name '*.java' | sort)

# The example and its output come from the page.
python3 -I - "$OUT/example" <<'PY'
import pathlib
import re
import sys

out = pathlib.Path(sys.argv[1])
text = pathlib.Path("kotlin/README.md").read_text(encoding="utf-8")
example = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```kotlin\n(.*?)```", example, re.S)
shown = re.search(r"\nOutput:\n\n```\n(.*?)```", example, re.S)
if not code or not shown:
    sys.exit("kotlin/README.md: the example or its output is missing")
(out / "Example.kt").write_text(code.group(1), encoding="utf-8")
(out / "expected.txt").write_text(shown.group(1), encoding="utf-8")
PY

JAVA_RUN=(java --enable-native-access=ALL-UNNAMED "-Dricemath.nufft.lib=$PWD/target/release/$LIB")
CP="$OUT/java:$OUT/classes:$STDLIB"
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" \
  $(find kotlin/src/main/kotlin kotlin/src/test/kotlin -name '*.kt' | sort)
for t in coverage replay errors page; do
  "${JAVA_RUN[@]}" -cp "$CP" com.ricemath.nufft.kotlin.TestMainKt "$t"
done

kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/example/classes" "$OUT/example/Example.kt"
"${JAVA_RUN[@]}" -cp "$CP:$OUT/example/classes" com.ricemath.nufft.kotlin.example.ExampleKt > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt"
echo "Kotlin: all tests and the example passed"
