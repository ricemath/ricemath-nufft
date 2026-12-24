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
mkdir -p "$out"
python3 -I "$root/cobol/tools/flatten_fixtures.py" "${RM_NUFFT_FIXTURES:-$root/tests/fixtures/values.tsv}" "$out/fixtures.dat"
for t in COVERAGE FIXTURES; do
  cobc -x -free -fstatic-call -I "$root/cobol/copy" "$root/cobol/tests/$t.cob" \
    -L "$lib" -lricemath_nufft_capi -Q "-Wl,-rpath,$lib" -o "$out/$t" 2> "$out/$t.log" || { cat "$out/$t.log"; exit 1; }
done
if [ "${1:-test}" = build ]; then exit 0; fi
"$out/COVERAGE"
RM_NUFFT_FLAT="$out/fixtures.dat" "$out/FIXTURES"
