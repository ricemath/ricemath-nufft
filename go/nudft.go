package nufft

import "math"

// Sign is the sign of the exponent of the kernel.
type Sign int

const (
	// SignMinus means that the kernel is e^(-i k x).
	SignMinus Sign = iota
	// SignPlus means that the kernel is e^(i k x).
	SignPlus
)

// String gives the name of the sign.
func (s Sign) String() string {
	switch s {
	case SignMinus:
		return "Minus"
	case SignPlus:
		return "Plus"
	}
	return "Sign(?)"
}

// InputStdDev holds the standard uncertainties of the inputs of Nudft1DirectU.
// Each list has one item for each point, or one item for all points. All errors
// are independent.
type InputStdDev[T Float] struct {
	// Strengths holds the uncertainty of the real part and of the imaginary
	// part of each strength.
	Strengths []Complex[T]
	// Points holds the uncertainty of each position, in radians. Give one
	// zero for exact positions.
	Points []T
}

// index is an index as a float. The callers check that a length fits in 32 bits.
func index[T Float](i int) T { return fromF64[T](float64(i)) }

// unit is e^(-+i k x).
func unit[T Float](k, x T, sign Sign) Complex[T] {
	sin, cosine := sinCos(T(k * x))
	if sign == SignMinus {
		return NewComplex(cosine, -sin)
	}
	return NewComplex(cosine, sin)
}

// Nudft1Direct adds up waves at scattered points by the defining sum (the Rust
// function nudft1_direct), the type 1 transform in one dimension:
// out[i] = sum over j of strengths[j] e^(-+i k points[j]) with
// k = i - len(out)/2.
//
// points are angles in radians with period 2 pi. The modes k rise. The work is
// len(points) * len(out). With no points the result is 0.
//
// It returns a *LengthError when strengths does not have the length of points,
// or when out is empty or has more than 2^32 - 1 items, and an
// *InvalidInputError when points or strengths is not finite. out is then
// unchanged. It returns an *OverflowError naming nudft1_direct when a sum is
// not finite; out is then not defined.
func Nudft1Direct[T Float](points []T, strengths []Complex[T], sign Sign, out []Complex[T]) error {
	if len(strengths) != len(points) {
		return &LengthError{Name: "strengths", Expected: len(points), Found: len(strengths)}
	}
	if len(out) == 0 || int64(len(out)) > math.MaxUint32 {
		return &LengthError{Name: "out", Expected: 1, Found: len(out)}
	}
	for _, v := range points {
		if !isFinite(v) {
			return &InvalidInputError{Name: "points", Reason: "must be finite"}
		}
	}
	for _, v := range strengths {
		if !isFinite(v.Re) || !isFinite(v.Im) {
			return &InvalidInputError{Name: "strengths", Reason: "must be finite"}
		}
	}
	middle := index[T](len(out) / 2)
	for i := range out {
		k := index[T](i) - middle
		var sum Complex[T]
		for j, x := range points {
			sum = sum.Add(strengths[j].Mul(unit(k, x, sign)))
		}
		if !isFinite(sum.Re) || !isFinite(sum.Im) {
			return &OverflowError{Function: "nudft1_direct"}
		}
		out[i] = sum
	}
	return nil
}

// Nudft1DirectU is the same sum as Nudft1Direct (the Rust function
// nudft1_direct_u) plus the variance of each output. The transform is linear in
// the strengths, so their part of variance is exact. The part of the positions
// is the first derivative: it is correct when k times the uncertainty is small
// against 1. out has the same bits as the result of Nudft1Direct.
//
// It returns the errors of Nudft1Direct, and a *LengthError or an
// *InvalidInputError that names std_dev, point_std_dev or variance when a length
// is wrong or a value is negative or not finite. The outputs are then
// unchanged.
func Nudft1DirectU[T Float](
	points []T, strengths []Complex[T], stdDev InputStdDev[T], sign Sign,
	out []Complex[T], variance []ComplexVariance[T],
) error {
	n := len(points)
	if err := checkStdDev("std_dev", stdDev.Strengths, n, func(s Complex[T]) [2]T { return [2]T{s.Re, s.Im} }); err != nil {
		return err
	}
	if err := checkStdDev("point_std_dev", stdDev.Points, n, func(s T) [2]T { return [2]T{s, s} }); err != nil {
		return err
	}
	if len(variance) != len(out) {
		return &LengthError{Name: "variance", Expected: len(out), Found: len(variance)}
	}
	if err := Nudft1Direct(points, strengths, sign, out); err != nil {
		return err
	}
	middle := index[T](len(out) / 2)
	for i := range variance {
		k := index[T](i) - middle
		var sum ComplexVariance[T]
		for j, x := range points {
			s := stdDev.Strengths[j%len(stdDev.Strengths)]
			p := stdDev.Points[j%len(stdDev.Points)]
			addVariance(&sum, k, x, p, strengths[j], s, sign)
		}
		variance[i] = sum
	}
	return nil
}

// addVariance adds the variance of one term (point x, strength c) to sum.
func addVariance[T Float](sum *ComplexVariance[T], k, x, p T, c, s Complex[T], sign Sign) {
	w := unit(k, x, sign)
	a, b := T(s.Re*s.Re), T(s.Im*s.Im)
	// The derivative with the position is i k times the term; the sign has no effect.
	term := c.Mul(w)
	d, e := -T(T(k*p)*term.Im), T(T(k*p)*term.Re)
	sum.Re = sum.Re + T(a*T(w.Re*w.Re)) + T(b*T(w.Im*w.Im)) + T(d*d)
	sum.Im = sum.Im + T(a*T(w.Im*w.Im)) + T(b*T(w.Re*w.Re)) + T(e*e)
	sum.Covariance = sum.Covariance + T(T(a-b)*T(w.Re*w.Im)) + T(d*e)
}

// checkStdDev checks a list of standard uncertainties: n values or one value
// for all.
func checkStdDev[S any, T Float](name string, values []S, n int, parts func(S) [2]T) error {
	if len(values) != n && len(values) != 1 {
		return &LengthError{Name: name, Expected: n, Found: len(values)}
	}
	for _, s := range values {
		for _, v := range parts(s) {
			if !isFinite(v) || v < 0 {
				return &InvalidInputError{Name: name, Reason: "must be finite and not negative"}
			}
		}
	}
	return nil
}
