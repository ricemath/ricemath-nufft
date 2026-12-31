package nufft

import (
	"errors"
	"math"
	"strconv"
	"testing"
)

func atoi(t *testing.T, s string) int {
	t.Helper()
	n, err := strconv.Atoi(s)
	if err != nil {
		t.Fatal(err)
	}
	return n
}

func type1Run[T Float](t *testing.T) func(r row) ([]T, error) {
	return func(r row) ([]T, error) {
		sign := SignMinus
		if r.Args[0] == "1" {
			sign = SignPlus
		}
		n := atoi(t, r.Args[1])
		out := make([]Complex[T], n)
		err := Nudft1Direct(reals[T](t, r.Args[2]), complexes[T](t, r.Args[3]), sign, out)
		got := make([]T, 0, 2*n)
		for _, v := range out {
			got = append(got, v.Re, v.Im)
		}
		return got, err
	}
}

func type1URun[T Float](t *testing.T) func(r row) ([]T, error) {
	return func(r row) ([]T, error) {
		n := atoi(t, r.Args[0])
		points, c := reals[T](t, r.Args[1]), complexes[T](t, r.Args[2])
		stdDev := InputStdDev[T]{Strengths: complexes[T](t, r.Args[3]), Points: reals[T](t, r.Args[4])}
		out, variance := make([]Complex[T], n), make([]ComplexVariance[T], n)
		err := Nudft1DirectU(points, c, stdDev, SignPlus, out, variance)
		plain := make([]Complex[T], n)
		if perr := Nudft1Direct(points, c, SignPlus, plain); err == nil && perr == nil {
			for i := range out {
				if out[i] != plain[i] {
					t.Errorf("out[%d] %v differs from the plain sum %v", i, out[i], plain[i])
				}
			}
		}
		got := make([]T, 0, 3*n)
		for _, v := range variance {
			got = append(got, v.Re, v.Im, v.Covariance)
		}
		return got, err
	}
}

func replayDirect[T Float](t *testing.T, name string) {
	t.Helper()
	tol := scaleTolerance[T](8)
	r1 := replayFloats(t, "type1_1d", tol, type1Run[T](t))
	r2 := replayFloats(t, "type1_1d_u", tol, type1URun[T](t))
	t.Logf("%s type1_1d: %d rows, %d error rows, worst %g; type1_1d_u: %d rows, worst %g",
		name, r1.Rows, r1.ErrorRows, r1.Worst, r2.Rows, r2.Worst)
}

func TestTheDirectSumsReplayTheFixtures(t *testing.T) {
	replayDirect[float64](t, "float64")
	replayDirect[float32](t, "float32")
}

func TestInputRules(t *testing.T) {
	one := []Complex[float64]{NewComplex(1.0, 0), NewComplex(1.0, 0)}
	x := []float64{0, 0.5}
	out, variance := make([]Complex[float64], 2), make([]ComplexVariance[float64], 2)
	if err := Nudft1Direct(x, one[:1], SignPlus, out); !errors.Is(err, ErrLength) {
		t.Errorf("strengths length: %v", err)
	}
	if err := Nudft1Direct(x, one, SignPlus, nil); !errors.Is(err, ErrLength) {
		t.Errorf("empty out: %v", err)
	}
	if err := Nudft1Direct([]float64{0, math.NaN()}, one, SignPlus, out); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("nan point: %v", err)
	}
	bad := []Complex[float64]{NewComplex(math.Inf(1), 0), one[1]}
	if err := Nudft1Direct(x, bad, SignPlus, out); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("infinite strength: %v", err)
	}
	cases := []struct {
		name string
		s    Complex[float64]
		p    float64
	}{{"std_dev", NewComplex(-1.0, 0), 0}, {"point_std_dev", NewComplex(0.0, 0), math.NaN()}}
	for _, c := range cases {
		sd := InputStdDev[float64]{Strengths: []Complex[float64]{c.s}, Points: []float64{c.p}}
		err := Nudft1DirectU(x, one, sd, SignPlus, out, variance)
		var ii *InvalidInputError
		if !errors.As(err, &ii) || ii.Name != c.name {
			t.Errorf("%s: %v", c.name, err)
		}
	}
	sd := InputStdDev[float64]{Strengths: make([]Complex[float64], 3), Points: []float64{0}}
	var le *LengthError
	if err := Nudft1DirectU(x, one, sd, SignPlus, out, variance); !errors.As(err, &le) || le.Name != "std_dev" {
		t.Errorf("std_dev length: %v", err)
	}
	sd.Strengths = sd.Strengths[:1]
	if err := Nudft1DirectU(x, one, sd, SignPlus, out, variance[:1]); !errors.As(err, &le) || le.Name != "variance" {
		t.Errorf("variance length: %v", err)
	}
}

func TestNudft1DirectKnownValuesAndSign(t *testing.T) {
	out := make([]Complex[float64], 3)
	one := []Complex[float64]{NewComplex(1.0, 0), NewComplex(1.0, 0)}
	if err := Nudft1Direct([]float64{0, 0.5}, one, SignPlus, out); err != nil || out[1].Re != 2 {
		t.Fatalf("%v %v", out, err)
	}
	minus := make([]Complex[float64], 3)
	if err := Nudft1Direct([]float64{0, 0.5}, one, SignMinus, minus); err != nil || minus[2].Im >= 0 || out[2].Im <= 0 {
		t.Fatalf("%v %v", minus, err)
	}
	if SignMinus.String() != "Minus" || SignPlus.String() != "Plus" || Sign(9).String() != "Sign(?)" {
		t.Error("Sign.String")
	}
	sd := InputStdDev[float64]{Strengths: []Complex[float64]{NewComplex(0.5, 0)}, Points: []float64{0}}
	variance := make([]ComplexVariance[float64], 3)
	if err := Nudft1DirectU([]float64{0, 0.5}, one, sd, SignPlus, out, variance); err != nil || variance[1].Re != 0.5 {
		t.Fatalf("%v %v", variance, err)
	}
}

func TestNudft1DirectOverflowIsNamed(t *testing.T) {
	directOverflowIsNamed(t, float64(math.MaxFloat64))
	directOverflowIsNamed(t, float32(math.MaxFloat32))
}

func directOverflowIsNamed[T Float](t *testing.T, big T) {
	t.Helper()
	for _, sign := range []Sign{SignPlus, SignMinus} {
		for _, value := range []Complex[T]{{Re: big}, {Im: big}} {
			out := make([]Complex[T], 3)
			err := Nudft1Direct([]T{0, 0}, []Complex[T]{value, value}, sign, out)
			var oe *OverflowError
			if !errors.Is(err, ErrOverflow) || !errors.As(err, &oe) || oe.Function != "nudft1_direct" {
				t.Fatalf("%T %v %v: got %v", big, sign, value, err)
			}
		}
	}
}
