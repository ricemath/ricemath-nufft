package nufft

// Ports of tests/line.rs, and the replay of the fixtures that it reads
// (type1_1d, type2_1d and type1_1d_u).

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

// lcg is the fixed generator of tests/line.rs.
func lcg(seed *uint32) float64 {
	*seed = *seed*1664525 + 1013904223
	return float64(*seed)/float64(math.MaxUint32)*2 - 1
}

func randomComplex[T Float](seed *uint32, a, b float64, positive bool) Complex[T] {
	x, y := lcg(seed), lcg(seed)
	if positive {
		x, y = math.Abs(x), math.Abs(y)
	}
	return NewComplex(fromF64[T](a*x), fromF64[T](b*y))
}

// inputName is the name of the input of an *InvalidInputError or *LengthError.
func inputName(err error) string {
	var ii *InvalidInputError
	var le *LengthError
	switch {
	case errors.As(err, &ii):
		return ii.Name
	case errors.As(err, &le):
		return le.Name
	}
	return ""
}

func named(t *testing.T, err error, name string) {
	t.Helper()
	if err == nil || inputName(err) != name {
		t.Errorf("error %v, expected the input %s", err, name)
	}
}

func flat[T Float](v []Complex[T]) []T {
	out := make([]T, 0, 2*len(v))
	for _, c := range v {
		out = append(out, c.Re, c.Im)
	}
	return out
}

func sameBits[T Float](t *testing.T, a, b []Complex[T]) {
	t.Helper()
	for i := range a {
		if math.Float64bits(float64(a[i].Re)) != math.Float64bits(float64(b[i].Re)) ||
			math.Float64bits(float64(a[i].Im)) != math.Float64bits(float64(b[i].Im)) {
			t.Fatalf("value %d: %v and %v differ in bits", i, a[i], b[i])
		}
	}
}

func closeTo[T Float](t *testing.T, fast, direct, values []Complex[T], eps T) {
	t.Helper()
	scale := 0.0
	for _, c := range values {
		scale += math.Hypot(float64(c.Re), float64(c.Im))
	}
	limit := 10 * float64(eps) * math.Max(scale, 1)
	errSq, refSq := 0.0, 0.0
	for i, a := range fast {
		b := direct[i]
		e := math.Hypot(float64(a.Re)-float64(b.Re), float64(a.Im)-float64(b.Im))
		errSq += e * e
		refSq += float64(b.Re)*float64(b.Re) + float64(b.Im)*float64(b.Im)
		if e > limit {
			t.Fatalf("error %v limit %v eps %v", e, limit, eps)
		}
	}
	if math.Sqrt(errSq) > 10*float64(eps)*math.Max(math.Sqrt(refSq), 1e-12) {
		t.Fatalf("relative error %v too large", math.Sqrt(errSq))
	}
}

func TestNufft1FastTransformsMatchDirectSums(t *testing.T) {
	points := []float64{0.1, -0.7, 1.9}
	strengths := []Complex[float64]{{0.3, -0.2}, {0.3, -0.2}, {0.3, -0.2}}
	out, direct := make([]Complex[float64], 19), make([]Complex[float64], 19)
	n, err := NufftScratchLen(19, 1e-10)
	if err != nil {
		t.Fatal(err)
	}
	scratch := make([]Complex[float64], n)
	if err := Nudft1Direct(points, strengths, SignPlus, direct); err != nil {
		t.Fatal(err)
	}
	if err := Nufft1(points, strengths, SignPlus, 1e-10, out, scratch); err != nil {
		t.Fatal(err)
	}
	for i := range out {
		if math.Abs(out[i].Re-direct[i].Re) >= 1e-9 || math.Abs(out[i].Im-direct[i].Im) >= 1e-9 {
			t.Errorf("mode %d: %v and %v", i, out[i], direct[i])
		}
	}
	if err := Nufft2(points, out, SignMinus, 1e-10, make([]Complex[float64], 3), scratch); err != nil {
		t.Fatal(err)
	}
}

