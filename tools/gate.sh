#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/rlang/bin:$PATH"
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; fi
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "language function coverage (every language folder has every function of the C header)"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
step "language page coverage (every function of docs/pages/functions.md is on each checked page)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  if [ -f tools/gen_capi.py ]; then python3 -I tools/gen_capi.py --check; fi
  if [ -f capi/tests/example.c ]; then
    gcc -std=c99 -Wall -Wextra -Werror $C_INC capi/tests/example.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/c-example
    target/release/c-example > target/release/c-example.out
    cmp capi/tests/example.out target/release/c-example.out
    python3 -I - <<'PY'
import re, pathlib
doc = pathlib.Path("docs/c-api.md").read_text(encoding="utf-8")
code = re.search(r"```c\n(.*?)```", doc, re.S).group(1)
text = re.search(r"```text\n(.*?)```", doc, re.S).group(1)
assert code == pathlib.Path("capi/tests/example.c").read_text(encoding="utf-8"), "docs/c-api.md example differs"
assert text == pathlib.Path("capi/tests/example.out").read_text(encoding="utf-8"), "docs/c-api.md output differs"
PY
  fi
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "crate package: unpack it outside the repository and run its tests with no python3, node or git"
PKG_ROOT="$PWD"
rm -f target/package/ricemath-nufft-*.crate
cargo package --no-verify --allow-dirty --offline --quiet
PKG_CRATES=(target/package/ricemath-nufft-*.crate)
if [ "${#PKG_CRATES[@]}" -ne 1 ] || [ ! -f "${PKG_CRATES[0]}" ]; then echo "FAILED: expected exactly one .crate file"; exit 1; fi
PKG_TMP="$(mktemp -d "${TMPDIR:-/tmp}/nufft-package-test.XXXXXX")"
mkdir "$PKG_TMP/bin" "$PKG_TMP/unpacked"
for tool in cargo rustc cc gcc ld as ar; do
  found="$(command -v "$tool" 2>/dev/null || true)"
  if [ -n "$found" ]; then ln -s "$found" "$PKG_TMP/bin/$tool"; fi
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" > "$PKG_TMP/bin/$tool"
  chmod +x "$PKG_TMP/bin/$tool"
done
python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "${PKG_CRATES[0]}" "$PKG_TMP/unpacked"
PKG_DIRS=("$PKG_TMP"/unpacked/ricemath-nufft-*)
PKG_STATUS=0
(cd "${PKG_DIRS[0]}" && env PATH="$PKG_TMP/bin" HOME="$HOME" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" CARGO_TARGET_DIR="$PKG_ROOT/target/package-test" CARGO_NET_OFFLINE=true cargo test --offline) > "$PKG_TMP/out.txt" 2>&1 || PKG_STATUS=$?
if [ "$PKG_STATUS" -ne 0 ]; then cat "$PKG_TMP/out.txt"; fi
PKG_SUM=0
while IFS= read -r line; do
  case "$line" in
    "test result: ok. "*" passed"*) n="${line#test result: ok. }"; PKG_SUM=$((PKG_SUM + ${n%% passed*})) ;;
  esac
done < "$PKG_TMP/out.txt"
python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$PKG_TMP"
echo "package tests passed: $PKG_SUM"
if [ "$PKG_STATUS" -ne 0 ] || [ "$PKG_SUM" -eq 0 ]; then echo "FAILED: the package tests"; exit 1; fi

step "validation report: the example makes docs/validation-report.json again"
cargo run --offline --locked $J --quiet --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "spec files: every public function has a spec"
python3 -I tools/check_specs.py
step "bibliography register (every public function shows its sources and its method)"
python3 -I tests/bibliography/test_bibliography.py
python3 -I tools/bibliography.py --check

step "third-party notices: NOTICE has the licence texts of the crates in the compiled packages"
python3 -I tools/third_party_notices.py --check
cargo test --offline --locked $J --test notice_licences

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

step "WebAssembly package, JavaScript types and Node fixtures"
cargo build --offline --locked $J --release -p ricemath-nufft-wasm --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/ricemath_nufft_wasm.wasm wasm/js/nufft.wasm
cargo build --offline --locked $J -p ricemath-nufft-wasm --bin reference
tsc -p tools/lint/tsconfig.lint.json
tsc --strict --noEmit --target es2022 --module nodenext wasm/tests/types.ts
node wasm/tests/package.mjs
node wasm/tests/fixtures.mjs
node wasm/tests/uncertainty.mjs
node wasm/tests/errors.mjs
node wasm/tests/example.mjs

