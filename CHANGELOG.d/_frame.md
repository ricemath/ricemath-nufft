# Changelog

## Unreleased

<!-- parts -->
- README.md and the crate text of `src/lib.rs` show the Cargo.toml line for a system without the standard library (`default-features = false`), say that the feature `std` is on by default and that no code in `src/` depends on it, and say that the crate has no other feature. Proof: a probe crate outside the repository with this path dependency built for `thumbv7em-none-eabihf` (`cargo build --offline --target thumbv7em-none-eabihf`) with no errors.
- Add pages for Kotlin, PHP, Swift and Visual Basic (packages in preparation), their Languages lines and a gate step for each.
- The shared C library names itself by its file name, not by the build folder, so a program that links with it still starts on another computer.
- Add the language line, footer and release notes to each user page, `tools/check_pages.py --user-pages` and a gate step for it.
- The platform workflow's Alpine job finds the `.crate` file with `set +f` (the star is expanded), and only the split of `EXTRA_ARGS` runs under `set -f`; a missing `.crate` file prints the reason and exits 1.
- The platform workflow's emulated job registers the QEMU emulators with `tonistiigi/binfmt --install all` before the tests; for s390x and powerpc64le a step fails unless the binfmt version is 8 or later.
- `tests/platform_emulator_workflow.rs` runs the Alpine find step with 0, 1 and 2 `.crate` files and checks the order of the emulator steps; the crate package leaves it out.

## 0.1.0 - 2026-12-24

- The gate and the platform workflow run `cargo test` in the unpacked crate package (no python3, node or git). `include` in `Cargo.toml` leaves out `tests/c_release.rs`, `tests/first_release_files.rs`, `tests/nuget_workflow.rs`, `tests/platform_workflows.rs` and `tests/bibliography/`; these tests still run in `tools/gate.sh` and no longer run on the platforms.
- Add `tools/check_language_functions.py` (with `--self-test`, run by `tools/gate.sh`) and `docs/language-coverage.md`: each language folder must have each function of the C header, or an exception with a reason.
- Add the COBOL binding in `cobol/` (GnuCOBOL copybooks, CALL by value, coverage test, fixture replay) and the user page `cobol/README.md`.
- `tools/gate.sh` builds the C library and runs all tests of `python/tests/` against `target/release`; a missing `python3` or `setuptools` is an error.
- Own copy of the platform test and wheel workflows (`platform-tests.yml`, `platform-wheels.yml`); `release-ci.yml` and `wheels.yml` call them with `uses: ./.github/workflows/...`, and a test checks every `uses:` line.
- Add the C# binding in `csharp/` (assembly `RiceMath.Nufft`, source-generated P/Invoke) with replay tests, a coverage test and the user page `csharp/README.md`.
- Add the Maven jar `com.ricemath:ricemath-nufft` (`java/pom.xml`) with the C library for each platform, a loader for it and the workflow `maven.yml`.
- Add the workflow `c-release.yml`: prebuilt C library archives for Linux, macOS and Windows, published only for a `v*` or `c-v*` tag.
- Add the Windows aarch64 C library archive (`aarch64-pc-windows-msvc`, built on `windows-11-arm`) to `c-release.yml` and `docs/c-api.md`.
- Add the C library `capi/` with a generated header, a C smoke test and `docs/c-api.md`.
- Add `Plan1`, `ModeOrder`, and batch transforms of types 1 and 2 with shared uncertainties.
- Add type 3 transforms in one, two and three dimensions.
- Add range-based scratch sizing and doubled-frequency uncertainty sums.

- Add type 1 and type 2 tensor transforms in two and three dimensions.
- Add independent sample and per-axis position uncertainty propagation.

- Add the one-dimensional type 1 and type 2 transforms and uncertainty propagation.
- Add a private radix-two FFT, kernel quadrature and `nudft2_direct`.

- Seed: `nudft1_direct`, `nudft1_direct_u`, `polar`, types `Complex`, `ComplexVariance`, `InputStdDev` and `Sign`, the error type, the fixtures and the gate.

- Add the Java binding in `java/` (Foreign Function and Memory API) with replay tests, a coverage test and the user page `java/README.md`.

- Add the WebAssembly crate and `@ricemath/nufft` ES module with TypeScript types.
- Bind the transforms, scratch lengths, plans, batches and polar uncertainty helper.
- Check Node fixtures, native Rust value bits, input errors and buffer release in the gate.

- `csharp/pack.sh` builds the NuGet package `RiceMath.Nufft`, checks it and replays the C# fixtures against it; the gate runs it. The workflow `nuget.yml` builds and tests the package and uploads the artifact `nuget-package`; it publishes nothing.
- Add the NuGet package `RiceMath.Nufft` with the C library for each platform, its workflow `.github/workflows/nuget.yml` and a gate step that replays the C# tests from the local package.

- Added `spec/` (one spec file for each public function), `tools/check_specs.py`, and `docs/validation-report.json` made again by `examples/validation_report.rs` in the gate.

- The gate step "Ada: gnatcheck rules" prints each finding (file, line, column and rule text) from `gnatcheck.out` when gnatcheck fails. It deletes the old report first.

## Unreleased

- Compiled packages (wheel, npm package, C archive, Go module) carry the licence texts of the crates they contain in NOTICE; libm is MIT only.