func lineTolerance[T Float](eps T) func(row, float64) float64 {
	return func(r row, _ float64) float64 {
		scale, err := strconv.ParseFloat(r.Scale, 64)
		if err != nil {
			return math.NaN()
		}
		return 10 * float64(eps) * scale
	}
}

func signOf(arg string) Sign {
	if arg == "1" {
		return SignPlus
	}
	return SignMinus
}

func replayLine[T Float](t *testing.T, eps T) {
	t.Helper()
	for _, name := range []string{"type1_1d", "type2_1d"} {
		tol := lineTolerance(eps)
		rep := replayFloats(t, name, tol, func(r row) ([]T, error) {
			sign, n := signOf(r.Args[0]), atoi(t, r.Args[1])
			points, values := reals[T](t, r.Args[2]), complexes[T](t, r.Args[3])
			size, err := NufftScratchLen(n, eps)
			if err != nil {
				return nil, err
			}
			scratch := make([]Complex[T], size)
			if name == "type1_1d" {
				out := make([]Complex[T], n)
				err = Nufft1(points, values, sign, eps, out, scratch)
				return flat(out), err
			}
			out, direct := make([]Complex[T], len(points)), make([]Complex[T], len(points))
			if err = Nufft2(points, values, sign, eps, out, scratch); err != nil {
				return nil, err
			}
			if err = Nudft2Direct(points, values, sign, direct); err != nil {
				return nil, err
			}
			f := flat(direct)
			g := make([]float64, len(f))
			for i, v := range f {
				g[i] = float64(v)
			}
			if _, problem := compare(r, g, tol); problem != "" {
				t.Errorf("Nudft2Direct %s: %s", name, problem)
			}
			return flat(out), nil
		})
		t.Logf("%s eps %v: %d rows, %d error rows, worst ratio %v", name, eps, rep.Rows, rep.ErrorRows, rep.Worst)
	}
	tol := lineTolerance(eps)
	rep := replayFloats(t, "type1_1d_u", tol, func(r row) ([]T, error) {
		n := atoi(t, r.Args[0])
		points, strengths := reals[T](t, r.Args[1]), complexes[T](t, r.Args[2])
		stdDev := InputStdDev[T]{Strengths: complexes[T](t, r.Args[3]), Points: reals[T](t, r.Args[4])}
		out, variance := make([]Complex[T], n), make([]ComplexVariance[T], n)
		size, err := NufftScratchLen(2*n+1, eps)
		if err != nil {
			return nil, err
		}
		err = Nufft1U(points, strengths, stdDev, SignPlus, eps, out, variance, make([]Complex[T], size))
		got := make([]T, 0, 3*n)
		for _, v := range variance {
			got = append(got, v.Re, v.Im, v.Covariance)
		}
		return got, err
	})
	t.Logf("type1_1d_u eps %v: %d rows, %d error rows, worst ratio %v", eps, rep.Rows, rep.ErrorRows, rep.Worst)
}

func TestNufft1FixturesF64AndF32(t *testing.T) {
	replayLine(t, 1e-12)
	replayLine(t, float32(1e-5))
}