step "R package: build in a copy, install, run the testthat tests"
if have Rscript && have R && Rscript -e 'quit(status = !requireNamespace("testthat", quietly = TRUE))' >/dev/null 2>&1; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  R_WORK=$(mktemp -d)
  trap 'rm -rf "$R_WORK"' EXIT
  cp -r r "$R_WORK/r"
  mkdir "$R_WORK/lib"
  RM_NUFFT_LIBDIR="$PWD/target/release" RM_NUFFT_INCLUDE="$PWD/capi/include" R CMD INSTALL --no-test-load --library="$R_WORK/lib" "$R_WORK/r"
  RM_NUFFT_FIXTURES="$PWD/tests/fixtures/values.tsv" R_LIBS="$R_WORK/lib" Rscript -e 'library(testthat); library(ricemathnufft); test_dir("r/tests/testthat", package = "ricemathnufft", load_package = "installed", stop_on_failure = TRUE)'
fi

step "Fortran binding: generated sources, fpm build, fixture replay"
command -v gfortran >/dev/null 2>&1 || { echo "FAILED: gfortran is not installed; the Fortran step cannot run"; exit 1; }
command -v fpm >/dev/null 2>&1 || { echo "FAILED: fpm is not installed; the Fortran step cannot run"; exit 1; }
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
python3 -I fortran/tools/gen_fortran.py
git diff --exit-code -- fortran/src
bash fortran/tools/fpm.sh test

step "Java binding: generated sources, javac -Werror, tests, javadoc"
command -v javac >/dev/null 2>&1 || { echo "FAILED: javac is not installed; the Java steps cannot run"; exit 1; }
command -v java >/dev/null 2>&1 || { echo "FAILED: java is not installed; the Java steps cannot run"; exit 1; }
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
python3 -I java/tools/gen_java.py --check
JAVA_OUT="$PWD/target/java"
rm -rf "$JAVA_OUT"
mkdir -p "$JAVA_OUT/classes" "$JAVA_OUT/doc"
javac --release 22 -Xlint:all,-restricted -Werror -d "$JAVA_OUT/classes" $(find java/src -name '*.java' | sort)
javadoc -Xdoclint:all -Werror -quiet -d "$JAVA_OUT/doc" -sourcepath java/src/main/java com.ricemath.nufft
for t in LoaderTest CoverageTest ErrorTest ThreadTest ReplayTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.nufft.lib="$PWD/target/release/libricemath_nufft_capi.so" -cp "$JAVA_OUT/classes" "com.ricemath.nufft.$t"
done

step "Java jar: library inside the jar, replay with no property and no library path, pom.xml"
case "$(uname -s)" in Linux) JOS=linux; JFILE=libricemath_nufft_capi.so;; Darwin) JOS=macos; JFILE=libricemath_nufft_capi.dylib;; *) echo "FAILED: unsupported system for the jar step"; exit 1;; esac
case "$(uname -m)" in x86_64|amd64) JARCH=x86_64;; aarch64|arm64) JARCH=aarch64;; *) echo "FAILED: unsupported architecture for the jar step"; exit 1;; esac
JAR_DIR="$JAVA_OUT/jar"
mkdir -p "$JAR_DIR/main/classes" "$JAR_DIR/main/native/$JOS-$JARCH" "$JAR_DIR/test"
javac --release 22 -Xlint:all,-restricted -Werror -d "$JAR_DIR/main/classes" $(find java/src/main -name '*.java' | sort)
cp "target/release/$JFILE" "$JAR_DIR/main/native/$JOS-$JARCH/$JFILE"
jar --create --file "$JAR_DIR/ricemath-nufft.jar" -C "$JAR_DIR/main/classes" . -C "$JAR_DIR/main" native
javac --release 22 -Xlint:all,-restricted -Werror -cp "$JAR_DIR/ricemath-nufft.jar" -d "$JAR_DIR/test" $(find java/src/test -name '*.java' | sort)
for t in LoaderTest CoverageTest ErrorTest ThreadTest ReplayTest; do
  env -u RICEMATH_NUFFT_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp "$JAR_DIR/ricemath-nufft.jar:$JAR_DIR/test" "com.ricemath.nufft.$t"
