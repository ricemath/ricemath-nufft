package nufft

// Tests of plan.go: the Go form of tests/plan.rs.

import (
	"errors"
	"math"
	"strconv"
	"testing"
)

// planNext is the fixed generator of tests/plan.rs: a number in [-1, 1).
func planNext(state *uint64) float64 {
	*state = *state*6364136223846793005 + 1442695040888963407
	return float64(uint32(*state>>33))/1073741824.0 - 1.0
}

// planFft turns a vector in rising order into the order of an FFT.
func planFft[T Float](rising []Complex[T]) []Complex[T] {
	n := len(rising)
	out := make([]Complex[T], n)
	for i := range out {
		out[i] = rising[(i+n/2)%n]
	}
	return out
}

func planSign(text string) Sign {
	if text == "1" {
		return SignPlus
	}
	return SignMinus
}

// planReplay replays the rows of type1_1d through Plan1 in both orders.
func planReplay[T Float](t *testing.T, eps T) {
	t.Helper()
	tol := func(r row, _ float64) float64 {
		scale, err := strconv.ParseFloat(r.Scale, 64)
		if err != nil {
			return math.NaN()
		}
		return 10 * float64(eps) * scale
	}
	for _, order := range []ModeOrder{ModeOrderRising, ModeOrderFft} {
		rep := replayFloats(t, "type1_1d", tol, func(r row) ([]T, error) {
			n, _ := strconv.Atoi(r.Args[1])
			points, values := reals[T](t, r.Args[2]), complexes[T](t, r.Args[3])
			run := func(mode ModeOrder) ([]Complex[T], error) {
				scratchLen, err := ScratchLen(n, eps)
				if err != nil {
					return nil, err
				}
				plan, err := NewPlan1(n, eps, planSign(r.Args[0]), mode, make([]int, len(points)), make([]Complex[T], scratchLen))
				if err != nil {
					return nil, err
				}
				if err := plan.SetPoints(points); err != nil {
					return nil, err
				}
				out := make([]Complex[T], n)
				return out, plan.Execute1(values, out)
			}
			out, err := run(order)
			if err != nil || order == ModeOrderRising {
				return flat(out), err
			}
			rising, err := run(ModeOrderRising)
			if err != nil {
				return nil, err
			}
			sameBits(t, out, planFft(rising))
			return flat(rising), nil
		})
		t.Logf("type1_1d %v %T eps %v: %+v", order, eps, eps, rep)
	}
}

func TestModeOrderFixturesF64AndF32(t *testing.T) {
	planReplay(t, 1e-12)
	planReplay[float32](t, 1e-5)
}

func TestModeOrderString(t *testing.T) {
	cases := map[ModeOrder]string{ModeOrderRising: "Rising", ModeOrderFft: "Fft", ModeOrder(9): "ModeOrder(?)"}
	for m, want := range cases {
		if m.String() != want {
			t.Errorf("%d gives %q, expected %q", int(m), m.String(), want)
		}
	}
}

func planSetup(count int, sign Sign, order ModeOrder) BatchSetup[float64] {
	return BatchSetup[float64]{Count: count, Sign: sign, Eps: 1e-10, ModeOrder: order}
}

func planMemory(points, scratchModes int, eps float64) Memory[float64] {
	n, err := ScratchLen(scratchModes, eps)
	if err != nil {
		panic(err)
	}
	return Memory[float64]{Order: make([]int, points), Scratch: make([]Complex[float64], n)}
}

func planRun1(t *testing.T, points []float64, strengths []Complex[float64], count, n int, order ModeOrder) []Complex[float64] {
	t.Helper()
	out := make([]Complex[float64], n*count)
	must(t, Nufft1Batch(points, strengths, planSetup(count, SignMinus, order), out, planMemory(len(points), n, 1e-10)))
	return out
}

// planWave is the wave number of item i of n modes in an order.
func planWave(i, n int, order ModeOrder) float64 {
	switch {
	case order == ModeOrderRising:
		return float64(i) - float64(n/2)
	case i < n-n/2:
		return float64(i)
	}
	return float64(i) - float64(n)
}

func planCheckType1(t *testing.T, points []float64, strengths []Complex[float64], n int, order ModeOrder) {
	t.Helper()
	m, count := len(points), 3
	out := planRun1(t, points, strengths, count, n, order)
	for k := 0; k < count; k++ {
		part := strengths[k*m : (k+1)*m]
		single := planRun1(t, part[:0:0], nil, 1, n, order)
		_ = single
		single = planRun1(t, points, part, 1, n, order)
		sameBits(t, out[k*n:(k+1)*n], single)
		direct := make([]Complex[float64], n)
		must(t, Nudft1Direct(points, part, SignMinus, direct))
		if order == ModeOrderFft {
			direct = planFft(direct)
		}
		for i, a := range single {
			if math.Abs(a.Re-direct[i].Re) >= 1e-8 || math.Abs(a.Im-direct[i].Im) >= 1e-8 {
				t.Fatalf("n %d m %d %v: %v and %v", n, m, order, a, direct[i])
			}
		}
	}
}