func properties[T Float](t *testing.T, maxPower int) {
	t.Helper()
	seed := uint32(991)
	for _, n := range []int{2, 3, 7, 19, 33, 65, 130} {
		points := make([]T, 31)
		for i := range points {
			points[i] = fromF64[T](30 * lcg(&seed))
		}
		for _, sign := range []Sign{SignMinus, SignPlus} {
			for power := 1; power <= maxPower; power++ {
				eps := fromF64[T](math.Pow(10, float64(-power)))
				size, err := NufftScratchLen(n, eps)
				if err != nil {
					t.Fatal(err)
				}
				scratch := make([]Complex[T], size)
				strengths := make([]Complex[T], len(points))
				for i := range strengths {
					strengths[i] = NewComplex(fromF64[T](lcg(&seed)), fromF64[T](lcg(&seed)))
				}
				modes := make([]Complex[T], n)
				for i := range modes {
					modes[i] = NewComplex(fromF64[T](lcg(&seed)), fromF64[T](lcg(&seed)))
				}
				direct, fast := make([]Complex[T], n), make([]Complex[T], n)
				must(t, Nudft1Direct(points, strengths, sign, direct))
				must(t, Nufft1(points, strengths, sign, eps, fast, scratch))
				closeTo(t, fast, direct, strengths, eps)
				direct, fast = make([]Complex[T], len(points)), make([]Complex[T], len(points))
				must(t, Nudft2Direct(points, modes, sign, direct))
				must(t, Nufft2(points, modes, sign, eps, fast, scratch))
				closeTo(t, fast, direct, modes, eps)
			}
		}
	}
}

