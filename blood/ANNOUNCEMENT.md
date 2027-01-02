Status: draft for the owner. Not posted.

Before a post, the owner checks:
- the repository is public;
- the tag or commit of the install line exists;
- the rules of the venue were read again on the day of the post;
- the Blood version of the text is still the tested one.

## Venues

This run is offline, so no web page was read.

### Blood package guide (`blood guide packages`)

- **Name:** Blood compiler package guide (`blood guide packages`)
- **Link:** local CLI (`blood guide packages` in `blood 0.0.25`)
- **What it is:** Built-in documentation for Blood packages and `blood pkg`.
- **Who may post:** Not a posting venue. It states that Blood has no central package registry and packages are shared via Git repositories.
- **Posting rules:** None (documentation only).
- **Account necessary:** No.
- **Form:** N/A.
- **Date read:** 2027-01-02.

### Blood project on GitHub

- **Name:** Blood project (`anomalyco/blood`)
- **Link:** https://github.com/anomalyco/blood (named in `blood guide packages` as `https://github.com/anomalyco/blood.git`)
- **What it is:** The Blood compiler and standard library repository (README, contribution rules, discussions, package list, and any chat or forum links).
- **Who may post:** not read in this run
- **Posting rules:** not read in this run
- **Account necessary:** not read in this run
- **Form:** not read in this run
- **Date read:** not read in this run

## Announcement texts

### Short text

ricemath_nufft 0.1.0: native Blood NUFFT (2D/3D types 1-2, type 3, direct sum, uncertainty) with caps: [] and no C code. Bit-identical to Rust in repo tests on Blood 0.0.25 (pre-alpha). MIT OR Apache-2.0. https://github.com/ricemath/ricemath-nufft

### One-paragraph text

`ricemath_nufft` (version 0.1.0) is a young, native Blood package for non-uniform fast Fourier transforms (2D and 3D types 1 and 2, type 3, direct sum, and uncertainty propagation) in `f64` and `f32` to a chosen accuracy. It has `caps: []` and no C code. In the repository tests on Blood 0.0.25 (pre-alpha), all 30 ported computing functions match the Rust library bit for bit; 1D transforms (`nufft1`, `nufft2`, `nudft2_direct`, `polar`, `Plan1` methods, batch functions, `atan2`/`atan2f`, and `_ratio`/`_i64`/`_propagate` forms) are not in this language. Add it with `blood pkg add github:ricemath/ricemath-nufft@TAG-OR-COMMIT --path blood/nufft` and report faults at https://github.com/ricemath/ricemath-nufft (MIT OR Apache-2.0).

### Long text

#### ricemath_nufft 0.1.0: native Blood non-uniform FFTs with uncertainty

`ricemath_nufft` is a native Blood package for non-uniform fast Fourier transforms. It computes 2D and 3D type 1 and type 2 transforms, type 3 transforms, and direct sums (`nudft1_direct`) in `f64` and `f32` to an accuracy you choose. Functions ending in `_u` also compute output variances from input value and point uncertainties.

The package is written in pure Blood with `caps: []` and no C code. In the repository tests, all 30 ported computing functions (plus `Complex`, `ComplexVariance`, `Plan1`, `Plan1_f32`, and `Error.message`) match the Rust `ricemath-nufft` library bit for bit. On Linux `x86_64` with `blood 0.0.25` (`-O3`, 3 runs each), precomputed FFT plans and cached stencils made 2D and 3D grid transforms 2.45x to 4.15x faster than the initial port.

Blood is pre-alpha, and this package is young (version 0.1.0, tested with Blood 0.0.25 only). Some functions are not in this language: `atan2` and `atan2f`, the 1D transforms (`nufft1`, `nufft2`, `nudft2_direct`, `polar`, `Plan1` methods, and batch functions), and the `_ratio`, `_i64`, and `_propagate` number forms.

Add the package with:

```sh
blood pkg add github:ricemath/ricemath-nufft@TAG-OR-COMMIT --path blood/nufft
```

Licensed under `MIT OR Apache-2.0`. Report faults at https://github.com/ricemath/ricemath-nufft.

## Proof of statements

- Package name `ricemath_nufft`, version `0.1.0`, `caps: []`: `blood/nufft/package.blood`
- Licence `MIT OR Apache-2.0`, repository URL `https://github.com/ricemath/ricemath-nufft`: `Cargo.toml`
- Native Blood, no C code, Blood 0.0.25, pre-alpha, `blood pkg add` command: `blood/README.md`
- 30 ported computing functions, bit-identical to Rust in repository tests (`Compared 529 lines`, 74/74 `blood test` passing), 2.45x to 4.15x speedup on 2D/3D grid transforms on Linux `x86_64` with `blood 0.0.25` `-O3` (3 runs each): `blood/PERFORMANCE.md`
- Functions not in this language (`Not in this language:`): `blood/README.md`
- No tag for Blood package (`git tag -l` shows only `py-v0.1.0`): `blood/README.md` and `git tag -l`
