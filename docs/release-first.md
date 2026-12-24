# First release

The owner does these steps. No workflow starts by itself. Each one starts on a tag. A manual start of a workflow only checks.

Before the first tag:

1. Run `tools/gate.sh`. The last line must be `GATE GREEN`.
2. Choose the version. Set it in `Cargo.toml`, `wasm/js/package.json` and `perl/lib/Math/RiceMath/Nufft.pm`. Add its entry to `CHANGELOG.md`.
3. The crate has `publish = false` and the npm package has `"private": true`. Remove each one in the same commit as the version, and change the matching assertion in `wasm/tests/package.mjs`.

## crates.io (tag `v<version>`)

1. On crates.io, add a trusted publisher for the crate `ricemath-nufft`: owner and repository of this repository, workflow `release.yml`, environment `crates-io`.
2. In GitHub, create the environment `crates-io`.
3. Start `release` by hand. The `check` job must pass.
4. Push the tag `v<version>`. The tag must equal `v` plus the version of `Cargo.toml`.
5. Check: `cargo search ricemath-nufft` shows the version, and `https://crates.io/crates/ricemath-nufft` and `https://docs.rs/ricemath-nufft` load.

## npm (tag `npm-v<version>`)

1. On npmjs.com, add a trusted publisher for `@ricemath/nufft`: workflow `npm.yml`, environment `npm`.
2. In GitHub, create the environment `npm`.
3. Start `npm` by hand. This is a dry run.
4. Push the tag `npm-v<version>`. The tag must equal `npm-v` plus the version of `wasm/js/package.json`.
5. Check: `npm view @ricemath/nufft version` shows the version, and `npm view @ricemath/nufft dist.attestations` shows the provenance.

## CPAN (tag `perl-v<version>`)

1. Create the GitHub environment `cpan`. CPAN has no trusted publishing. Store the PAUSE user and password as the secrets `PAUSE_USER` and `PAUSE_PASSWORD` of that environment only.
2. Start `CPAN` by hand. This builds and tests the distribution and uploads nothing.
3. Push the tag `perl-v<version>`. The tag must equal `perl-v` plus the version of `Nufft.pm`.
4. Check: `https://metacpan.org/release/Math-RiceMath-Nufft` shows the version. Then run `cpanm Math::RiceMath::Nufft` on a clean machine.

## Go (tag `go/v<version>`)

The Go module path is `ricemath.com/nufft`. It lives in the folder `go/`, so its tag has the prefix `go/`.

1. Make `https://ricemath.com/nufft?go-get=1` answer with a `go-import` meta tag that points to this repository.
2. Push the tag `go/v<version>`.
3. Check: `go list -m ricemath.com/nufft@v<version>` prints the version, and `https://pkg.go.dev/ricemath.com/nufft` shows the licence.