done
python3 -I - <<'PY'
import re
import xml.etree.ElementTree as ET
ns = "{http://maven.apache.org/POM/4.0.0}"
root = ET.parse("java/pom.xml").getroot()
def need(tag):
    node = root.find(ns + tag)
    assert node is not None and (node.text or "").strip() or node is not None and len(node), "pom.xml lacks " + tag
    return node
for tag in ("groupId", "artifactId", "version", "name", "description", "url", "licenses", "developers", "scm"):
    need(tag)
assert root.find(ns + "groupId").text == "com.ricemath"
assert root.find(ns + "artifactId").text == "ricemath-nufft"
assert len(root.find(ns + "licenses")) == 2, "pom.xml needs both licences"
cargo = re.search(r'^version = "([^"]+)"', open("Cargo.toml").read(), re.M).group(1)
assert root.find(ns + "version").text == cargo, "pom.xml version differs from Cargo.toml"
assert root.find(ns + "dependencies") is None, "pom.xml has a dependency"
print("pom.xml ok, version", cargo)
PY

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"
need() { command -v "$1" >/dev/null 2>&1 || { echo "FAILED: $1 is not installed; the Excel steps need it"; exit 1; }; }

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then need node; node excel/tools/addin.mjs functions-json --check; else echo "SKIPPED: excel/tools/addin.mjs does not exist yet"; fi

step "Excel: tsc --strict --noEmit"
need tsc
tsc -p excel/tsconfig.json --noEmit
if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
  tsc --strict --noEmit --target es2022 --module nodenext --erasableSyntaxOnly --rewriteRelativeImportExtensions \
    --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.ts