func planCheckType2(t *testing.T, points []float64, modes []Complex[float64], n int, order ModeOrder) {
	t.Helper()
	m, count := len(points), 3
	got := make([]Complex[float64], m*count)
	must(t, Nufft2Batch(points, modes, planSetup(count, SignPlus, order), got, planMemory(m, n, 1e-10)))
	for k := 0; k < count; k++ {
		for j, x := range points {
			var sum Complex[float64]
			for i := 0; i < n; i++ {
				s, c := math.Sincos(planWave(i, n, order) * x)
				sum = sum.Add(modes[k*n+i].Mul(NewComplex(c, s)))
			}
			g := got[k*m+j]
			if math.Abs(g.Re-sum.Re) >= 1e-8 || math.Abs(g.Im-sum.Im) >= 1e-8 {
				t.Fatalf("n %d m %d %v %v %v", n, m, order, g, sum)
			}
		}
	}
}

func planComplexes(state *uint64, count int, scale float64) []Complex[float64] {
	out := make([]Complex[float64], count)
	for i := range out {
		re := planNext(state)
		out[i] = NewComplex(re*scale, planNext(state)*scale)
	}
	return out
}

func TestNufft2BatchPropertySizesBatchesAndType2(t *testing.T) {
	state := uint64(7)
	for _, n := range []int{1, 2, 3, 7, 8, 15, 16, 33} {
		for _, m := range []int{0, 1, 5, 40} {
			points := make([]float64, m)
			for i := range points {
				points[i] = planNext(&state) * 9.0
			}
			strengths := planComplexes(&state, m*3, 1)
			modes := planComplexes(&state, n*3, 1)
			for _, order := range []ModeOrder{ModeOrderRising, ModeOrderFft} {
				planCheckType1(t, points, strengths, n, order)
				planCheckType2(t, points, modes, n, order)
			}
		}
	}
}

func TestBatchSetupPlanErrorsNameTheArgument(t *testing.T) {
	order := make([]int, 2)
	scratch := make([]Complex[float64], 64)
	ok := []Complex[float64]{NewComplex(1.0, 0), NewComplex(1.0, 0)}
	_, err := NewPlan1(0, 1e-6, SignPlus, ModeOrderRising, order, scratch)
	named(t, err, "modes")
	_, err = NewPlan1(4, 2.0, SignPlus, ModeOrderRising, order, scratch)
	named(t, err, "eps")
	_, err = NewPlan1(4, 1e-6, SignPlus, ModeOrderRising, order, make([]Complex[float64], 2))
	named(t, err, "scratch")
	plan, err := NewPlan1(4, 1e-6, SignPlus, ModeOrderRising, make([]int, 1), scratch)
	must(t, err)
	named(t, plan.SetPoints([]float64{0.0, 1.0}), "order")
	named(t, plan.SetPoints([]float64{math.NaN()}), "points")
	must(t, plan.SetPoints([]float64{0.5}))
	out := make([]Complex[float64], 4)
	named(t, plan.Execute1(ok, out), "strengths")
	named(t, plan.Execute1(ok[:1], out[:3]), "out")
	named(t, plan.Execute2(ok, out), "modes")
	named(t, plan.Execute1([]Complex[float64]{NewComplex(math.Inf(1), 0)}, out), "strengths")
	for _, c := range out {
		if c != (Complex[float64]{}) {
			t.Fatalf("out changed: %v", out)
		}
	}
}

func TestNufft1BatchErrorsNameTheArgument(t *testing.T) {
	ok := []Complex[float64]{NewComplex(1.0, 0), NewComplex(1.0, 0)}
	o := make([]Complex[float64], 4)
	memory := func() Memory[float64] {
		return Memory[float64]{Order: make([]int, 1), Scratch: make([]Complex[float64], 64)}
	}
	err := Nufft1Batch([]float64{0.0}, ok[:1], planSetup(0, SignPlus, ModeOrderRising), o, memory())
	named(t, err, "count")
	var invalidInput *InvalidInputError
	if !errors.As(err, &invalidInput) || !errors.Is(err, ErrInvalidInput) {
		t.Errorf("error %v is not an *InvalidInputError", err)
	}
	err = Nufft2Batch([]float64{0.0}, ok, planSetup(2, SignPlus, ModeOrderRising), o, memory())
	named(t, err, "out")
	var length *LengthError
	if !errors.As(err, &length) || length.Expected != 2 || length.Found != 4 {
		t.Errorf("error %v is not the expected *LengthError", err)
	}
	err = Nufft1Batch([]float64{0.0}, ok[:1], planSetup(1, SignPlus, ModeOrderRising), o[:1], Memory[float64]{})
	named(t, err, "scratch")
}

