# Go library

The Go package `nufft` is a pure Go port of every public function of the Rust crate. It uses the Go standard library only. It has no state and does not allocate in the transforms: you give the scratch memory.

## Status

| Part | Content | State |
|---|---|---|
| 1 | Types, errors, fixture replay | done |
| 2 | Direct sums and `NewPolar` | done |
| 3 | One-dimensional transforms | done |
| 4 | Two- and three-dimensional transforms, plans and batches | done |
| 5 | Plan and targets (`Nufft3`) | done |
| 6 | This document, the checked example and the README line | done |
| 7 | cgo package over the C library | done |

## Use

- Module path: `ricemath.com/nufft`. Package name: `nufft`.
- Go 1.24 or newer. Standard library only: the module has no `require` line.
- Install the module with `go get ricemath.com/nufft@v0.1.0`. If the registry does not have this version, build it from the source. Use it from a clone. Add a `replace` line to your `go.mod`:

```
require ricemath.com/nufft v0.1.0
replace ricemath.com/nufft => ../ricemath-nufft/go
```

## API

An exported Go name does not start with the package name. The doc comment of each Go function names the Rust function. The functions take `float32` and `float64` through the type set `Float`. Angles are in radians. A scratch length is a number of `Complex` cells.

| Rust | Go |
|---|---|
| `polar` | `NewPolar` |
| `nudft1_direct` | `Nudft1Direct` |
| `nudft1_direct_u` | `Nudft1DirectU` |
| `nudft2_direct` | `Nudft2Direct` |
| `nufft_scratch_len` | `ScratchLen` |
| `nufft1` | `Nufft1` |
| `nufft1_u` | `Nufft1U` |
| `nufft2` | `Nufft2` |
| `nufft2_u` | `Nufft2U` |
| `nufft_grid_scratch_len` | `GridScratchLen` |
| `nufft1_2d` | `Nufft12d` |
| `nufft1_2d_u` | `Nufft12dU` |
| `nufft1_3d` | `Nufft13d` |
| `nufft1_3d_u` | `Nufft13dU` |
| `nufft2_2d` | `Nufft22d` |
| `nufft2_2d_u` | `Nufft22dU` |
| `nufft2_3d` | `Nufft23d` |
| `nufft2_3d_u` | `Nufft23dU` |
| `nufft1_batch` | `Nufft1Batch` |
| `nufft1_batch_u` | `Nufft1BatchU` |
| `nufft2_batch` | `Nufft2Batch` |
| `nufft2_batch_u` | `Nufft2BatchU` |
| `nufft3` | `Nufft3` |
| `nufft3_scratch_len` | `Nufft3ScratchLen` |
| `nufft3_u` | `Nufft3U` |
| `Complex` | `Complex` |
| `ComplexVariance` | `ComplexVariance` |
| `InputStdDev` | `InputStdDev` |
| `Polar` | `Polar` |
| `Sign` | `Sign` (`SignMinus`, `SignPlus`) |
| `ModeOrder` | `ModeOrder` (`ModeOrderRising`, `ModeOrderFft`) |
| `Plan1` | `Plan1` |
| `BatchSetup`, `Memory` | `BatchSetup`, `Memory` |
| `Error` | the sentinels and types in the next section |

## Errors

Each variant of the Rust `Error` has a sentinel value and an error type.

| Sentinel | Type | Text of the Rust `Display` |
|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `<name>: <reason>` |
| `ErrLength` | `*LengthError` | `<name>: length <found>, expected <expected>` |
| `ErrOverflow` | `*OverflowError` | `<function>: the value does not fit` |

Use `errors.Is(err, nufft.ErrInvalidInput)` to test the kind. Use `errors.As` to read the fields of the type. Validation errors leave output buffers unchanged. A later batch error can leave earlier vectors in the output.
The legacy `ErrWrite` and `WriteError` have no Rust counterpart and are not returned by transforms.
Arithmetic overflow can leave output values undefined.

## Results and bits

The Go functions take the steps of the Rust code. But the transcendental functions of Go's `math` are not the libm algorithms, and Go computes the `float32` ones in `float64`. So a Go result can differ from the Rust result in the last bits. A Go result is not bit-identical to the Rust result.

The Go tests hold every result within the tolerance of each fixture row. These are the same bounds as in the Rust tests.

A product that feeds a sum is written `T(x*y) + z`. The conversion stops each architecture from fusing the product into an FMA.

## Tests

The Go tests replay the fixture files of `tests/fixtures/` and port the Rust tests. The Go steps of `tools/gate.sh` are:

- `gofumpt -l` and `goimports -l` print nothing.
- `go build ./...` and `go vet ./...`.
- `staticcheck ./...` and `golangci-lint run ./...` with `go/.golangci.yml`.
- `go test -race -count=1 ./...`.
- Cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x.

Run the examples and the document tests alone:

```
cd go && go test -race -run 'Example|Docs' -v ./...
```

## Example

The code below is part of `go/example_test.go`. The test `TestDocsGoHoldsTheExample` keeps this text equal to that file. The first part turns a value and its variance into polar form:

```go
value := nufft.NewComplex(3.0, 4.0)
variance := nufft.ComplexVariance[float64]{Re: 0.01, Im: 0.04, Covariance: 0}
polar, err := nufft.NewPolar(value, variance)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("amplitude %.10g +- %.10g\n", polar.Amplitude, polar.AmplitudeStdDev)
fmt.Printf("phase %.10g +- %.10g\n", polar.Phase, polar.PhaseStdDev)
```

The second part refuses a value that is zero within its uncertainty. It tests the error with `errors.Is` and reads it with `errors.As`:

```go
_, err := nufft.NewPolar(nufft.NewComplex(0.0, 0.0), nufft.ComplexVariance[float64]{Re: 1, Im: 1})
fmt.Println("is invalid input:", errors.Is(err, nufft.ErrInvalidInput))
var bad *nufft.InvalidInputError
if errors.As(err, &bad) {
	fmt.Printf("name %q, reason %q\n", bad.Name, bad.Reason)
}
_, err = nufft.ScratchLen(16, 2.0)
fmt.Println(err)
```

<!-- expected output of go/example_test.go -->
```text
amplitude 5 +- 0.1708800749
phase 0.927295218 +- 0.0288444102
is invalid input: true
name "value", reason "is zero within its uncertainty"
eps: must be between the precision limit and 0.1
```
