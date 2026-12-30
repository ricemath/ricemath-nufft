# The examples of the page of daily work print the output that is on the page.
step "examples page: daily work"
EXAMPLES_TMP=$(mktemp -d)
cargo run --offline --locked -q --example daily_work > "$EXAMPLES_TMP/actual.txt"
python3 -I -c '
import re, sys
text = open("docs/pages/examples.md").read()
m = re.search(r"<!-- examples-output:begin -->\n```text\n(.*?)```\n<!-- examples-output:end -->", text, re.S)
assert m, "examples output block missing"
assert m.group(1) == open(sys.argv[1]).read(), "examples output differs from the example"
' "$EXAMPLES_TMP/actual.txt"
