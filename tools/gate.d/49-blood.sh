step "Blood native workspace, fresh tests and Rust bit comparison"
have blood || exit 1
node tools/tests/blood_gate.mjs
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
# The native executable has no compiler store or language-library path.
(ulimit -v 8388608 && nice -n 10 target/blood/check target/blood/table.tsv)
(ulimit -v 8388608 && nice -n 10 node blood/check/tests/replay.mjs)
