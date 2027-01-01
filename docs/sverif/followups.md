# SVERIF follow-ups after recheck 5

Open findings: F8 (grade C) and F5 (grade B). Overall grade: C.

KEY_TAIL: SVERIF-R5-1-GO-F64-BIT-PARITY
TITLE: Nufft SVERIF: give pure Go the Rust bits for f64 fixture rows
SIZE: m
DEPENDS_ON: none
TEXT: Close D5.11. TestCgoAgreesWithGoOnTheLineFixtures shows f64 rows with equal bits: type 1 has 6 of 30, type 2 has 1 of 24. Go uses its math package and Rust uses libm. Find a standard-library-only way to get the same bits, or ask the owner to change D5.11 to the route tolerance. Do not weaken the test.
Files it may change: go/float.go, go/nudft.go, go/cgo/nufftcgo_test.go, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the line fixtures in f64, when pure Go and cgo run, then every row has equal bits (go/cgo/nufftcgo_test.go::TestCgoAgreesWithGoOnTheLineFixtures).

KEY_TAIL: SVERIF-R5-2-BATCH-FIXTURE-ROWS
TITLE: Nufft SVERIF: add batch rows to values.tsv through the generator
SIZE: m
DEPENDS_ON: none
TEXT: Close D7.4. values.tsv has no batch-named row, and spec/nufft1_batch.yaml and spec/nufft2_batch.yaml say fixture: "none". Add batch rows through tools/oracle/gen_fixtures.py only, and set the spec fixture fields. The owner must allow the spec change.
Files it may change: tools/oracle/, tests/fixtures/, spec/nufft1_batch.yaml, spec/nufft2_batch.yaml, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given values.tsv, when `cut -f1 tests/fixtures/values.tsv | sort -u` runs, then a batch row exists for each batch spec (tests/sverif.rs::fixture_oracle_contract).
