#!/usr/bin/env bash
# Gate of the PHP package: build the C library, then run the plain test programs and the example of the page.
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"; [ "$here" = "${BASH_SOURCE[0]}" ] && here=.
cd "$here/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

if ! php -r 'exit(version_compare(PHP_VERSION, "8.2.0", ">=") ? 0 : 1);'; then
  echo "FAILED: PHP is older than 8.2 ($(php -r 'echo PHP_VERSION;'))"
  exit 1
fi
if ! php -r 'exit(extension_loaded("ffi") ? 0 : 1);'; then
  echo "FAILED: the PHP extension ffi is not loaded"
  exit 1
fi

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-nufft-capi
LIB="$PWD/target/release/libricemath_nufft_capi.so"
if [ ! -f "$LIB" ]; then
  echo "FAILED: $LIB was not built"
  exit 1
fi

# The replay data is tests/fixtures/values.tsv, the file that the Java step reads. The Java step
# writes no data of its own, so there is no command to repeat here.
mkdir -p target/php

while IFS= read -r f; do
  php -l "$f" >/dev/null
done < <(find php/src php/tests -name '*.php' | sort)

for t in coverage replay errors loader page; do
  RICEMATH_NUFFT_LIB="$LIB" php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 "php/tests/$t.php"
done

echo "PHP package tests: ok"