func planRun1U(points []float64, c []Complex[float64], stdDev InputStdDev[float64], order ModeOrder) error {
	const n = 9
	out := make([]Complex[float64], n)
	variance := make([]ComplexVariance[float64], n)
	scratch, err := ScratchLen(2*n+1, 1e-12)
	if err != nil {
		return err
	}
	memory := Memory[float64]{Order: make([]int, len(points)), Scratch: make([]Complex[float64], scratch)}
	setup := planSetup(1, SignPlus, order)
	setup.Eps = 1e-12
	return Nufft1BatchU(points, c, stdDev, setup, out, variance, memory)
}

func TestNufft1BatchUStdDevErrorsNameStdDev(t *testing.T) {
	points := []float64{0.1, 0.7, 1.3}
	c := []Complex[float64]{NewComplex(1.0, 0.5), NewComplex(1.0, 0.5), NewComplex(1.0, 0.5)}
	one := []Complex[float64]{NewComplex(1.0, 0)}
	zero := []float64{0}
	list := []InputStdDev[float64]{
		{Strengths: []Complex[float64]{NewComplex(-1.0, 0)}, Points: zero},
		{Strengths: []Complex[float64]{NewComplex(math.NaN(), 0)}, Points: zero},
		{Strengths: []Complex[float64]{NewComplex(1.0, 0), NewComplex(1.0, 0)}, Points: zero},
		{Strengths: one, Points: []float64{0, 0}},
		{Strengths: one, Points: []float64{0.5}},
		{Strengths: one, Points: []float64{-0.5}},
		{Strengths: one, Points: []float64{math.Inf(1)}},
	}
	for i, bad := range list {
		named(t, planRun1U(points, c, bad, ModeOrderRising), "std_dev")
		o2 := make([]Complex[float64], 3)
		v2 := make([]ComplexVariance[float64], 3)
		memory := Memory[float64]{Order: make([]int, 3), Scratch: make([]Complex[float64], 256)}
		err := Nufft2BatchU(points, c, bad, planSetup(1, SignPlus, ModeOrderRising), o2, v2, memory)
		if err == nil || inputName(err) != "std_dev" {
			t.Errorf("case %d: type 2 error %v", i, err)
		}
	}
}

func TestNufft1BatchUUncertaintyAgreesWithDirectSumAndHasSameBits(t *testing.T) {
	state := uint64(11)
	const n, m, count = 9, 6, 3
	points := make([]float64, m)
	for i := range points {
		points[i] = planNext(&state) * 3.0
	}
	strengths := planComplexes(&state, m*count, 1)
	s := make([]Complex[float64], m)
	for i := range s {
		re := math.Abs(planNext(&state))
		s[i] = NewComplex(re, math.Abs(planNext(&state)))
	}
	stdDev := InputStdDev[float64]{Strengths: s, Points: []float64{0}}
	for _, order := range []ModeOrder{ModeOrderRising, ModeOrderFft} {
		out := make([]Complex[float64], n*count)
		variance := make([]ComplexVariance[float64], n)
		setup := planSetup(count, SignPlus, order)
		setup.Eps = 1e-12
		must(t, Nufft1BatchU(points, strengths, stdDev, setup, out, variance, planMemory(m, 2*n+1, 1e-12)))
		plain := make([]Complex[float64], n*count)
		must(t, Nufft1Batch(points, strengths, setup, plain, planMemory(m, n, 1e-12)))
		sameBits(t, out, plain)
		direct := make([]Complex[float64], n)
		dv := make([]ComplexVariance[float64], n)
		must(t, Nudft1DirectU(points, strengths[:m], stdDev, SignPlus, direct, dv))
		if order == ModeOrderFft {
			rotated := make([]ComplexVariance[float64], n)
			for i := range rotated {
				rotated[i] = dv[(i+n/2)%n]
			}
			dv = rotated
		}
		for i, a := range variance {
			b := dv[i]
			if math.Abs(a.Re-b.Re) >= 1e-9 || math.Abs(a.Im-b.Im) >= 1e-9 || math.Abs(a.Covariance-b.Covariance) >= 1e-9 {
				t.Errorf("%v variance %d: %v and %v", order, i, a, b)
			}
		}
	}
}

