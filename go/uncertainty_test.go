package nufft

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func polarRun[T Float](t *testing.T) func(r row) ([]T, error) {
	return func(r row) ([]T, error) {
		v := reals[T](t, strings.Join(r.Args, ","))
		p, err := NewPolar(NewComplex(v[0], v[1]), ComplexVariance[T]{Re: v[2], Im: v[3], Covariance: v[4]})
		return []T{p.Amplitude, p.AmplitudeStdDev, p.Phase, p.PhaseStdDev}, err
	}
}

func TestPolarReplaysTheFixtures(t *testing.T) {
	rep := replayFloats(t, "polar", absoluteTolerance, polarRun[float64](t))
	if rep.Rows != 12 {
		t.Fatalf("rows %d, want 12", rep.Rows)
	}
	t.Logf("polar: %d rows, %d error rows, worst %g of the limit", rep.Rows, rep.ErrorRows, rep.Worst)
}

func TestAValueThatIsZeroWithinItsUncertaintyIsAnError(t *testing.T) {
	one := ComplexVariance[float64]{Re: 1, Im: 1}
	nan := math.NaN()
	cases := []struct {
		name  string
		value Complex[float64]
		v     ComplexVariance[float64]
		input string
	}{
		{"inside", NewComplex(0.5, 0.5), one, "value"},
		{"zero", NewComplex(0.0, 0.0), ComplexVariance[float64]{}, "value"},
		{"nan value", NewComplex(nan, 0.0), one, "value"},
		{"negative", NewComplex(5.0, 0.0), ComplexVariance[float64]{Re: -1, Im: 1}, "variance"},
		{"infinite covariance", NewComplex(5.0, 0.0), ComplexVariance[float64]{Covariance: math.Inf(1)}, "variance"},
		{"nan variance", NewComplex(5.0, 0.0), ComplexVariance[float64]{Im: nan}, "variance"},
	}
	for _, c := range cases {
		_, err := NewPolar(c.value, c.v)
		var ii *InvalidInputError
		if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &ii) || ii.Name != c.input {
			t.Errorf("%s: error %v", c.name, err)
		}
	}
}

func TestPolarFloat32(t *testing.T) {
	p, err := NewPolar(NewComplex[float32](3, 4), ComplexVariance[float32]{Re: 0.01, Im: 0.01})
	if err != nil || p.Amplitude != 5 || math.Abs(float64(p.AmplitudeStdDev)-0.1) > 1e-6 {
		t.Fatalf("%v %v", p, err)
	}
	rep := replayFloats(t, "polar", func(_ row, e float64) float64 { return 1e-5 * (1 + math.Abs(e)) }, polarRun[float32](t))
	t.Logf("polar float32: worst %g", rep.Worst)
}
