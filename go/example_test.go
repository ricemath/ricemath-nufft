package nufft_test

import (
	"errors"
	"fmt"

	nufft "github.com/ricemath/ricemath-nufft/go"
)

// ExampleNewPolar turns a complex value and its variance into polar form.
func ExampleNewPolar() {
	// docs:start
	value := nufft.NewComplex(3.0, 4.0)
	variance := nufft.ComplexVariance[float64]{Re: 0.01, Im: 0.04, Covariance: 0}
	polar, err := nufft.NewPolar(value, variance)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("amplitude %.10g +- %.10g\n", polar.Amplitude, polar.AmplitudeStdDev)
	fmt.Printf("phase %.10g +- %.10g\n", polar.Phase, polar.PhaseStdDev)
	// docs:end

	// Output:
	// amplitude 5 +- 0.1708800749
	// phase 0.927295218 +- 0.0288444102
}

// ExampleScratchLen gives the scratch size of a one-dimensional transform.
func ExampleScratchLen() {
	n, err := nufft.ScratchLen(16, 1e-6)
	fmt.Println(n, err)
	// Output:
	// 32 <nil>
}

// ExampleGridScratchLen gives the scratch size of a two-dimensional transform.
func ExampleGridScratchLen() {
	n, err := nufft.GridScratchLen([]int{8, 8}, 1e-6)
	fmt.Println(n, err)
	// Output:
	// 4160 <nil>
}

// ExampleNufft1Batch transforms two strength vectors with the same points.
func ExampleNufft1Batch() {
	points := []float64{0.5, -1.0, 2.0}
	strengths := []nufft.Complex[float64]{
		nufft.NewComplex(1.0, 0.0), nufft.NewComplex(0.5, 0.5), nufft.NewComplex(-1.0, 0.25),
		nufft.NewComplex(0.0, 1.0), nufft.NewComplex(2.0, 0.0), nufft.NewComplex(1.0, -0.5),
	}
	setup := nufft.BatchSetup[float64]{Count: 2, Sign: nufft.SignMinus, Eps: 1e-9, ModeOrder: nufft.ModeOrderRising}
	scratchLen, err := nufft.ScratchLen(4, setup.Eps)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	memory := nufft.Memory[float64]{
		Order:   make([]int, len(points)),
		Scratch: make([]nufft.Complex[float64], scratchLen),
	}
	out := make([]nufft.Complex[float64], 2*4)
	if err := nufft.Nufft1Batch(points, strengths, setup, out, memory); err != nil {
		fmt.Println("error:", err)
		return
	}
	for k, v := range out {
		fmt.Printf("out[%d] = %.9f %+.9fi\n", k, v.Re, v.Im)
	}
	// Output:
	// out[0] = 1.629721846 +0.772140443i
	// out[1] = 1.757291687 -0.684492937i
	// out[2] = 0.500000000 +0.750000000i
	// out[3] = 1.370469416 +1.016721824i
	// out[4] = -2.705809526 -1.708273233i
	// out[5] = 0.639680950 +0.312011437i
	// out[6] = 3.000000000 +0.500000000i
	// out[7] = 0.689234600 +1.859300523i
}

// Example_errors shows the error values of a refused input.
func Example_errors() {
	// docs:start
	_, err := nufft.NewPolar(nufft.NewComplex(0.0, 0.0), nufft.ComplexVariance[float64]{Re: 1, Im: 1})
	fmt.Println("is invalid input:", errors.Is(err, nufft.ErrInvalidInput))
	var bad *nufft.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("name %q, reason %q\n", bad.Name, bad.Reason)
	}
	_, err = nufft.ScratchLen(16, 2.0)
	fmt.Println(err)
	// docs:end

	// Output:
	// is invalid input: true
	// name "value", reason "is zero within its uncertainty"
	// eps: must be between the precision limit and 0.1
}
