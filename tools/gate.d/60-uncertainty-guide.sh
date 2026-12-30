# The example of the guide for numbers with an uncertainty prints the output that is on the page.
step "guide: numbers with an uncertainty"
GUIDE_TMP=$(mktemp -d)
cargo run --offline --locked -q --example uncertainty_guide > "$GUIDE_TMP/actual.txt"
python3 -I -c '
import re, sys
text = open("docs/guide/numbers-with-an-uncertainty.md").read()
m = re.search(r"<!-- guide-output:begin -->\n```text\n(.*?)```\n<!-- guide-output:end -->", text, re.S)
assert m, "guide output block missing"
assert m.group(1) == open(sys.argv[1]).read(), "guide output differs from the example"
' "$GUIDE_TMP/actual.txt"