func TestNufft2BatchUUncertaintyAgreesWithDirectSumAndHasSameBits(t *testing.T) {
	state := uint64(12)
	const n, m = 9, 6
	points := make([]float64, m)
	for i := range points {
		points[i] = planNext(&state) * 3.0
	}
	modes := planComplexes(&state, n, 1)
	sm := make([]Complex[float64], n)
	for i := range sm {
		sm[i] = NewComplex(0.1, 0.2)
	}
	sd := InputStdDev[float64]{Strengths: sm, Points: []float64{0}}
	setup := planSetup(1, SignPlus, ModeOrderRising)
	setup.Eps = 1e-12
	out, variance := make([]Complex[float64], m), make([]ComplexVariance[float64], m)
	must(t, Nufft2BatchU(points, modes, sd, setup, out, variance, Memory[float64]{Order: make([]int, m), Scratch: make([]Complex[float64], 256)}))
	plain := make([]Complex[float64], m)
	must(t, Nufft2Batch(points, modes, setup, plain, Memory[float64]{Order: make([]int, m), Scratch: make([]Complex[float64], 256)}))
	sameBits(t, out, plain)
	for j, x := range points {
		var re, im, cov float64
		for i := 0; i < n; i++ {
			si, co := math.Sincos(planWave(i, n, ModeOrderRising) * x)
			re += math.Pow(co*0.1, 2) + math.Pow(si*0.2, 2)
			im += math.Pow(si*0.1, 2) + math.Pow(co*0.2, 2)
			cov += co * si * (0.01 - 0.04)
		}
		v := variance[j]
		if math.Abs(v.Re-re) >= 1e-9 || math.Abs(v.Im-im) >= 1e-9 || math.Abs(v.Covariance-cov) >= 1e-9 {
			t.Errorf("point %d: %v, expected %v %v %v", j, v, re, im, cov)
		}
	}
	fft := planSetup(1, SignPlus, ModeOrderFft)
	err := Nufft2BatchU(points, modes, sd, fft, out, variance, planMemory(m, n, 1e-10))
	named(t, err, "mode_order")
}

func TestModeOrderPositionVarianceMonteCarlo(t *testing.T) {
	points := []float64{0.3, -1.1, 2.0}
	c := []Complex[float64]{NewComplex(1.0, 0.5), NewComplex(-0.4, 0.9), NewComplex(0.7, -0.2)}
	p := []float64{0.01, 0.02, 0.015}
	const n = 5
	stdDev := InputStdDev[float64]{Strengths: []Complex[float64]{{}}, Points: p}
	scratch, err := ScratchLen(2*n+1, 1e-10)
	must(t, err)
	plan, err := NewPlan1(n, 1e-10, SignPlus, ModeOrderFft, make([]int, 3), make([]Complex[float64], scratch))
	must(t, err)
	must(t, plan.SetPoints(points))
	out, variance := make([]Complex[float64], n), make([]ComplexVariance[float64], n)
	must(t, plan.Execute1U(c, stdDev, out, variance))
	state := uint64(99)
	const trials = 20000
	sum := make([]float64, n)
	for trial := 0; trial < trials; trial++ {
		moved := make([]float64, 3)
		for j := range moved {
			total := 0.0
			for k := 0; k < 12; k++ {
				total += planNext(&state) * math.Sqrt(3)
			}
			moved[j] = points[j] + p[j]*total/math.Sqrt(12)
		}
		d := make([]Complex[float64], n)
		must(t, Nudft1Direct(moved, c, SignPlus, d))
		for i, v := range planFft(d) {
			sum[i] += math.Pow(v.Re-out[i].Re, 2) + math.Pow(v.Im-out[i].Im, 2)
		}
	}
	for i := range sum {
		expected, got := variance[i].Re+variance[i].Im, sum[i]/trials
		if math.Abs(got-expected) > 0.1*expected+1e-9 {
			t.Errorf("%d: %v against %v", i, got, expected)
		}
	}
}

func TestNufft2BatchUSharedPositionUncertaintyMustBeZero(t *testing.T) {
	points := []float64{0.1}
	sd := InputStdDev[float64]{Strengths: []Complex[float64]{{}}, Points: []float64{0.2}}
	err := Nufft2BatchU(points, make([]Complex[float64], 3), sd, planSetup(1, SignPlus, ModeOrderRising),
		make([]Complex[float64], 1), make([]ComplexVariance[float64], 1), planMemory(1, 3, 1e-10))
	named(t, err, "std_dev")
}
