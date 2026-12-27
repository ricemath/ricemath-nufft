SVERIF definitions of done, written from the inputs only, 2026-12-26, base 07c5ea14ddb22798dae0b3c65b364e6f3db5728c

## Input limits

Inputs read: PLAN.md, AGENTS.md, PROVENANCE.md, every file of spec/, signature lines of `src/lib.rs`, `capi/include/ricemath_nufft.h`, `go/*.go`, `go/cgo/nufftcgo.go`, `wasm/js/index.d.ts`, `wasm/src/lib.rs`, `python/pyrmathnufft/_api.py`. No function body, test, fixture generator or fixture value was read.

SKIPPED: upstream source. PROVENANCE.md says no upstream code is ported and that the methods were recalled (`read: none`). No upstream copy is on the machine, and no download was tried. The upstream names come from the spec fields and PLAN.md. FINUFFT is named as documentation only. Route X (upstream) is therefore not available; SVERIF-2 uses route O (the oracle, mpmath at 40 digits) and route P (the direct sum `nudft1_direct`, `nudft2_direct`).

Scope (PLAN.md "Limits of the scope"): no GPU, no threads, no derivatives for optimisers, a private FFT, no Lomb-Scargle. PLAN.md has no list of items "not in 0.1" or "later". Every upstream function that is in neither the scope nor such a list is therefore a D1 finding to name.

Tolerance: where a statement says "the spec tolerance", it means `eps` of the call (range in each `range_note`) scaled as the fixture `scale` column states. SVERIF-2 reads the exact value from the spec and the generator output, not from the tests.

Short names: O = fresh oracle point (generator at 40 digits, a point not in `tests/fixtures/values.tsv`); P = direct-sum property; R = read of the file; C = command.

## Statements