func must(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func TestNufft2RandomSizesAndEveryTolerance(t *testing.T) {
	properties[float64](t, 12)
	properties[float32](t, 5)
}

func varianceClose[T Float](t *testing.T, a, b []ComplexVariance[T], eps T) {
	t.Helper()
	for i, x := range a {
		y := b[i]
		limit := 10 * float64(eps) * math.Max(float64(y.Re)+float64(y.Im), 1e-9)
		for _, p := range [][2]T{{x.Re, y.Re}, {x.Im, y.Im}, {x.Covariance, y.Covariance}} {
			if math.Abs(float64(p[0])-float64(p[1])) > limit {
				t.Fatalf("%v %v limit %v", p[0], p[1], limit)
			}
		}
	}
}

// type2Variance is the independent direct propagation for type 2.
func type2Variance[T Float](points []T, modes, unc []Complex[T], positions []T, sign Sign) []ComplexVariance[T] {
	direction := -1.0
	if sign == SignPlus {
		direction = 1.0
	}
	out := make([]ComplexVariance[T], len(points))
	for j, x := range points {
		var v [3]float64
		var dr, di float64
		for i, c := range modes {
			k := float64(i) - float64(len(modes)/2)
			s, co := math.Sincos(direction * k * float64(x))
			u := deviation(unc, i)
			a, b := float64(u.Re)*float64(u.Re), float64(u.Im)*float64(u.Im)
			v[0] += a*co*co + b*s*s
			v[1] += a*s*s + b*co*co
			v[2] += (a - b) * co * s
			dr -= direction * k * (float64(c.Re)*s + float64(c.Im)*co)
			di += direction * k * (float64(c.Re)*co - float64(c.Im)*s)
		}
		p := float64(deviation(positions, j))
		out[j] = ComplexVariance[T]{
			Re: fromF64[T](v[0] + p*p*dr*dr), Im: fromF64[T](v[1] + p*p*di*di),
			Covariance: fromF64[T](v[2] + p*p*dr*di),
		}
	}
	return out
}

func uncertaintySums[T Float](t *testing.T, eps T) {
	t.Helper()
	seed := uint32(81)
	for _, n := range []int{1, 2, 9, 26} {
		points := make([]T, 13)
		strengths := make([]Complex[T], 13)
		for i := range points {
			points[i] = fromF64[T](3 * lcg(&seed))
		}
		for i := range strengths {
			strengths[i] = randomComplex[T](&seed, 1, 1, false)
		}
		modes := make([]Complex[T], n)
		for i := range modes {
			modes[i] = randomComplex[T](&seed, 1, 1, false)
		}
		for _, sign := range []Sign{SignPlus, SignMinus} {
			for _, broadcast := range []bool{false, true} {
				uncertaintyCase(t, eps, sign, n, broadcast, points, strengths, modes, &seed)
			}
		}
	}
}

func uncertaintyCase[T Float](
	t *testing.T, eps T, sign Sign, n int, broadcast bool,
	points []T, strengths, modes []Complex[T], seed *uint32,
) {
	t.Helper()
	count := func(c int) int {
		if broadcast {
			return 1
		}
		return c
	}
	ps := make([]T, count(len(points)))
	for i := range ps {
		ps[i] = fromF64[T](0.003)
	}
	s, ms := make([]Complex[T], count(len(points))), make([]Complex[T], count(n))
	for i := range s {
		s[i] = randomComplex[T](seed, 0.1, 0.07, true)
	}
	for i := range ms {
		ms[i] = randomComplex[T](seed, 0.04, 0.09, true)
	}
	size, err := NufftScratchLen(2*n+1, eps)
	must(t, err)
	scratch := make([]Complex[T], size)
	values, plain := make([]Complex[T], n), make([]Complex[T], n)
	variance, exact := make([]ComplexVariance[T], n), make([]ComplexVariance[T], n)
	stdDev := InputStdDev[T]{Strengths: s, Points: ps}
	must(t, Nufft1U(points, strengths, stdDev, sign, eps, values, variance, scratch))
	must(t, Nufft1(points, strengths, sign, eps, plain, scratch))
	sameBits(t, values, plain)
	must(t, Nudft1DirectU(points, strengths, stdDev, sign, plain, exact))
	varianceClose(t, variance, exact, eps)
	values, plain = make([]Complex[T], len(points)), make([]Complex[T], len(points))
	variance = make([]ComplexVariance[T], len(points))
	stdDev = InputStdDev[T]{Strengths: ms, Points: ps}
	must(t, Nufft2U(points, modes, stdDev, sign, eps, values, variance, scratch))
	must(t, Nufft2(points, modes, sign, eps, plain, scratch))
	sameBits(t, values, plain)
	varianceClose(t, variance, type2Variance(points, modes, ms, ps, sign), eps)
}

func TestNufft1UUncertaintiesMatchSquaresAndValuesMatchBits(t *testing.T) {
	uncertaintySums(t, 1e-12)
	uncertaintySums(t, float32(1e-5))
}

func TestNufft2UZeroUncertaintiesAreExactZero(t *testing.T) {
	scratch := make([]Complex[float64], 128)
	out := make([]Complex[float64], 3)
	stdDev := InputStdDev[float64]{Strengths: []Complex[float64]{{}}, Points: []float64{0}}
	points := []float64{-1.4, 0, 2.7}
	values := []Complex[float64]{{0.3, -1.1}, {0.3, -1.1}, {0.3, -1.1}}
	for _, sign := range []Sign{SignMinus, SignPlus} {
		variance := []ComplexVariance[float64]{{1, 1, 1}, {1, 1, 1}, {1, 1, 1}}
		must(t, Nufft1U(points, values, stdDev, sign, 1e-12, out, variance, scratch))
		for i, v := range variance {
			if v != (ComplexVariance[float64]{}) {
				t.Errorf("type 1 variance %d is %v", i, v)
			}
		}
		variance = []ComplexVariance[float64]{{1, 1, 1}, {1, 1, 1}, {1, 1, 1}}
		must(t, Nufft2U(points, values, stdDev, sign, 1e-12, out, variance, scratch))
		for i, v := range variance {
			if v != (ComplexVariance[float64]{}) {
				t.Errorf("type 2 variance %d is %v", i, v)
			}
		}
	}
}

func TestNufft1InvalidArgumentsNameTheInputAndPreserveOutputs(t *testing.T) {
	point, value := []float64{0.3}, []Complex[float64]{{2, 1}}
	out := []Complex[float64]{{7, 8}}
	scratch := make([]Complex[float64], 128)
	for _, eps := range []float64{0, -1, 1.1e-13, 0.11, math.NaN(), math.Inf(1)} {
		named(t, Nufft1(point, value, SignPlus, eps, out, scratch), "eps")
		named(t, Nufft2(point, value, SignPlus, eps, out, scratch), "eps")
	}
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		named(t, Nufft1([]float64{bad}, value, SignPlus, 1e-6, out, scratch), "points")
		named(t, Nufft2([]float64{bad}, value, SignPlus, 1e-6, out, scratch), "points")
		for _, c := range []Complex[float64]{{bad, 0}, {0, bad}} {
			named(t, Nufft1(point, []Complex[float64]{c}, SignPlus, 1e-6, out, scratch), "strengths")
			named(t, Nufft2(point, []Complex[float64]{c}, SignPlus, 1e-6, out, scratch), "modes")
		}
	}
	if out[0] != (Complex[float64]{7, 8}) {
		t.Errorf("out changed: %v", out)
	}
}

