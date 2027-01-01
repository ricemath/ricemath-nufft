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

The private math replay uses the locked libm 0.2.16 sources. Run the Blood gate
step to build both reference tables and the native checker. The Rust example's
`--math` option builds an isolated Rust reference with the private source files.
It does not change the Rust library API. The table has raw input and output bits.
Each function has at least 2000 fixed-sequence inputs. It also has special values
and threshold neighbours. The large reducer gets valid positive 24-bit chunks.
Zero and nonfinite chunks are outside its source preconditions.

`tools/blood_math_stage.py` copies the seven Blood files into a test package in
`target/blood/math`. It changes only the namespace. The checker compiles those
private functions directly. It links no C or Rust library. The second reference
table supplies the complete input inventory. The checker rejects a missing row,
a repeated row, an unknown input and a changed output component.

`tests/math_source.mjs` checks private visibility, source notices and constants.
`tests/math_replay.mjs` checks both tables and damaged copies. All seven functions
are ported. No omission or compiler fault was found in this step.
