# Worker notes demand-3cc1ea4bbab945e6b36a08eb862d139e
- Plan: add aarch64-pc-windows-msvc (windows-11-arm, arm64) to c-release.yml build matrix and publish list; extend tests reading workflow; add docs/c-api.md platform line and CHANGELOG line; run tools/gate.sh.
- Fixed clippy in tests/c_release.rs: const hoisted, test split into cfg(test) helpers, assertions kept. Next: clippy + test.
- 2026-12-24T04:37:21Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/go.md, docs/matlab.md, docs/worker-notes/demand-3cc1ea4bbab945e6b36a08eb862d139e.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c, go/cgo/doc.go, go/cgo/nufftcgo.go, go/cgo/nufftcgo_test.go, matlab/examples/example.m, matlab/pkg/DESCRIPTION.
