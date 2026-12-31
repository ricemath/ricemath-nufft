# Sourced by tools/gate.sh. require_tools NAME...: when a program is not on PATH, print one line
# "MISSING TOOL: name" for each missing program and return 1, so that a run names all of them at once.
require_tools() {
  local missing=0 tool
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      echo "MISSING TOOL: $tool"
      missing=1
    fi
  done
  return "$missing"
}
