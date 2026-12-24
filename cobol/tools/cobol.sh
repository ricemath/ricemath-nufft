#!/usr/bin/env bash
# Builds and runs the COBOL tests against the C library in target/release (GnuCOBOL 3 or later).
# Use: cobol/tools/cobol.sh test | build
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
lib="${RM_NUFFT_LIBDIR:-$root/target/release}"
out="$root/target/cobol"
command -v cobc >/dev/null 2>&1 || { echo "FAILED: cobc (GnuCOBOL 3 or later) is not installed"; exit 1; }
major=$(cobc --version | sed -n '1s/.* \([0-9][0-9]*\)\.[0-9].*/\1/p')
[ "${major:-0}" -ge 3 ] || { echo "FAILED: cobc is older than GnuCOBOL 3"; exit 1; }
# The gate puts other toolchains first on PATH; cobc needs the system C compiler that has gmp.h.
sys_cc="$(PATH=/usr/bin:/bin:/usr/local/bin command -v gcc || true)"
if [ -n "$sys_cc" ] && [ -z "${COB_CC:-}" ]; then export COB_CC="$sys_cc"; fi
mkdir -p "$out"
python3 -I "$root/cobol/tools/flatten_fixtures.py" "${RM_NUFFT_FIXTURES:-$root/tests/fixtures/values.tsv}" "$out/fixtures.dat"
for t in COVERAGE FIXTURES; do
  cobc -x -free -fstatic-call -I "$root/cobol/copy" "$root/cobol/tests/$t.cob" \
    -L "$lib" -lricemath_nufft_capi -Q "-Wl,-rpath,$lib" -o "$out/$t" 2> "$out/$t.log" || { cat "$out/$t.log"; exit 1; }
done
cobc -x -free -fstatic-call -I "$root/cobol/copy" "$root/cobol/examples/EXAMPLE.cob" \
  -L "$lib" -lricemath_nufft_capi -Q "-Wl,-rpath,$lib" -o "$out/EXAMPLE" 2> "$out/EXAMPLE.log" || { cat "$out/EXAMPLE.log"; exit 1; }
if [ "${1:-test}" = build ]; then exit 0; fi
"$out/COVERAGE"
RM_NUFFT_FLAT="$out/fixtures.dat" "$out/FIXTURES"
"$out/EXAMPLE" > "$out/example.out"
cmp "$root/cobol/examples/example.out" "$out/example.out"
python3 -I - "$root" <<'PY'
import re, sys, pathlib
root = pathlib.Path(sys.argv[1])
page = (root / "cobol/README.md").read_text(encoding="utf-8")
ex = re.findall(r"```cobol\n(.*?)```", page, re.S)
assert ex[-1] == (root / "cobol/examples/EXAMPLE.cob").read_text(encoding="utf-8"), "README example differs"
out = re.findall(r"```text\n(.*?)```", page, re.S)
assert out[-1] == (root / "cobol/examples/example.out").read_text(encoding="utf-8"), "README output differs"
PY
