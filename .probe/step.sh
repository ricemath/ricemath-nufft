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
printf "\nPROBE END\n"