else
  echo "FAILED: @types/node is not under $JS_TOOLS/node_modules/@types"; exit 1
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
need eslint
need prettier
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || { echo "FAILED: typescript-eslint is not installed under $JS_TOOLS"; exit 1; }
RICEMATH_JS_TOOLS="$JS_TOOLS" eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
BAD_DISABLE=$(grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line [@a-z/-]+ -- .+' || true)
if [ -n "$BAD_DISABLE" ]; then echo "FAILED: eslint-disable needs a rule and ' -- <reason>':"; echo "$BAD_DISABLE"; exit 1; fi

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then need node; node excel/tools/addin.mjs check-manifest; else echo "SKIPPED: excel/manifest.xml does not exist yet"; fi

step "Excel: custom functions under Node over the wasm module"
need node
RICEMATH_NUFFT_WASM="$PWD/wasm/js/nufft.wasm" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then need tsc; node excel/tools/addin.mjs build target/excel/dist; else echo "SKIPPED: excel/tools/addin.mjs does not exist yet"; fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
PERL_PM=$(find perl -type f -name '*.pm' | sort)
need() { command -v "$1" >/dev/null 2>&1 || { echo "FAILED: $1 is not installed"; exit 1; }; }

step "Perl: perl -c and podchecker (perl/)"
need perl; need podchecker
for f in $PERL_FILES; do perl -Iperl/lib -c "$f"; done
for f in $PERL_PM; do
  out=$(podchecker -warnings -warnings "$f" 2>&1) || { echo "$out"; exit 1; }
  if printf '%s\n' "$out" | grep -E '^\*\*\* (ERROR|WARNING)' >/dev/null; then echo "$out"; exit 1; fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
need perlcritic
perlcritic --profile perl/.perlcriticrc $PERL_FILES
if grep -nE '##[[:space:]]*no critic' $PERL_FILES | grep -vE '## no critic \([A-Za-z:]+\) -- .+'; then
  echo "FAILED: a no critic line needs a named policy and a reason"; exit 1
fi

step "Perl: perltidy -st shows no change"
need perltidy
for f in $PERL_FILES; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done

step "Perl: tests under prove"
need prove
perl -MFFI::Platypus=2.00 -e1 2>/dev/null || { echo "FAILED: FFI::Platypus 2.00 is not installed"; exit 1; }
perl -MTest2::V0 -e1 2>/dev/null || { echo "FAILED: Test2::V0 is not installed"; exit 1; }
cargo build --offline --locked $J --release -p ricemath-nufft-capi
mkdir -p target/perl
if [ -f wasm/examples/fixture_results.rs ]; then
  cargo run --offline --locked $J --quiet -p ricemath-nufft-wasm --example fixture_results > target/perl/fixture_results.tsv
else
  : > target/perl/fixture_results.tsv
fi
RICEMATH_NUFFT_LIB="$PWD/target/release/libricemath_nufft_capi.so" RICEMATH_NUFFT_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
# A required tool or target is missing: the step fails and names it (gate tools are required).
xll_need() {
  command -v "$1" >/dev/null 2>&1 || { echo "FAILED: $1 is not installed (needed by the XLL steps)"; exit 1; }
}
xll_need_target() {
  rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET" || { echo "FAILED: rust target $XLL_TARGET is not installed (needed by the XLL steps)"; exit 1; }
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Werror -Icapi/include -Iexcel-xll/src"
XLL_LIB="target/$XLL_TARGET/release/libricemath_nufft_capi.a"

step "XLL: capi static library (windows-gnu)"
xll_need_target
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-nufft-capi

step "XLL: cross build with -Werror"
xll_need "$XLL_CC"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-nufft-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -n 1 || true)
[ -n "$NATIVE" ] || NATIVE="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"
# shellcheck disable=SC2086
$XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_nufft.xll
# shellcheck disable=SC2086
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe

step "XLL: clang-tidy and cppcheck"
xll_need clang-tidy; xll_need cppcheck
XLL_SYS=""
for d in $(echo | $XLL_CC -E -Wp,-v -xc - 2>&1 >/dev/null | sed -n 's/^ //p' | grep -v '/lib/gcc/'); do XLL_SYS="$XLL_SYS -isystem $d"; done
# shellcheck disable=SC2086
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 $XLL_SYS -std=c11 -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -I capi/include -I excel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c

step "XLL: UDF harness under wine"
xll_need wine
mkdir -p target/xll/wine target/xll/tmp
cargo run --offline --locked $J --quiet -p ricemath-nufft-wasm --example fixture_results > target/xll/fixture_results.tsv
TMPDIR="$PWD/target/xll/tmp" XDG_RUNTIME_DIR="$PWD/target/xll/tmp" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_nufft.xll target/xll/fixture_results.tsv tests/fixtures

step "C# binding: generated sources, dotnet build with no package source, dotnet format, tests"
command -v dotnet >/dev/null 2>&1 || { echo "FAILED: dotnet is not installed; the C# steps cannot run"; exit 1; }
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
python3 -I csharp/tools/gen_csharp.py --check
dotnet restore csharp/tests/Tests.csproj --configfile csharp/nuget.config -p:ArtifactsPath="$PWD/target/csharp"
dotnet build csharp/tests/Tests.csproj -c Release --no-restore -warnaserror -p:ArtifactsPath="$PWD/target/csharp"
dotnet format csharp/tests/Tests.csproj --verify-no-changes --no-restore
dotnet format csharp/src/RiceMath.Nufft.csproj --verify-no-changes --no-restore
RICEMATH_NUFFT_LIB="$PWD/target/release/libricemath_nufft_capi.so" dotnet target/csharp/bin/Tests/release/RiceMath.Nufft.Tests.dll

step "C# package: dotnet pack, version check, replay from the local package"
cs_version=$(sed -n '0,/^version = "\([^"]*\)"/s//\1/p' Cargo.toml)
cs_project_version=$(sed -n 's/.*<Version>\([^<]*\)<\/Version>.*/\1/p' csharp/src/RiceMath.Nufft.csproj)
[ -n "$cs_version" ] && [ "$cs_version" = "$cs_project_version" ] || { echo "FAILED: csproj Version '$cs_project_version' is not the Cargo.toml version '$cs_version'"; exit 1; }
case "$(uname -m)" in aarch64 | arm64) cs_rid=linux-arm64 ;; *) cs_rid=linux-x64 ;; esac
rm -rf target/nuget-stage target/nupkg target/csharp-package
mkdir -p "target/nuget-stage/runtimes/$cs_rid/native" target/nupkg
cp target/release/libricemath_nufft_capi.so "target/nuget-stage/runtimes/$cs_rid/native/"
dotnet pack csharp/src/RiceMath.Nufft.csproj -c Release -p:NativeRoot="$PWD/target/nuget-stage" -p:ArtifactsPath="$PWD/target/csharp-package" -o target/nupkg --configfile csharp/nuget.config
test -f "target/nupkg/RiceMath.Nufft.$cs_version.nupkg" || { echo "FAILED: package version is not $cs_version"; exit 1; }
python3 -I - "target/nupkg/RiceMath.Nufft.$cs_version.nupkg" "$cs_version" "$cs_rid" <<'PY'
import re, sys, zipfile
z = zipfile.ZipFile(sys.argv[1])
names = z.namelist()
nuspec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()
for field in ("<id>RiceMath.Nufft</id>", "<version>%s</version>" % sys.argv[2], 'type="expression">MIT OR Apache-2.0<', "<readme>README.md</readme>", "<repository ", "<projectUrl>https://ricemath.com"):
    assert field in nuspec, "nuspec lacks " + field
