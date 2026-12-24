Plan: cobol/ dir mirroring fortran/: generator tools/gen_cobol.py -> copybooks+wrappers, test replaying tests/fixtures/values.tsv, gate step, README, check_pages.
rm_nufft_polar takes structs by value: not callable from COBOL, will name in README.
- 2026-12-24T19:03:40Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-3357df7a9b8a4ddcbf759a70fe6eff91.md.
t+: smoke CALL with -fstatic-call and BY VALUE COMP-2 works. Next: cobol/tools/gen_cobol.py (copybooks + COVERAGE.cob), FIXTURES.cob, cobol.sh, gate step, README.
t+: COVERAGE.cob generated, all 716 checks green (f32 eps via double low-bits trick). Next: FIXTURES.cob replay, gate step, README, docs lines.
t+: README, gate step, example done; running full gate next.
- 2026-12-24T19:09:43Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/copy/RMNUFFT-CONST.cpy, cobol/copy/RMNUFFT-TYPES.cpy, cobol/examples/EXAMPLE.cob, cobol/examples/example.out, cobol/tests/COVERAGE.cob, cobol/tests/FIXTURES.cob, cobol/tools/cobol.sh, cobol/tools/flatten_fixtures.py, cobol/tools/gen_cobol.py, docs/worker-notes/demand-3357df7a9b8a4ddcbf759a70fe6eff91.md.
