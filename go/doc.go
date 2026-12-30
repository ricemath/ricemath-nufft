// Package nufft computes Fourier sums at points that are not evenly spaced.
// A normal FFT needs equal steps between the points. This package does not.
// You choose the error that you accept, and each call gives a result inside
// that error. It has one, two and three dimensional transforms, direct sums,
// plans that reuse the points, and uncertainty propagation. It uses the Go
// standard library only and has float32 and float64 forms of each function.
//
// Example: the polar form of a complex value with its uncertainties.
//
//	value := nufft.NewComplex(3.0, 4.0)
//	variance := nufft.ComplexVariance[float64]{Re: 0.01, Im: 0.04, Covariance: 0}
//	polar, err := nufft.NewPolar(value, variance)
//	if err != nil {
//		return err
//	}
//	fmt.Println(polar.Amplitude, polar.Phase)
//
// The list of functions, with a complete program for each, is on the Go page
// in docs/go.md of the repository. The package README.md in go/ lists the
// calls and the error types.
package nufft