assert "<dependencies>" not in nuspec or "<dependency " not in nuspec, "the package has a dependency"
for n in ("README.md", "lib/net10.0/RiceMath.Nufft.xml", "runtimes/%s/native/libricemath_nufft_capi.so" % sys.argv[3]):
    assert n in names, "package lacks " + n
PY
printf '<?xml version="1.0" encoding="utf-8"?>\n<configuration><packageSources><clear /><add key="local" value="%s" /></packageSources></configuration>\n' "$PWD/target/nupkg" > target/nuget-local.config
dotnet restore csharp/tests/Tests.csproj --configfile target/nuget-local.config -p:PackageVersionToTest="$cs_version" -p:ArtifactsPath="$PWD/target/csharp-package"
dotnet build csharp/tests/Tests.csproj -c Release --no-restore -warnaserror -p:PackageVersionToTest="$cs_version" -p:ArtifactsPath="$PWD/target/csharp-package"
env -u RICEMATH_NUFFT_LIB dotnet target/csharp-package/bin/Tests/release/RiceMath.Nufft.Tests.dll

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if have mh_style; then mh_style matlab; fi
if have mh_lint; then mh_lint matlab; fi
if have mh_metric; then mh_metric --ci matlab; fi
if grep -rnE 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- .+'; then
  echo "FAILED: mh:ignore_style needs a reason after --"; exit 1
fi
if grep -rnE 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\([a-z_]+, "[^"]+", "[^"]+"\)'; then
  echo "FAILED: pragma Justify needs a reason"; exit 1
fi

step "MATLAB: MEX gateway C lint"
if have mkoctfile; then
  M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
  M_SYS="-isystem $(mkoctfile -p OCTINCLUDEDIR)"
  # shellcheck disable=SC2086
  gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla $M_INC $M_SYS -c matlab/src/mex_core.c -o /dev/null
  # shellcheck disable=SC2086
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC $M_SYS; fi
  # shellcheck disable=SC2086
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet --suppress=missingIncludeSystem $M_INC matlab/src/mex_core.c; fi
fi

step "MATLAB: mkoctfile --mex build and Octave tests"
if have octave && have mkoctfile; then
  cargo build --offline --locked $J --release -p ricemath-nufft-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -O1 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_nufft_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_nufft_mex.mex
  if [ -f wasm/examples/fixture_results.rs ]; then
    cargo run --offline --locked $J --quiet -p ricemath-nufft-wasm --example fixture_results > target/matlab/fixture_results.tsv
  else
    echo "NOTE: wasm/examples/fixture_results.rs is missing; empty results file"; : > target/matlab/fixture_results.tsv
  fi
  RICEMATH_NUFFT_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() {
  if command -v go >/dev/null 2>&1; then return 0; fi
  echo "SKIPPED: go is not installed; $1"
  return 1
}

step "Go: build, vet, standard library only (go/)"
if have_go "the Go module cannot be built"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi

step "Go: gofumpt -l and goimports -l print nothing"
if have_go "gofumpt and goimports cannot run"; then
  for tool in gofumpt goimports; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      echo "SKIPPED: $tool is not installed"
    else
      out=$("$tool" -l go)
      if [ -n "$out" ]; then echo "FAILED: $tool -l lists:"; echo "$out"; exit 1; fi
    fi
  done
fi

