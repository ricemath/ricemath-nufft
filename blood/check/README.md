# Reference replay

The Rust example computes each result. It reads no file and stores no reference result.
The Blood check reads its table path from its sole argument.

Each row has four tab-separated columns:

1. Function name.
2. Decimal case ordinal within the function.
3. Inputs, with commas between list items. Zero constructors use `-`.
4. Result bits or error reason text.

Float inputs and outputs use lowercase hexadecimal bits. An f64 has 16 digits. An f32 has 8 digits.
Error lengths use decimal integers. Error names identify the variant in the first column.
The ordinal gives each of the three zero constructor calls its own row identity.

Both programs define the same input inventory in code. The check accepts rows in any order.
It rejects unknown keys, repeated keys, missing keys and any result mismatch.
It computes each result with the native port after it validates the input key.

Generate the transient table from the repository root:

```sh
mkdir -p target/blood
cargo run --offline --locked --quiet --example blood_table > target/blood/table.tsv
```

Copy `blood/` to a fresh `target/blood/work/` without a `.blood` store.
Run these commands in order. Blood 0.0.25 must be installed.

```sh
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood check)
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood test)
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood lint)
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood build check.main -o ../check)
target/blood/check target/blood/table.tsv
node blood/check/tests/replay.mjs
```

The Node test checks formats and function coverage. It removes, repeats and alters each row in turn.
It also checks row order, missing functions, unknown names and incorrect error reasons.
No table belongs in a commit.
