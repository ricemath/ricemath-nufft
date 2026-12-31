# Repair evidence

This record assigns no grade. The next independent check decides that.
The task blocks in followups.md are unchanged.

## Numeric checks

Single-transform fixture bounds now use `eps * scale` in line, plan, grid and target tests.
C line replay now includes both fixture and fresh rows, in both precisions.
Its results must meet that bound and equal the Rust bits.
Wasm transform and batch replays use the same bound.
The wasm replay reports 648 native bit comparisons and 228 fixture cases.
Go/cgo transform replays and fresh rows also use the route bound.
SVERIF uncertainty checks now use eps of their stated variance scale.
No oracle value, fixture row or spec bound was changed.

The line property previously compared two f32 algorithms.
At the tighter bound, that comparison failed with error 0.00027914040724815804 and limit 0.0002779640843393153.
The direct reference now computes in f64 on exactly converted represented inputs.
The same property passes at the unchanged eps times strength scale.
This removes reference accumulation error; it does not enlarge the transform bound.
The independent 40-digit fixture and fresh-point checks remain in place.
The reference change is test arithmetic only.

## Errors and regression strength

Both extreme grid scratch checks now require the Overflow function field.
Python checks native short variance output in both precisions.
It requires kind length, name variance, expected 3, found 2 and reason wrong length.
C encodes Length details in separate fields. Wasm formats those fields in its reason text.
Go/cgo compare short strengths and short variance errors, including their typed details.
Their finite-input overflow probe now compares pure Go with cgo.
The Go overflow regression covers both signs, both precisions and each complex component.
Without the retained finite-result check in go/nudft.go, those maximum-strength sums return success.
The regression requires a named OverflowError and therefore rejects that result.
A temporary copy used go/nudft.go from base commit 37d4df02d0e3138be16a2ce842ae64e607337cdc.
It kept the current regression and ran only TestNudft1DirectOverflowIsNamed.
That test failed with got <nil>; the repaired package passes the same test.
The SVERIF public Go regression is enabled and passes.

Wasm owns its output allocation. Neither run nor the JavaScript call accepts an output buffer.
A caller cannot supply a short variance output there.
Python public calls also allocate output; the test uses its existing native call boundary.
No production interface was changed to expose test-only buffer controls.

## Explicit limits

Exact Go/Rust bit parity remains unproved and is contradicted by retained f64 rows.
The first line runs report 6 of 30 equal type 1 rows and 1 of 24 equal type 2 rows.
Their oracle route bounds pass. Equal f32 bits for these rows do not prove a general guarantee.
The source difference is explicit: go/float.go uses Go math; src/float.rs uses libm.
The Go contract permits only the standard library. Replacing that arithmetic needs a separate implementation and proof.
This record does not waive the open exact-bit finding or claim it repaired.

The fixture audit regenerates 128 rows and reports zero batch-named rows.
Both batch specs say fixture: none.
The retained batch_oracle_reuse test checks two vectors against each plain line oracle row.
The uncertainty matrix checks both batch forms against independent variance sums.
These checks do not create the literal values.tsv batch rows required by D7.4.
This row preserves that fixture set and records the gap.

Route X has no permitted local upstream implementation to read or run.
The provenance record states read: none for those methods.
The independent oracle and property routes are available and pass.
No upstream comparison or missing source is invented.

The full gate is prohibited during this model session.
D7.6 and D7.10 need factory execution of tools/gate.sh.
Only that execution can prove exit 0 and final line GATE GREEN.
The two line timing tests retain explicit release-only ignore reasons.
They are not ignored defect regressions.

## Focused validation commands

- `mw-test --full tests/line.rs tests/plan.rs tests/grid.rs tests/targets.rs tests/sverif.rs`: 106 passed; two release-only timing probes excluded.
- `mw-test --full --release tests/line.rs::measure_million_points -- --ignored`: 2 passed in 8.65 seconds.
- `cargo test --offline --locked --manifest-path capi/Cargo.toml --test exports`: 8 passed.
- `mw-test --full wasm/tests/fixtures.mjs wasm/tests/errors.mjs`: 2 scripts passed; no skips.
- In go/: `go test ./ -run TestNudft1Direct -count=1`: passed.
- In go/: `go test ./cgo -run 'TestFreshOracle|TestCgoAgreesWithGoOnTheLineFixtures|TestErrorTableKindNameReason' -count=1`: passed.
- In go/: `go test ./ ./cgo -count=1`: both packages passed in 7.089 and 5.522 seconds.
- In go/: `go vet ./cgo`: passed.
- With the release C library: `python3 -m unittest discover -s python/tests -p test_errors_threads.py -v`: 8 passed.
- Rust focused clippy, Rust formatting and Python test lint pass without new exceptions.
- Lint standard v1, fixture manifest, bibliography and diff whitespace checks pass.

The fixture regeneration check runs within tests/sverif.rs::fixture_oracle_contract.
The exact remaining dispositions are in followups.md.

## Retained package-test repair

The enabled Go regression previously tried to run Go from the Rust-only archive.
The archive contains neither the Go module nor its toolchain.
Before this repair, its selected test failed at the process launch with `NotFound`.
The failing test was `pure_go_direct_overflow_is_named` in the unpacked archive.

The test now checks native `nudft1_direct` overflow first.
Both signs and both complex components must give `Error::Overflow` naming the function.
It then uses the existing SVERIF source-tree marker, `tools/gate.sh`.
In the checkout, the Go public-call probe still runs and must report the same named error.
In the archive, the test reports its Rust-only contract and returns after the native checks.
There is no ignore and no fallback for a missing Go toolchain in the checkout.

`mw-test --full tests/sverif.rs` passes all 54 tests with zero ignored.
The isolated crate-package gate step exits 0.
It unpacks the archive outside the repository and restricts the executable path.
Go is absent; Python, Node and Git are unavailable.
All package integration suites pass, including 54 SVERIF tests and 33 documentation tests.
In go/, `go test ./ -run TestNudft1DirectOverflowIsNamed -count=1` also passes.
`cargo fmt --all --check` and focused SVERIF clippy pass.
Lint standard v1 passes with the existing four baseline exceptions.
The full gate remains reserved for the factory.
