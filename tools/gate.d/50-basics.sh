# Small rules of the repository, the parts list and the pkg-config file of the C library.
step "basics: files, versions, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
ruff check --config tools/lint/ruff.toml tools/check_basics.py tools/make_sbom.py tools/c_pkg_config.py

step "basics: parts list and pkg-config file of the C library"
BASICS_TMP=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-nufft-capi "$BASICS_TMP/capi.cdx.json"
python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["bomFormat"]=="CycloneDX" and d["metadata"]["component"]["name"]=="ricemath-nufft-capi"' "$BASICS_TMP/capi.cdx.json"
cargo build --offline --locked --release --manifest-path capi/Cargo.toml
mkdir -p "$BASICS_TMP/pkg/include" "$BASICS_TMP/pkg/lib"
cp capi/include/*.h "$BASICS_TMP/pkg/include/"
cp target/release/libricemath_nufft_capi.so "$BASICS_TMP/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_TMP/pkg" ricemath_nufft_capi
BASICS_PC="$BASICS_TMP/pkg/lib/pkgconfig"
BASICS_FLAGS=$(PKG_CONFIG_PATH="$BASICS_PC" pkg-config --cflags --libs ricemath_nufft_capi)
# shellcheck disable=SC2086
gcc -std=c99 -Wall -Wextra -Werror capi/tests/example.c $BASICS_FLAGS -Wl,-rpath,"$BASICS_TMP/pkg/lib" -o "$BASICS_TMP/example"
"$BASICS_TMP/example" > "$BASICS_TMP/example.out"
cmp capi/tests/example.out "$BASICS_TMP/example.out"
