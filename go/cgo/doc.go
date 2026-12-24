// Package nufftcgo is the optional cgo form of the pure Go package nufft. Its
// functions call the Rust code itself through the C library of the directory
// capi/ (header capi/include/ricemath_nufft.h), so a Go program gets the exact
// Rust results.
//
// The package needs cgo, a C compiler and the static library
// target/release/libricemath_nufft_capi.a. Build the library first with
//
//	cargo build --release -p ricemath-nufft-capi
//
// Without cgo (CGO_ENABLED=0) only this comment is built, and the package has
// no function.
//
// The package covers the float64 functions with the names and the signatures
// of package nufft, and the float32 functions with the same names and the
// suffix F32 (Nufft1F32 for the float32 form of Nufft1). It covers these
// functions: ScratchLen, Nudft1Direct, Nudft1DirectU, Nudft2Direct, Nufft1,
// Nufft2, Nufft1U, Nufft2U, NewPolar, GridScratchLen, Nufft12d, Nufft22d,
// Nufft12dU, Nufft22dU, Nufft13d, Nufft23d, Nufft13dU, Nufft23dU,
// Nufft3ScratchLen, Nufft3, Nufft3U, Nufft1Batch, Nufft2Batch, Nufft1BatchU
// and Nufft2BatchU.
//
// The C library has no object for NewPlan1, Plan1 and its methods: they stay
// in the pure Go package only. Use Nufft1Batch and Nufft2Batch instead.
//
// An error of the C library gives the error type of package nufft: a
// *nufft.InvalidInputError, a *nufft.LengthError or a *nufft.OverflowError,
// with the fields of the error record of the library. A null pointer or an
// internal error gives an error that names the status.
//
// The pure Go package is the default. Use this package only when you need
// the exact Rust results; the two agree within the tolerances of the
// fixtures.
package nufftcgo