step "Go: staticcheck and golangci-lint"
if have_go "staticcheck and golangci-lint cannot run"; then
  if command -v staticcheck >/dev/null 2>&1; then (cd go && staticcheck ./...); else echo "SKIPPED: staticcheck is not installed"; fi
  # The default cache dir under $HOME may be unwritable on some runners: keep the cache inside target/.
  if command -v golangci-lint >/dev/null 2>&1; then (cd go && GOLANGCI_LINT_CACHE="${GOLANGCI_LINT_CACHE:-$(pwd)/../target/golangci-lint-cache}" golangci-lint run ./...); else echo "SKIPPED: golangci-lint is not installed"; fi
fi

step "Go: tests with the race detector, benchmarks once"
if have_go "the Go tests cannot run"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "the Go cross builds cannot run"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

# Ada steps. Every Ada tool is required: a missing tool fails the gate and names the tool (rule R9).
for tool in gnat gprbuild gnatformat gnatcheck gnatprove; do
  command -v "$tool" >/dev/null 2>&1 || { echo "FAILED: $tool is not installed; the Ada steps cannot run"; exit 1; }
done
ADA_GPR_PATH="${GPR_PROJECT_PATH:-}"
for d in /usr/share/gpr /usr/local/share/gpr "$HOME/.local/share/gpr"; do
  if [ -f "$d/aunit.gpr" ]; then ADA_GPR_PATH="$d${ADA_GPR_PATH:+:$ADA_GPR_PATH}"; fi
done
export GPR_PROJECT_PATH="$ADA_GPR_PATH"
command -v gprls >/dev/null 2>&1 && gprls -P ada/tests/tests.gpr >/dev/null 2>&1 || { echo "FAILED: AUnit (aunit.gpr) is not installed; the Ada steps cannot run"; exit 1; }
ADA_OBJ="$PWD/target/ada"

step "Ada: build with warnings as errors (ada/)"
gprbuild -q -P ada/ricemath_nufft.gpr -XRICEMATH_OBJ_DIR="$ADA_OBJ/lib"

step "Ada: gnatformat --check"
gnatformat --check -P ada/ricemath_nufft.gpr -XRICEMATH_OBJ_DIR="$ADA_OBJ/lib"
gnatformat --check -P ada/tests/tests.gpr -XRICEMATH_OBJ_DIR="$ADA_OBJ/tests"

step "Ada: gnatcheck rules"
# gnatcheck writes its findings to gnatcheck.out in the object folder and prints nothing with -q.
# Remove an old report first, so that only this run's findings are shown.
GNATCHECK_OUT="$ADA_OBJ/lib/gnatcheck.out"
rm -f "$GNATCHECK_OUT"
gnatcheck_status=0
gnatcheck -q -P ada/ricemath_nufft.gpr -XRICEMATH_OBJ_DIR="$ADA_OBJ/lib" -rules -from="$PWD/ada/gnatcheck.rules" || gnatcheck_status=$?
if [ "$gnatcheck_status" -ne 0 ]; then
  findings=""
  if [ -f "$GNATCHECK_OUT" ]; then
    # A finding names a source file, a line and a column: file.ads:12:5: rule text
    findings="$(grep -E '\.(ads|adb|ada):[0-9]+:[0-9]+' "$GNATCHECK_OUT" || true)"
  fi
  if [ -n "$findings" ]; then
    echo "FAILED: gnatcheck found rule violations (exit $gnatcheck_status). Findings:"
    printf '%s\n' "$findings"
  else
    echo "FAILED: gnatcheck failed (exit $gnatcheck_status) and no finding with a file, line and column was found."
    echo "Looked for the report at: $GNATCHECK_OUT"
    if [ -f "$GNATCHECK_OUT" ]; then
      echo "Report content:"
      cat "$GNATCHECK_OUT"
    else
      echo "The report file does not exist."
    fi
  fi
  exit 1
fi

step "Ada: gnatprove level 2, silver (SPARK units)"
gnatprove -P ada/ricemath_nufft.gpr -XRICEMATH_OBJ_DIR="$ADA_OBJ/lib" --level=2 --mode=silver --warnings=error -j2

step "Ada: AUnit tests (Float and Long_Float)"
gprbuild -q -P ada/tests/tests.gpr -XRICEMATH_OBJ_DIR="$ADA_OBJ/tests"
"$ADA_OBJ/tests/run_tests"
if [ -n "$(git status --porcelain -- ada)" ]; then echo "FAILED: the Ada build left a file under ada/"; git status --porcelain -- ada; exit 1; fi