func TestNufft2InvalidShapesAndShortBuffers(t *testing.T) {
	point, value := []float64{0.3}, []Complex[float64]{{2, 1}}
	out := []Complex[float64]{{7, 8}}
	scratch := make([]Complex[float64], 128)
	named(t, Nufft1(point, nil, SignPlus, 1e-6, out, scratch), "strengths")
	named(t, Nufft1(point, value, SignPlus, 1e-6, nil, scratch), "out")
	named(t, Nufft2(point, value, SignPlus, 1e-6, nil, scratch), "out")
	named(t, Nufft2(point, nil, SignPlus, 1e-6, out, scratch), "modes")
	named(t, Nudft2Direct(point, nil, SignPlus, out), "modes")
	named(t, Nudft2Direct(point, value, SignPlus, nil), "out")
	named(t, Nudft2Direct([]float64{math.NaN()}, value, SignPlus, out), "points")
	named(t, Nudft2Direct(point, []Complex[float64]{{math.Inf(1), 0}}, SignPlus, out), "modes")
	for _, n := range []int{math.MaxInt, 0} {
		if _, err := NufftScratchLen(n, 1e-6); err == nil {
			t.Errorf("NufftScratchLen(%d) has no error", n)
		}
	}
	if _, err := NufftScratchLen(1, float32(1e-6)); err == nil {
		t.Error("float32 eps 1e-6 has no error")
	}
	needed, err := NufftScratchLen(1, 1e-6)
	must(t, err)
	for _, n := range []int{0, 1, needed - 1} {
		named(t, Nufft1(point, value, SignPlus, 1e-6, out, scratch[:n]), "scratch")
		named(t, Nufft2(point, value, SignPlus, 1e-6, out, scratch[:n]), "scratch")
	}
	if out[0] != (Complex[float64]{7, 8}) {
		t.Errorf("out changed: %v", out)
	}
}

func TestNufftScratchLenErrorTypesMatchTheRust(t *testing.T) {
	var ii *InvalidInputError
	_, err := NufftScratchLen(4, math.NaN())
	if !errors.As(err, &ii) || ii.Name != "eps" || !errors.Is(err, ErrInvalidInput) {
		t.Errorf("eps: %v", err)
	}
	_, err = NufftScratchLen(0, 1e-6)
	if !errors.As(err, &ii) || ii.Name != "modes" {
		t.Errorf("modes: %v", err)
	}
	var oe *OverflowError
	_, err = NufftScratchLen(math.MaxInt, 1e-6)
	if !errors.As(err, &oe) || oe.Function != "nufft_scratch_len" || !errors.Is(err, ErrOverflow) {
		t.Errorf("overflow: %v", err)
	}
	if n, err := NufftScratchLen(16, 1e-9); err != nil || n < 32 {
		t.Errorf("16 modes: %d, %v", n, err)
	}
}

func uncertaintyError(t *testing.T, stdDev InputStdDev[float64], varianceLen, scratchLen int, name string) {
	t.Helper()
	initial := ComplexVariance[float64]{7, 8, 9}
	variance := make([]ComplexVariance[float64], varianceLen)
	for i := range variance {
		variance[i] = initial
	}
	scratch := make([]Complex[float64], scratchLen)
	point, value := []float64{0.3}, []Complex[float64]{{2, 1}}
	for _, u2 := range []bool{false, true} {
		out := []Complex[float64]{{7, 8}}
		var err error
		if u2 {
			err = Nufft2U(point, value, stdDev, SignPlus, 1e-6, out, variance, scratch)
		} else {
			err = Nufft1U(point, value, stdDev, SignPlus, 1e-6, out, variance, scratch)
		}
		named(t, err, name)
		if out[0] != (Complex[float64]{7, 8}) {
			t.Errorf("out changed: %v", out)
		}
		for _, v := range variance {
			if v != initial {
				t.Errorf("variance changed: %v", v)
			}
		}
	}
}

