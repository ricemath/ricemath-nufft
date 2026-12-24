# Worker notes: NUFFT-C-ARCHIVES-WINDOWS-AARCH64

- Plan: add aarch64-pc-windows-msvc (windows-11-arm, vsarch arm64) to the build matrix and the publish target list in .github/workflows/c-release.yml; x64 for the existing Windows target.
- Publish count check goes from 5 to 6 archives (needed for the new target).
- Extend tests/c_release.rs to check six targets in matrix and publish job, and the arm64 setting; keep existing checks.
- Add Windows aarch64 row to docs/c-api.md and a CHANGELOG.md line; run tools/gate.sh.