| id | statement | input | how SVERIF-2 checks |
|---|---|---|---|
| D1.1 | The 15 files of spec/ have `status: implemented`; none has `status: planned`. | spec/*.yaml `status` | C: `grep -L 'status: implemented' spec/*.yaml` prints nothing |
| D1.2 | `src/` has no `todo!`, `unimplemented!`, `unreachable!` stub or stub error. | AGENTS.md 4.3 | C: `grep -rnE 'todo!\|unimplemented!' src capi go wasm python` prints nothing |
| D1.3 | `nudft1_direct`, `nudft1_direct_u`, `nudft2_direct` exist with the spec signature (`nudft1_direct.yaml`, `nudft2_direct.yaml`). | PLAN.md Functions `nudft`, `line`; spec signatures | R: `grep -n 'pub fn' src/nudft.rs src/line.rs` against the spec |
| D1.4 | `nufft_scratch_len`, `nufft1`, `nufft1_u`, `nufft2`, `nufft2_u` exist with the spec signature. | PLAN.md `line`; spec/nufft1.yaml, nufft2.yaml | R: signature compare |
| D1.5 | `nufft_grid_scratch_len`, `nufft1_2d`, `nufft2_2d`, `nufft1_3d`, `nufft2_3d` and the four `_u` forms exist with the spec signature. | PLAN.md `grid`; spec/nufft1_2d.yaml, nufft1_3d.yaml, nufft2_2d.yaml, nufft2_3d.yaml, nufft_grid_scratch_len.yaml | R: `grep -n 'pub fn' src/grid.rs` |
| D1.6 | `nufft3`, `nufft3_u`, `nufft3_scratch_len` exist for D = 1, 2, 3 (generic over `[T; D]`). | PLAN.md `targets`; spec/nufft3.yaml | R: signature compare; C: compile one call per D |
| D1.7 | `ModeOrder { Rising, Fft }`, `Plan1<'a, T>` with `new`, `set_points`, `execute1`, `execute2`, `execute1_u`, `execute2_u`, and `nufft1_batch`, `nufft2_batch` with `_u` forms exist. | PLAN.md `plan`; spec/plan1.yaml, nufft1_batch.yaml, nufft2_batch.yaml | R: signature compare |
| D1.8 | Types `Complex`, `ComplexVariance`, `Polar`, `InputStdDev`, `Sign`, `Error`, `Float` and function `polar` and `complex_new` are public at the crate root. | PLAN.md Functions; spec/complex_new.yaml, polar.yaml; src/lib.rs `pub use` | R: `grep -n 'pub use' src/lib.rs` |
| D1.9 | Every public function that spec/ names has an f32 and an f64 form where the spec says `types: "f32, f64"`; a call with each type compiles. | spec `types` field | C: compile a probe that calls each function for f32 and f64 |
| D1.10 | Every public name in `src/lib.rs` `pub use` is named in a spec file or in PLAN.md Functions. Any name in neither is listed as a finding. | src/lib.rs, PLAN.md, spec/ | R: set difference (candidates: `GridStdDev`, `BatchSetup`, `Memory`) |
| D1.11 | Every upstream function of the family (FINUFFT-style: type 1, 2, 3 in 1D, 2D, 3D, plan, many-vector batch) is in scope or excluded by PLAN.md. PLAN.md excludes only GPU, threads, derivatives. Upstream features that are in neither (for example type 3 batch, a many-vector type 3, spreading-only calls, kernel options) are named as findings. | PLAN.md "Limits of the scope"; PROVENANCE.md (upstream source not available) | R: list in the SVERIF-2 report |
| D1.12 | The crate has `no_std`, depends on `libm` only, and has no `unsafe` in `src/`. | PLAN.md Design; AGENTS.md 1.3, 4.3 | C: `grep -n 'dependencies' -A4 Cargo.toml`; `grep -rn unsafe src` |
| D1.13 | Each public function of D1.3 to D1.8 has a bibliography entry. | AGENTS.md 1.7 | C: `python3 -I tools/bibliography.py --check` |
| D2.1 | `nufft1` agrees with the direct sum of its spec formula at 20 new random points (n from 1 to 200, modes from 1 to 64), within the spec tolerance. | spec/nufft1.yaml formula; route O and P | O: new points; compare with `nudft1_direct` |
| D2.2 | `nufft2` agrees with `nudft2_direct` at 20 new points within the spec tolerance. | spec/nufft2.yaml formula | O and P |
| D2.3 | `nufft1_2d`, `nufft2_2d`, `nufft1_3d`, `nufft2_3d` agree with the sum of their spec formula at 10 new points each (shapes with odd and even axes). | spec/nufft1_2d.yaml, nufft1_3d.yaml, nufft2_2d.yaml, nufft2_3d.yaml | O |
| D2.4 | `nufft3` for D = 1, 2, 3 agrees with the direct sum of its spec formula at 10 new points each, with coordinates not reduced modulo 2 pi. | spec/nufft3.yaml | O |
| D2.5 | The tolerance holds for each `eps` in {1e-1, 1e-3, 1e-6, 1e-9, 1e-12} for f64 and {1e-1, 1e-3, 1e-5} for f32; the measured relative error (scaled as in the fixture `scale`) is not above `eps`. | spec range_note; PLAN.md title ("to an error that you choose") | C and O: error against `eps` table |
| D2.6 | `nufft1_batch` and `nufft2_batch` give for each vector the same result as one `nufft1` or `nufft2` call, within the spec tolerance. | spec/nufft1_batch.yaml, nufft2_batch.yaml | P |
| D2.7 | A `Plan1` run gives the result of `nufft1`/`nufft2` within the spec tolerance, and two runs of one plan give the same bits. | spec/plan1.yaml formula | P; C: compare bits of two runs |
| D2.8 | `_u` forms: the value part has the same bits as the plain function. | PLAN.md Uncertainty | C: bit compare for each of the 14 `_u` functions |
| D2.9 | `_u` forms: the variance of each output equals the exact sum of (A_kj std_dev_j)^2 computed by the direct sum, within the spec tolerance, for all three variances (Re, Im, covariance). | PLAN.md Uncertainty | O and P: `nudft1_direct_u` at new points |
| D2.10 | `nudft1_direct_u` agrees with an oracle sum at 40 digits at 10 new points. | spec/nudft1_direct.yaml | O |
| D2.11 | `polar` agrees with the oracle: amplitude = abs(value), phase = atan2(im, re), and the first-derivative uncertainties, at 20 new points. | spec/polar.yaml formula | O |
| D2.12 | Mode order: modes rise from -out.len()/2 for `nufft1`; `ModeOrder::Fft` gives the same values in FFT order. | spec/nufft1.yaml formula; PLAN.md `plan` | P: permutation compare |
| D2.13 | Sign: `Sign::Minus` and `Sign::Plus` give complex conjugate kernels (output for sign + equals the conjugate of the output for sign − with conjugate strengths). | spec formulas | P |
| D2.14 | `nufft_scratch_len`, `nufft_grid_scratch_len`, `nufft3_scratch_len` give a size that is enough: a call with exactly that length succeeds, and one item less gives `Error::Length` (or the spec error). | spec/nufft_grid_scratch_len.yaml, nufft1.yaml | C: probe |
| D3.1 | Each of the 12 explicit float-input functions of the line and grid modules returns `InvalidInput` for a NaN in points and for a NaN in strengths. | range_note "inputs must be finite"; PLAN.md Design | C: probe |
| D3.2 | For +inf and -inf in points, strengths, std_dev, targets: the same error as D3.1, and no panic. | PLAN.md Design "No function panics" | C: probe |
| D3.3 | `eps` edges: `eps` = 1e-12 (f64) and 1e-5 (f32) is accepted; the next value below is `InvalidInput` naming `eps`; 0.1 is accepted; the next value above is an error; NaN, inf, 0 and negative are errors. | range_note of nufft1, nufft2, nufft1_2d, nufft3 | C: boundary probe with `next_up`/`next_down` |
| D3.4 | f32 with `eps` = 1e-6 (below the f32 floor 1e-5) is an error, and f64 accepts it. | range_note | C |
| D3.5 | Points of 0, negative values, 2 pi, -2 pi, 1e6, and the largest finite value are reduced modulo 2 pi in line and grid functions and give the direct-sum result (or `InvalidInput`/`Overflow` where the spec says so), with no panic. | range_note "points are reduced modulo 2 pi" | O and P |
| D3.6 | Subnormal points and strengths give a finite result equal to the direct sum within tolerance. | AGENTS.md 4.3 | P |
| D3.7 | The largest finite strength (f64 and f32) gives either a correct result or `Overflow`, never inf or NaN in `out` with `Ok`. | PLAN.md Design "Integer results that do not fit give Error::Overflow" | C: probe |
| D3.8 | f32 with strengths near 1e20 (f64 handles them): the outcome is documented as `Overflow` or correct; no silent loss. | task text D3 "f32 overflow or loss where f64 is fine" | C: probe, compare f32 with f64 |
| D3.9 | `nufft3` coordinates: not reduced; a coordinate whose phase overflows gives an error; a grid over 2^32 cells gives an error. | spec/nufft3.yaml range_note | C: probe |
| D3.10 | Empty inputs: no points gives all-zero output for type 1 and empty output for type 2; empty `out` is `InvalidInput` for type 1 where the spec says so. | spec/nufft1.yaml, nufft2.yaml, nudft1_direct.yaml range_note | C |
| D3.11 | Counts and lengths above 2^32 − 1 give an error (tested through the scratch length functions without allocation). | range_note | C: `nufft_scratch_len(2^32, eps)` |
| D3.12 | Grid: a zero axis is an error; a shape whose product overflows is `Overflow`; shape with axis length 1 works. | spec/nufft_grid_scratch_len.yaml range_note | C |
| D3.13 | `Error::InvalidInput` is reachable from a public call (for example NaN in points). | src/error.rs variants | C |
| D3.14 | `Error::Length` is reachable from a public call (for example `out` too short, `scratch` too short). | src/error.rs | C |
| D3.15 | `Error::Overflow` is reachable from a public call (for example a size product past `usize`). | src/error.rs | C |
| D3.16 | `Error::Write` is reachable from a public call, or the finding names it as dead (it exists only for a caller writer; no writer argument is in the scope signatures). | src/error.rs; spec signatures | R and C |
| D3.17 | An error leaves `out` unchanged where that costs nothing, and the doc comment of each function says so. | PLAN.md Design | C: fill `out` with a marker, call with a bad argument |
| D3.18 | `std_dev` edges: a negative value, NaN, inf in `std_dev` give `InvalidInput` naming `std_dev`; zero is valid and gives variance 0; a `std_dev` slice of the wrong length gives `Length`. | PLAN.md Uncertainty | C |
| D3.19 | `polar` edges: value zero within its uncertainty gives an error; NaN and negative variance give an error; zero variance with a nonzero value is valid. | spec/polar.yaml range_note | C |
| D3.20 | Batch: `count` = 0 is an error; `out.len()` not equal to count times the mode count is `Length`; count = 1 equals a single call. | spec/nufft1_batch.yaml range_note | C |
| D3.21 | Plan: `execute*` before `set_points` returns an error (no panic); `set_points` with a new slice replaces the old points; a points slice longer than the `order` slice is `Length`. | spec/plan1.yaml signatures | C |
| D3.22 | Branch switches: the kernel width or grid size changes with `eps`; the crate gives a continuous error bound across each switch (test `eps` just on both sides of every switch of kernel width, and n at each power of two). | spec/nufft1.yaml formula (grid, kernel); PLAN.md names no switch | O: new points at each switch; report any switch that PLAN.md does not name |
| D3.23 | Mode count edges: `out.len()` = 1, 2, 3, odd and even, and a power of two, all give direct-sum results. | spec/nufft1.yaml formula | P |
| D4.1 | Linearity: nufft1(a x + b y) = a nufft1(x) + b nufft1(y) within the tolerance, for real and complex a, b. | spec formulas (linear transforms); PLAN.md Uncertainty | P |
| D4.2 | Parseval-type identity for a type 1 and type 2 pair: type 2 is the adjoint of type 1 with the opposite sign (⟨A x, y⟩ = ⟨x, A* y⟩ within the tolerance). | spec/nufft1.yaml, nufft2.yaml formulas | P |
| D4.3 | Shift: moving all points by d multiplies mode k by exp(sign i k d) (type 1). | spec formula | P |
| D4.4 | Real type 1 and type 2 sums are periodic in each coordinate with period 2 pi. Rounded shifted inputs include the representation error derived below. The bit-equality check requires identical reduced coordinate bits and equal other call inputs. | spec/nufft1.yaml formula and range_note; src/line.rs::angle | P: tests/sverif.rs::periodicity_gives_same_result; C: tests/sverif.rs::periodicity_preserves_output_bits |
| D4.5 | One point at 0 with strength s gives out[k] = s for every k (type 1). | spec formula | O |
| D4.6 | Conservation: mode 0 of a type 1 output equals the sum of strengths within the tolerance. | spec formula (k = 0) | P |
| D4.7 | Point-order invariance: a permutation of the points and strengths gives the same output within the tolerance. | spec formula | P |
| D4.8 | Plan determinism: two runs of one plan give identical bits; the plan runs do not depend on earlier calls. | spec/plan1.yaml | C |
| D4.9 | Platform determinism: the same inputs give the same bits on x86_64 and on a second target (or under wasm); fixtures of one platform replay on the other. | PLAN.md ("bit-identical on every platform through libm") | C: compare output hashes between Rust and wasm |
| D4.10 | Error bound is monotone: the error measured at smaller `eps` is not larger than at greater `eps`, at 5 points of `eps`. | PLAN.md title; range_note | O |
| D4.11 | Uncertainty: `std_dev` of zeros gives variance 0; doubling every `std_dev` multiplies each variance by 4. | PLAN.md Uncertainty | P |
| D4.12 | Uncertainty: the variance and covariance form a positive semi-definite 2x2 matrix for each output (`re*im >= covariance^2`). | PLAN.md Uncertainty | P |
| D4.13 | Uncertainty: the variances of the fast method match the direct sum `nudft1_direct_u` within the tolerance, and a Monte Carlo run with a fixed seed agrees in order of magnitude. | PLAN.md Uncertainty | P |
| D4.14 | `polar`: amplitude is not negative; phase is in (−pi, pi]; a scale of the value by c scales the amplitude by c and does not change the phase. | spec/polar.yaml | P |
| D4.15 | Direct sums: `nudft1_direct` for one point is exact (a single complex exponential); for f32 and f64 the difference is within the f32 round-off. | spec/nudft1_direct.yaml | O |
| D5.1 | C library (`capi/`): the header exposes 32 base functions (64 with f32 variants as `_f32`), namely `nudft1_direct`, `nudft1_direct_u`, `nudft2_direct`, `scratch_len`, `grid_scratch_len_2d/_3d`, `nufft1`, `nufft1_u`, `nufft2`, `nufft2_u`, `nufft1/2_2d/_3d` and `_u`, `nufft3_{1d,2d,3d}` and `_u`, `nufft3_scratch_len_{1d,2d,3d}`, `nufft1_batch`, `nufft2_batch` and `_u`, `polar`. Each function in D1.3 to D1.8 has one C function and one `_f32` function. | capi/include/ricemath_nufft.h | C: `grep -o 'rm_nufft_[a-z0-9_]*(' capi/include/ricemath_nufft.h \| sort -u` against the list; R: Plan1 is not in the C header (finding if the plan type has no C form) |
| D5.2 | C error mapping: the codes `RM_NUFFT_OK`=0, `INVALID_INPUT`=1, `LENGTH`=2, `OVERFLOW`=3, `NULL_POINTER`=4, `INTERNAL`=5 map from `Error::{InvalidInput, Length, Overflow}` and the C-only cases; `Error::Write` has a named mapping or a finding; the `rm_nufft_error` struct fills `kind`, `name`, `reason`, `expected`, `found`. | capi header lines 12 to 34 | C: probe in C for each code |
| D5.3 | C: a NULL pointer gives `RM_NUFFT_NULL_POINTER`, not a crash; a NULL error detail pointer is allowed. | header comment "Pass NULL when you do not need it" | C: probe |
| D5.4 | C: values of a call equal the Rust values bit for bit for f32 and f64. | D4.9 | C: compare |
| D5.5 | C replays the fixtures of `values.tsv` within the route tolerances for f32 and f64. | tests/fixtures/values.tsv; spec `validation` | C: run the C replay program of the gate, and a fresh O point through the C function |
| D5.6 | Wasm (`wasm/`): `wasm/js/index.d.ts` exposes `nudft1Direct`, `nudft2Direct`, `nufft1`, `nufft2`, `nufft12d`, `nufft22d`, `nufft13d`, `nufft23d`, `nufft3`, `nufft1Batch`, `nufft2Batch`, `polar`, `nufftScratchLen`, `nufftGridScratchLen`, `nufft3ScratchLen`, and a `Plan1` class with `setPoints`, `execute1`, `execute2`; each has `stdDev` forms for the `_u` variants. | wasm/js/index.d.ts | R: `grep -n` of the names; C: node script calls each |
| D5.7 | Wasm error mapping: `NufftError` carries the kind, name and reason of each Rust error variant; an error byte read through `error_byte` decodes to the same text as Rust. | wasm/js/index.d.ts `NufftError`; wasm/src/lib.rs `error_byte` | C: node probe for each error kind |
| D5.8 | Wasm replays the fixtures within the route tolerances for f32 and f64, and gives the same bits as Rust. | values.tsv | C: node replay and O point |
| D5.9 | Go pure (`go/`): the exported functions are `Nudft1Direct`, `Nudft1DirectU`, `Nudft2Direct`, `ScratchLen`, `GridScratchLen`, `Nufft1`, `Nufft1U`, `Nufft2`, `Nufft2U`, `Nufft12d`, `Nufft22d`, `Nufft13d`, `Nufft23d` (each with `U`), `Nufft3`, `Nufft3U`, `Nufft3ScratchLen`, `NewPlan1`, `Nufft1Batch`, `Nufft2Batch` (each with `U`), `NewPolar`, generic over a `Float` constraint. Each function of D1.3 to D1.8 has a Go function. | go/*.go (`grep -n '^func [A-Z]'`) | C: `go vet ./...` and a probe |
| D5.10 | Go pure error mapping: each Rust error variant has a Go error value or type with the same name and reason. | go/errors.go | R: `grep -n` of the error types; C: probe |
| D5.11 | Go pure replays the fixtures within the route tolerances and gives the Rust bits (the Go port has no FMA fusing). | values.tsv; AGENTS.md 4.11 (`T(x*y) + z`) | C: `go test` replay; O point |
| D5.12 | Go cgo (`go/cgo/`): `nufftcgo.go` has a function and an `F32` function for each function of D5.9 (Nudft1Direct … Nufft2BatchU, NewPolar), and the same errors as Go pure. | go/cgo/nufftcgo.go | C: compare the two name lists |
| D5.13 | Go cgo replays the fixtures within the route tolerances, and agrees with Go pure to the tolerance. | values.tsv | C |
| D5.14 | Python ctypes (`python/pyrmathnufft/`): `_api.py` has `nudft1_direct`, `nudft2_direct`, `nufft_scratch_len`, `nufft_grid_scratch_len`, `nufft3_scratch_len`, `nufft1`, `nufft2`, `nufft1_2d`, `nufft2_2d`, `nufft1_3d`, `nufft2_3d`, `nufft3`, `nufft1_batch`, `nufft2_batch`, `polar`, `Plan1`; the `std_dev` argument gives the `_u` form; `precision` 32 or 64. | python/pyrmathnufft/_api.py | R: `grep -n '^def \|^class '`; C: import probe |
| D5.15 | Python error mapping: `NufftError` (a `ValueError`) has `kind` in {invalid_input, length, null_pointer, internal}, `name`, `reason`, `expected`, `found`; `NufftOverflowError` is an `OverflowError`; each C status code maps to one Python class. | _api.py lines 20 to 40 | C: probe per status |
| D5.16 | Python ctypes replays the fixtures within the route tolerances for f32 and f64. | values.tsv | C |
| D5.17 | Each binding in D5.1 to D5.16 that is absent on the base is named "absent", not a finding. pyo3, SIMD and any other chain that is not in the tree is only listed. | task text D5 | R: `ls` of the surfaces |
| D5.18 | Where a binding is present, the same input gives the same error kind in each of C, wasm, Go pure, Go cgo and Python for NaN, bad `eps`, short `out` and overflow. | D3.13 to D3.16 | C: table of five probes by four bindings |
| D5.19 | PLAN.md still calls C, wasm, Go and Python "later" in no sentence; an outdated sentence is a doc finding only. | task text (owner plans 13, 41) | R: grep PLAN.md |
| D6.1 | Each public item of `src/lib.rs` has a doc comment with units, valid range, citation and its f32 rule. | AGENTS.md 4.2; task text D6 | C: `RUSTDOCFLAGS='-D missing_docs' cargo doc`; R: sample |
| D6.2 | Each public function has one doc example that compiles and runs. | AGENTS.md 4.2 | C: `cargo test --doc` |
| D6.3 | The f32 rule (owner decision D45) is stated by each function: published f64 coefficients are computed in f64 and rounded once; general algorithms use the caller's type. | task text D6 | R: grep each doc comment for the rule |
| D6.4 | The doc of each function states the angle unit (radians), the mode order and the sign convention. | spec formulas; polar range_note | R |
| D6.5 | The doc of each function says what is in `out` after an error. | PLAN.md Design | R |
| D6.6 | Docs name no build machine, no development branch and no absolute path. | AGENTS.md 1.4 | C: grep for `/home`, `/data`, `dev-` |
| D6.7 | Each spec `citations` entry names a locator or the file keeps `locator: missing` with `read: none`; the bibliography check passes and `docs/missing-citations.txt` has a reason for each open entry. | spec citations; AGENTS.md 1.7 | C: `python3 -I tools/bibliography.py --check`; R |
| D6.8 | Each binding README states the supported functions and the error mapping of D5. | go/README.md, wasm/js/README.md, docs/c-api.md, docs/go.md | R |
| D6.9 | Documents are in short sentences (ASD-STE100): sampled sentences in README and docs have at most 25 words. | AGENTS.md 4.6 | R: sample of 20 sentences |
| D7.1 | Fixtures in `tests/fixtures/values.tsv` come from `tools/oracle/gen_fixtures.py`: regeneration to a temporary folder gives the same bytes, and `MANIFEST` checks. | PLAN.md Fixtures; AGENTS.md 2.1 | C: run the generator to a temporary path and `cmp` |
| D7.2 | The generator does not import or call the crate. | AGENTS.md 2.3 | C: `grep -n 'ricemath\|subprocess' tools/oracle/gen_fixtures.py` |
| D7.3 | The generator sums each definition with mpmath at 40 digits. | PLAN.md Fixtures | R: `grep -n 'mp.dps'` |
| D7.4 | `values.tsv` has columns function, args, error, value, scale, and a row for each function of the scope (type1_1d, type1_1d_u, type 2, 2D, 3D, type 3, batch, polar). | PLAN.md Fixtures; spec `fixture` fields | C: `cut -f1 tests/fixtures/values.tsv \| sort -u` against the spec `fixture` fields |
| D7.5 | No test tolerance is wider than the tolerance of the spec of that function. | spec `validation`, range_note | R: grep test tolerances against spec |
| D7.6 | No test has `#[ignore]` without a reason string, and no test is skipped in the gate. | task text D7 | C: `grep -rn '#\[ignore' tests src capi`; the same for Go `t.Skip`, Python `skip` |
| D7.7 | Every `validation` entry in spec/ names a test that exists. | spec `validation` | C: for each `tests/x.rs::name` run `grep -n 'fn name' tests/x.rs` |
| D7.8 | The `fast_transforms_match_direct_sums` tests compare with the direct sum of the crate; the direct sum itself is checked against the oracle (no circular check). | spec/nufft1.yaml validation | R |
| D7.9 | Each test for an error case names the error variant and the argument name, not only `is_err()`. | task text D7 | R: sample |
| D7.10 | `tools/gate.sh` ends with `GATE GREEN` and exits 0. | task text | C: run the gate with run-local temporary and cache folders |

## D4.4: periodic inputs and rounded inputs

This is a derivation from the defining sum in `spec/nufft1.yaml`.
The mode index `k` is an integer. Thus `exp(i s k (x + m 2 pi)) = exp(i s k x)` for integer `m`.
This real identity does not assert equality after the inputs are rounded.

Let `tau = 2 pi` in real arithmetic. Let `tau_hat` be its stored value in the input type.
Let `x` be the represented original input, and let `y = fl(x + m tau_hat)`.
For the test, `m` is zero or a signed power of two. The product `m tau_hat` is exact and finite.
Write `eta = y - (x + m tau_hat)` in real arithmetic. Then

`delta = y - (x + m tau) = eta + m (tau_hat - tau)`.

Hence `|delta| <= |eta| + |m| |tau_hat - tau|`.
This compares represented inputs. Rounding a decimal input before both calls adds no extra term.
For arbitrary `m`, also include the error in the product `fl(m tau_hat)`.

The regression uses the conservative spacing bound
`d_j = E (|x_j| + 2 |m_j tau_hat|)`, where `E = T::EPSILON`.
For the normal finite values in the test, rounding a sum costs at most
`E (|x_j| + |m_j tau_hat|)`. Rounding the period costs at most `E tau_hat`.
These bounds follow from the binary spacing: a rounding error is at most half a spacing,
and `E` is the spacing above one. The full-spacing bounds also cover conversion of the f64 period to f32.
The test reads the period from `core::f64::consts::TAU`, and reads `E` through `src/float.rs`.
It uses no decimal approximation to pi and no new oracle value. For `m = 0`, `d_j = 0`.

For real `h`, integration of the derivative of `exp(i h)` gives
`|exp(i h) - 1| <= |h|`. Apply this to each term of the defining sum:

`|F_k(y) - F_k(x)| <= |k| sum_j |c_j| d_j`.

Let `S = sum_j |c_j|`. If each computed transform has error at most `eps S`,
the triangle inequality gives the per-component comparison bound

`|computed_F_k(y) - computed_F_k(x)| <= 2 eps S + |k| sum_j |c_j| d_j`.

The regression checks each call against `nudft1_direct` with `eps S` unchanged.
It checks the two calls against the bound above. It uses both signs, f32 and f64,
positive and negative shifts, a zero shift, a zero coordinate, half-period coordinates,
and odd and even mode counts. One mode also checks the zero-frequency case.
The signed shifts of one period retain the original rounded-input case.
Larger shifts make the input-error term visible, especially for f32.
The direct sum uses f64 on the exactly converted input values, also for f32 calls.
It is a numerical reference, not an exact oracle. The f64 call keeps the original `eps = 1e-10`.

For a type 2 sum, the same argument gives `sum_k |a_k| |k| d_j` at point `j`.
For a grid sum, replace `|k| d_j` by `sum_d |k_d| d_jd`.
These are consequences of the same defining exponential. The retained regression tests type 1 in one dimension.
This statement makes no periodicity claim for type 3 with arbitrary real targets.

The exact-bit guarantee has a separate sufficient condition. In the small-position branch of
`src/line.rs::angle`, reduction is `x % core::f64::consts::TAU` after conversion to f64.
The enabled bit regression uses distinct f64 inputs made from quarter and half periods,
plus zero and one period. It first checks equality of the remainder bits, including the sign of zero.
With equal reduced bits, equal strengths and equal call options, the remaining arithmetic is identical.
It then checks output bits for both signs and odd, even and single-mode outputs.
This is a sufficient condition for these calls. It is not a claim for all rounded shifts,
for f32 shifts reduced with the f64 period, or for the large-position reduction branch.
