# Worker notes demand-3cc1ea4bbab945e6b36a08eb862d139e
- Plan: add aarch64-pc-windows-msvc (windows-11-arm, arm64) to c-release.yml build matrix and publish list; extend tests reading workflow; add docs/c-api.md platform line and CHANGELOG line; run tools/gate.sh.
- Fixed clippy in tests/c_release.rs: const hoisted, test split into cfg(test) helpers, assertions kept. Next: clippy + test.