func TestNufft1UInvalidUncertaintiesNameStdDev(t *testing.T) {
	zero := []Complex[float64]{{}}
	for _, bad := range []float64{-1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		uncertaintyError(t, InputStdDev[float64]{Strengths: []Complex[float64]{{bad, 0}}, Points: []float64{0}}, 1, 128, "std_dev")
		uncertaintyError(t, InputStdDev[float64]{Strengths: []Complex[float64]{{0, bad}}, Points: []float64{0}}, 1, 128, "std_dev")
		uncertaintyError(t, InputStdDev[float64]{Strengths: zero, Points: []float64{bad}}, 1, 128, "std_dev")
	}
	for _, s := range [][]Complex[float64]{nil, make([]Complex[float64], 2)} {
		uncertaintyError(t, InputStdDev[float64]{Strengths: s, Points: []float64{0}}, 1, 128, "std_dev")
	}
	for _, p := range [][]float64{nil, make([]float64, 2)} {
		uncertaintyError(t, InputStdDev[float64]{Strengths: zero, Points: p}, 1, 128, "std_dev")
	}
	valid := InputStdDev[float64]{Strengths: zero, Points: []float64{0}}
	uncertaintyError(t, valid, 0, 128, "variance")
	uncertaintyError(t, valid, 1, 0, "scratch")
}

// normal is a Gaussian draw from two uniforms of the fixed generator.
func normal(seed *uint32) float64 {
	radius := math.Sqrt(-2 * math.Log(math.Max(math.Abs(lcg(seed)), 0x1p-52)))
	return radius * math.Cos(math.Pi*2*lcg(seed))
}

func monteCarloClose(t *testing.T, moments [][5]float64, variance []ComplexVariance[float64], reps int) {
	t.Helper()
	count := float64(reps)
	for i, sum := range moments {
		e := variance[i]
		observed := [3]float64{
			sum[2]/count - math.Pow(sum[0]/count, 2),
			sum[3]/count - math.Pow(sum[1]/count, 2),
			sum[4]/count - sum[0]*sum[1]/count/count,
		}
		sigma := [3]float64{
			math.Sqrt(2/count) * e.Re, math.Sqrt(2/count) * e.Im,
			math.Sqrt((e.Re*e.Im + e.Covariance*e.Covariance) / count),
		}
		for k, target := range [3]float64{e.Re, e.Im, e.Covariance} {
			if !(math.Abs(observed[k]-target) < 6*sigma[k]+1e-18) {
				t.Errorf("%v %v sampling error %v", observed[k], target, sigma[k])
			}
		}
	}
}

