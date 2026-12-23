// Package nufft is a pure Go port of the Rust crate ricemath-nufft of this
// repository. It uses the Go standard library only. The units of the crate
// are described in src/lib.rs.
package nufft

// Version is the version of the package.
const Version = "0.0.0"

// Float is the set of float types that the functions accept.
type Float interface{ ~float32 | ~float64 }
