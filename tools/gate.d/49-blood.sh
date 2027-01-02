step "Blood native workspace, fresh tests and Rust bit comparison"
have blood || exit 1
node tools/tests/blood_gate.mjs
node blood/check/tests/math_source.mjs
python3 -I tools/check_blood.py "$PWD"
python3 -I - <<'PY'
import shutil
from pathlib import Path

out = Path("target/blood")
if out.exists():
    shutil.rmtree(out)
out.mkdir(parents=True)
shutil.copytree("blood", out / "work", ignore=shutil.ignore_patterns(".blood"))
PY
cargo run --offline --locked --quiet --example blood_table > target/blood/table.tsv
blood_run() {
    (cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood "$@")
}
blood_run check
blood_run test 2>&1 | python3 -I tools/check_blood.py "$PWD" --test-output
blood_run lint
blood_run build check.main -o ../check
blood_run build example.main -o ../example
# The native executable has no compiler store or language-library path.
(ulimit -v 8388608 && nice -n 10 target/blood/check target/blood/table.tsv)
(ulimit -v 8388608 && nice -n 10 node blood/check/tests/replay.mjs)

# The separate test package compiles the same private sources in its own namespace.
# It never exports them from the library and never links another language library.
cargo run --offline --locked --quiet --example blood_table -- --math > target/blood/math.tsv
cargo run --offline --locked --quiet --example blood_table -- --math > target/blood/math-again.tsv
cmp target/blood/math.tsv target/blood/math-again.tsv
python3 -I tools/blood_math_stage.py
(cd target/blood/math && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood check)
(cd target/blood/math && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood build math_check.main -o ../math-check)
(ulimit -v 8388608 && nice -n 10 node blood/check/tests/math_replay.mjs)

# The user page: the public names of src/ and the example.
python3 -I tools/check_blood_page.py --self-test
python3 -I tools/check_blood_page.py "$PWD" names
(ulimit -v 8388608 && nice -n 10 target/blood/example > target/blood/example.txt)
python3 -I tools/check_blood_page.py "$PWD" example target/blood/example.txt
