package nufft

// Float helpers. They are the Go form of the methods of the Rust trait Float
// in src/float.rs. Each wrapper computes in float64 and converts the result
// back to T.
//
// Wrappers that give the bits of libm: round, sqrt and fromF64 are exact or
// correctly rounded in float64, and so also for float32 (the float64 result is
// rounded once to float32). hypot is accurate to within one unit in the last
// place in float64; the rounding to float32 hides that unit nearly always.
//
// Wrappers that are other algorithms than libm: cos, ln, exp, sinCos and atan2
// use the Go math package. For float32 they are computed in float64 and then
// rounded, which is at least as exact as libm of float32. The results agree
// with the Rust within the tolerances of the fixtures.

import "math"

// is32 reports whether T has the precision of float32.
func is32[T Float]() bool {
	one := 1 + 0x1p-40
	return float64(T(one)) == 1
}

// epsilon is the machine epsilon of T.
func epsilon[T Float]() T {
	if is32[T]() {
		return T(0x1p-23)
	}
	return T(0x1p-52)
}

// fromF64 is the value of T nearest to v (the Rust from_f64).
func fromF64[T Float](v float64) T { return T(v) }

// isFinite reports whether v is neither infinite nor NaN.
func isFinite[T Float](v T) bool {
	f := float64(v)
	return !math.IsNaN(f) && !math.IsInf(f, 0)
}

// round is the nearest integer, a tie away from 0.
func round[T Float](v T) T { return T(math.Round(float64(v))) }

// sqrt is the square root.
func sqrt[T Float](v T) T { return T(math.Sqrt(float64(v))) }

// cos is the cosine of an angle in radians.
func cos[T Float](v T) T { return T(math.Cos(float64(v))) }

// ln is the natural logarithm.
func ln[T Float](v T) T { return T(math.Log(float64(v))) }

// exp is the exponential function.
func exp[T Float](v T) T { return T(math.Exp(float64(v))) }

// sinCos is the sine and the cosine.
func sinCos[T Float](v T) (sin, cosine T) {
	s, c := math.Sincos(float64(v))
	return T(s), T(c)
}

// atan2 is the angle of the point (x, y).
func atan2[T Float](y, x T) T { return T(math.Atan2(float64(y), float64(x))) }

// hypot is the square root of x*x + y*y.
func hypot[T Float](x, y T) T { return T(math.Hypot(float64(x), float64(y))) }