step "COBOL binding: generated sources, cobc (GnuCOBOL 3 or later), coverage test, fixture replay"
command -v cobc >/dev/null 2>&1 || { echo "FAILED: cobc (GnuCOBOL 3 or later) is not installed; the COBOL step cannot run"; exit 1; }
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
python3 -I cobol/tools/gen_cobol.py
git diff --exit-code -- cobol/copy cobol/tests
bash cobol/tools/cobol.sh test

step "line and type 1 timing checks (explicit ignored tests, each command under one minute)"
timeout 60s cargo test --offline --locked $J --release --test line measure_million_points -- --ignored --nocapture
timeout 60s cargo test --offline --locked $J --release --test nufft_bench nufft1_time -- --ignored --nocapture

step "Python types: pyright --verifytypes reports 100 percent completeness of the public names"
command -v pyright >/dev/null 2>&1 || { echo "FAILED: pyright is not installed; the Python type step cannot run"; exit 1; }
PYTHONPATH="$PWD/python" pyright --verifytypes pyrmathnufft --ignoreexternal > "${TMPDIR:-/tmp}/pyrmathnufft-verifytypes.txt" 2>&1 || { cat "${TMPDIR:-/tmp}/pyrmathnufft-verifytypes.txt"; echo "FAILED: pyright --verifytypes"; exit 1; }
grep -q "Type completeness score: 100" "${TMPDIR:-/tmp}/pyrmathnufft-verifytypes.txt" || { cat "${TMPDIR:-/tmp}/pyrmathnufft-verifytypes.txt"; echo "FAILED: the type completeness is below 100 percent"; exit 1; }

step "Python: build the C library, run the tests of python/tests against target/release"
command -v python3 >/dev/null 2>&1 || { echo "FAILED: python3 is not installed; the Python step cannot run"; exit 1; }
python3 -c 'import setuptools' 2>/dev/null || { echo "FAILED: python3 setuptools is not installed; the Python step cannot run"; exit 1; }
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
PYTHONPATH="$PWD/python" RICEMATH_NUFFT_LIB="$PWD/target/release/libricemath_nufft_capi.so" python3 -m unittest discover -s python/tests -v

# The same test command as .github/workflows/wheels.yml (TEST_COMMAND default), run on the wheel built
# offline here and installed in a new virtual environment. The package then comes from the venv, not from python/.
step "Python wheel: build offline, install in a new venv, run the wheels.yml test command"
PYW="$(mktemp -d)"
cp -r python "$PYW/python"
cp NOTICE LICENSE-MIT LICENSE-APACHE "$PYW/python/"
mkdir -p "$PYW/python/pyrmathnufft/_lib"
cp target/release/libricemath_nufft_capi.so "$PYW/python/pyrmathnufft/_lib/"
python3 -m pip wheel --quiet --no-build-isolation --no-deps --no-index -w "$PYW/wheelhouse" "$PYW/python"
python3 -m venv "$PYW/venv"
"$PYW/venv/bin/python" -m pip install --quiet --no-deps --no-index "$PYW"/wheelhouse/*.whl
(cd "$PYW" && "$PYW/venv/bin/python" -c "import pyrmathnufft as p; print(p.__file__); assert '$PYW/venv' in p.__file__")
python3 -I - "$PYW"/wheelhouse/*.whl <<'PY'
import sys
import zipfile
z = zipfile.ZipFile(sys.argv[1])
for name in ("NOTICE", "LICENSE-MIT", "LICENSE-APACHE"):
    found = [n for n in z.namelist() if n.endswith("/licenses/" + name)]
    assert len(found) == 1, name + " is not in the wheel"
    assert z.read(found[0]) == open(name, "rb").read(), name + " in the wheel differs from the root file"
print("wheel licence files equal the root files")
PY
env -u RICEMATH_NUFFT_LIB PATH="$PYW/venv/bin:$PATH" python -m unittest discover -s python/tests -v
rm -rf "$PYW"

step "user pages (mark, language line, footer, release notes)"
python3 -I tools/check_pages.py --user-pages
cargo test --offline --locked $J --test user_pages

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'
