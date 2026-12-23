#!/usr/bin/env bash
# Runs fpm in fortran/ against the C library built in target/release.
# Use: fortran/tools/fpm.sh build | test | run ...
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
lib="${RM_NUFFT_LIBDIR:-$root/target/release}"
export RM_NUFFT_FIXTURES="${RM_NUFFT_FIXTURES:-$root/tests/fixtures/values.tsv}"
export FPM_LDFLAGS="-Wl,--no-as-needed -L$lib -lricemath_nufft_capi -Wl,-rpath,$lib -ldl -lpthread -lm"
cd "$root/fortran"
exec fpm "$@"
