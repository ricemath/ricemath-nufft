set -euo pipefail
echo "== language gate scripts fail when their tool is missing"

BIN="$PWD/target/language-gate-tools/bin"
mkdir -p "$BIN"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$BIN/$name"
done

red=0
for pair in "kotlin kotlinc" "php php" "swift swift" "vb dotnet"; do
  set -- $pair
  folder="$1"
  tool="$2"
  output="$(PATH="$BIN" bash "$folder/gate.sh" 2>&1)" || status=$?
  status="${status:-0}"
  if [ "$status" -ne 1 ] || ! printf '%s\n' "$output" | grep -Fxq "MISSING TOOL: $tool"; then
    echo "FAILED: $folder/gate.sh did not fail with MISSING TOOL: $tool" >&2
    printf '%s\n' "$output" >&2
    red=1
  fi
  unset status
done

if grep -nE 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
  echo "FAILED: a language gate still has a skipped check" >&2
  red=1
fi
if [ "$red" -ne 0 ]; then
  exit 1
fi
echo "Language gate missing-tool checks: passed"
