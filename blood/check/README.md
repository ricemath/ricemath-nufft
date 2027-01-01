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

`tools/blood_math_stage.py` copies the private Blood files into a test package in
`target/blood/math`. It changes only the namespace. The checker compiles those
private functions directly. It links no C or Rust library. The second reference
table supplies the complete input inventory. The checker rejects a missing row,
a repeated row, an unknown input and a changed output component.

`tests/math_source.mjs` checks private visibility, source notices and constants.
`tests/math_replay.mjs` checks both tables and damaged copies. The seven earlier functions and eight scalar functions are ported.
The two atan2 functions are omitted for the reason below.

## Mixed-sign NaN addition

The scalar port retains the source operations and their order.
The locked Rust result and Blood result differ for these first inputs:

| Function | Input bits, y then x | Rust bits | Blood bits |
|---|---|---|---|
| atan2 | fff8000000000000,7ff8000000000000 | 7ff8000000000000 | fff8000000000000 |
| atan2f | ffc00000,7fc00000 | 7fc00000 | ffc00000 |

Both source functions return `x + y` when an argument is NaN.
An addition helper with the same operand order did not fix the full replay.
The small program below shows the language limitation: NaN operand selection
is sensitive to the surrounding code. This reduced program preserves `x`.
The full replay preserves `y` for the inputs above. This is a bit-replay
limitation, not a claim that either NaN result violates the language rules.

Save this complete source as `main.blood` in a separate test package:

```blood
namespace nan_probe
priv fn sum64(y: f64, x: f64) -> f64 { x + y }
priv fn sum32(y: f32, x: f32) -> f32 { x + y }
pub fn main() -> u8 needs { std.sys.Stdio } fails { std.sys.IoError } {
    let a = sum64(std.f64.from_bits(0xfff8000000000000u64), std.f64.from_bits(0x7ff8000000000000u64))
    let b = sum32(std.f32.from_bits(0xffc00000u32), std.f32.from_bits(0x7fc00000u32))
    std.sys.Stdio.write_out("${a.to_bits()}\n${b.to_bits()}\n")?
    0
}
```

The complete `package.blood` is:

```blood
Package { name: "nan_probe", entry: "nan_probe.main", caps: [.Stdio] }
```

Run these commands from that package:

```sh
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood --version
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood build nan_probe.main -o probe
nice -n 10 ./probe
```

The version is `blood 0.0.25 (store vintage #e480e909)`.
The system is Ubuntu 24.04.5 LTS on x86_64.
The reduced build reports `ok: built nan_probe.main -> probe`.
Its full standard output is:

```text
9221120237041090560
2143289344
```

These are the positive NaN bits in the Rust column.
The full replay instead reports:

```text
DIFFERENCE atan2 input=fff8000000000000,7ff8000000000000 expected=7ff8000000000000 actual=fff8000000000000
DIFFERENCE atan2f input=ffc00000,7fc00000 expected=7fc00000 actual=ffc00000
```

The workaround is to omit both functions. No other scalar function depends
on them. Both modules retain the source notices and the first differing row.
The tests require these omission records and forbid function bodies there.
No false implementation, changed operand order or tolerance is used.
A useful language enhancement would specify stable NaN operand propagation.
Both f32 and f64 were tried, with direct addition and an addition helper.
No compiler fault is asserted, so this adds no COMPILER-BUGS.md section.

The reference still covers all earlier functions. Each scalar function that
is ported has more than 2000 inputs. The fixed sequence covers all exponent
ranges, the primary intervals and the exponential overflow and underflow ranges.
The f32 atan source has a downward step at its large-input cutoff. Its threshold
test checks odd symmetry; exact replay checks the source bits at that cutoff.

## Uncertainty dependencies

`uncertainty.blood` preserves `ComplexVariance` and `Polar` fields in both
precisions. The two zero methods map the Rust `ComplexVariance::ZERO` constants
to native Blood calls, as the complex zero methods do. Each has three replay
rows. The adjacent tests check positive zero and field storage, including signed
zero, subnormal values, infinity and NaN payloads. These types do not validate
fields. They have no Rust default implementation or fallible constructor.

`polar` and `polar_f32` are not ported. They require `atan2` and `atan2f`, which
the earlier math task omitted for the mixed-sign NaN addition limitation above.
The omission records are at the head of `uncertainty.blood`. There is no replay
limit and no replacement function. No uncertainty calculation is ported, so its
fixture inputs and error cases do not add table rows. Run the source coverage
check separately:

```sh
node blood/check/tests/uncertainty_source.mjs
```

`float.rs` contains the sealed numeric trait and two implementations. It needs
no Blood module. No unused numeric helper is ported.

FFT is deferred under the module order rule. It requires `nudft::Sign`.
Porting the whole `nudft` module also requires `line::finite_out` and
`line::finite_variance`. The whole line module depends on FFT and the nudft
input types. Bringing that module group forward with both precisions, unit tests
and replay cases exceeds this child's size and shared line budget. No private
copy of `Sign` or the line helpers is added. The later module task must resolve
this group before porting FFT. There is no `fft.blood` omission placeholder.

## First line declarations

The first three public declarations in `src/line.rs` are
`nufft_scratch_len`, `nufft1` and `nufft2`. Generated forms are not counted.
No function from this group is ported in this child.

The module-order rule defers the whole line module. It requires
`nudft::Sign` and `nudft::InputStdDev`. FFT also requires `nudft::Sign`.
The nudft module calls `line::finite_out` and `line::finite_variance`.
These dependencies form a module group. No private type or helper copy is used.

The line module also requires `atan2` through `angle` for large positions.
The earlier math task omitted `atan2` and `atan2f` for the mixed-sign NaN
addition differences recorded above. The task forbids a function that needs
an omitted math function. Thus this child cannot bring the module group
forward, even though `nufft_scratch_len` alone needs no elementary math.

The module-order rule requires no Blood file for a deferred module.
There is no `line.blood`, `fft.blood` or `nudft.blood` placeholder.
There are no line unit tests or new table rows to replay.
The existing uncertainty and math replay remain required.
The replay tests reject table rows for each of the six deferred line names.

NUFFT-BLOOD-4-MODULES-FROM-NUDFT must resolve the module group when its
prerequisites are present. Line waits for the two nudft types and the omitted
`atan2` dependency. FFT waits for `nudft::Sign`.
This record does not authorize a replacement math result or a weaker check.
No new compiler fault was found. The existing NaN reproducer above applies.

Run the dependency check from the repository root:

```sh
node blood/check/tests/line_first_source.mjs
```

The Rust functions are generic over f32 and f64. The generated file adds
ratio wrappers, with no generated f32 twins for this group.
The check identifies the original declarations and generated ratio wrappers.
It checks the recorded missing math and cross-module dependency edges.
It also rejects placeholder modules and copied input types.
It does not claim to prove transform results for functions that are absent.