func TestNufft2UPositionDerivativesMatchFixedSeedMonteCarlo(t *testing.T) {
	points := []float64{-1.3, -0.4, 0.8, 2.1}
	modes := []Complex[float64]{{0.8, -0.3}, {-0.6, 0.9}, {0.2, 0.4}, {0.7, -0.8}, {-0.2, 0.5}}
	positionStd := []float64{0.0002}
	stdDev := InputStdDev[float64]{Strengths: []Complex[float64]{{}}, Points: positionStd}
	seed := uint32(718)
	for _, type1 := range []bool{true, false} {
		n := len(points)
		if type1 {
			n = len(modes)
		}
		base, variance := make([]Complex[float64], n), make([]ComplexVariance[float64], n)
		scratch := make([]Complex[float64], 128)
		if type1 {
			must(t, Nufft1U(points, modes[:4], stdDev, SignMinus, 1e-12, base, variance, scratch))
		} else {
			must(t, Nufft2U(points, modes, stdDev, SignMinus, 1e-12, base, variance, scratch))
		}
		moments := make([][5]float64, n)
		measured := make([]Complex[float64], n)
		const reps = 30000
		moved := make([]float64, len(points))
		for r := 0; r < reps; r++ {
			for i, x := range points {
				moved[i] = x + positionStd[0]*normal(&seed)
			}
			if type1 {
				must(t, Nudft1Direct(moved, modes[:4], SignMinus, measured))
			} else {
				must(t, Nudft2Direct(moved, modes, SignMinus, measured))
			}
			for i, v := range measured {
				a, b := v.Re-base[i].Re, v.Im-base[i].Im
				for k, term := range [5]float64{a, b, a * a, b * b, a * b} {
					moments[i][k] += term
				}
			}
		}
		monteCarloClose(t, moments, variance, reps)
	}
}

func TestNufft1EmptyInputsPeriodicPointsAndExtremeFinitePoints(t *testing.T) {
	scratch := make([]Complex[float64], 128)
	out := []Complex[float64]{{1, 1}, {1, 1}, {1, 1}}
	must(t, Nufft1(nil, nil, SignPlus, 1e-12, out, scratch))
	for _, v := range out {
		if v != (Complex[float64]{}) {
			t.Fatalf("empty type 1 gave %v", out)
		}
	}
	must(t, Nufft2(nil, out, SignPlus, 1e-12, nil, scratch))
	variance := []ComplexVariance[float64]{{1, 1, 1}, {1, 1, 1}, {1, 1, 1}}
	must(t, Nufft1U(nil, nil, InputStdDev[float64]{}, SignPlus, 1e-12, out, variance, scratch))
	must(t, Nufft1U[float64](nil, nil, InputStdDev[float64]{Strengths: []Complex[float64]{{}}, Points: []float64{0}},
		SignPlus, 1e-12, out, variance, scratch))
	for _, v := range variance {
		if v != (ComplexVariance[float64]{}) {
			t.Fatalf("empty type 1 variance %v", variance)
		}
	}
	must(t, Nufft2U(nil, out, InputStdDev[float64]{Strengths: []Complex[float64]{{}}}, SignMinus, 1e-12, nil, nil, scratch))
	values := []Complex[float64]{{0.1, -0.2}, {0.1, -0.2}, {0.1, -0.2}}
	points := []float64{-math.MaxFloat64, math.MaxFloat64, math.Copysign(0, -1)}
	reduced := make([]float64, 3)
	for i, x := range points {
		reduced[i] = math.Mod(x, math.Pi*2)
	}
	other := make([]Complex[float64], 3)
	must(t, Nufft1(points, values, SignPlus, 1e-12, out, scratch))
	must(t, Nufft1(reduced, values, SignPlus, 1e-12, other, scratch))
	sameBits(t, out, other)
	must(t, Nufft2(points, values, SignPlus, 1e-12, out, scratch))
	must(t, Nudft2Direct(points, values, SignPlus, other))
	closeTo(t, out, other, values, 1e-12)
	for _, sign := range []Sign{SignMinus, SignPlus} {
		must(t, Nufft1([]float64{0.2, -2.1}, values[:2], sign, 1e-12, out, scratch))
		shifted := []float64{0.2 + math.Pi*2*4, -2.1 - math.Pi*2*3}
		must(t, Nufft1(shifted, values[:2], sign, 1e-12, other, scratch))
		closeTo(t, out, other, values, 1e-12)
	}
}

func TestNufft1ErrorTextsNameTheInput(t *testing.T) {
	err := Nufft1([]float64{math.NaN()}, []Complex[float64]{{}}, SignPlus, 1e-6, make([]Complex[float64], 1), nil)
	if err == nil || !strings.Contains(err.Error(), "points") {
		t.Errorf("error %v", err)
	}
}
