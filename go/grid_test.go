package nufft

// Ports of tests/grid.rs, and the replay of the fixtures that it reads
// (type1_2d, type2_2d, type1_3d and type2_3d).

import (
	"errors"
	"math"
	"testing"
)

// gridCall runs the value function of the dimension and the type.
func gridCall[T Float](
	dim int, typeOne bool, coords []T, values []Complex[T], shape []int, sign Sign, eps T,
	out, scratch []Complex[T],
) error {
	switch {
	case dim == 2 && typeOne:
		return Nufft12d(gridPoints2(coords), values, [2]int(shape), sign, eps, out, scratch)
	case dim == 2:
		return Nufft22d(gridPoints2(coords), values, [2]int(shape), sign, eps, out, scratch)
	case typeOne:
		return Nufft13d(gridPoints3(coords), values, [3]int(shape), sign, eps, out, scratch)
	}
	return Nufft23d(gridPoints3(coords), values, [3]int(shape), sign, eps, out, scratch)
}

// gridCallU runs the uncertainty function of the dimension and the type.
func gridCallU[T Float](
	dim int, typeOne bool, coords []T, values []Complex[T], shape []int, sd GridStdDev[T], sign Sign, eps T,
	out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T],
) error {
	switch {
	case dim == 2 && typeOne:
		return Nufft12dU(gridPoints2(coords), values, [2]int(shape), sd, sign, eps, out, variance, scratch)
	case dim == 2:
		return Nufft22dU(gridPoints2(coords), values, [2]int(shape), sd, sign, eps, out, variance, scratch)
	case typeOne:
		return Nufft13dU(gridPoints3(coords), values, [3]int(shape), sd, sign, eps, out, variance, scratch)
	}
	return Nufft23dU(gridPoints3(coords), values, [3]int(shape), sd, sign, eps, out, variance, scratch)
}

func gridPoints2[T Float](coords []T) [][2]T {
	out := make([][2]T, len(coords)/2)
	for i := range out {
		out[i] = [2]T{coords[2*i], coords[2*i+1]}
	}
	return out
}

func gridPoints3[T Float](coords []T) [][3]T {
	out := make([][3]T, len(coords)/3)
	for i := range out {
		out[i] = [3]T{coords[3*i], coords[3*i+1], coords[3*i+2]}
	}
	return out
}

func gridProduct(shape []int) int {
	n := 1
	for _, v := range shape {
		n *= v
	}
	return n
}

// gridOutLen is the length of the output of a transform.
func gridOutLen(shape []int, points int, typeOne bool) int {
	if typeOne {
		return gridProduct(shape)
	}
	return points
}

func gridScratch[T Float](t *testing.T, shape []int, eps T) []Complex[T] {
	t.Helper()
	n, err := NufftGridScratchLen(shape, eps)
	must(t, err)
	return make([]Complex[T], n)
}

func TestNufft12dGridCenterIsStrengthSum(t *testing.T) {
	out := make([]Complex[float64], 12)
	scratch := gridScratch(t, []int{3, 4}, 1e-9)
	must(t, Nufft12d([][2]float64{{0.1, -0.4}}, []Complex[float64]{{2, -1}}, [2]int{3, 4}, SignPlus, 1e-9, out, scratch))
	if math.Abs(out[6].Re-2) >= 1e-8 {
		t.Errorf("center %v", out[6])
	}
}

// gridReplayRun gives the function that runs one fixture row.
func gridReplayRun[T Float](t *testing.T, dim int, typeOne bool, eps T, shape []int) func(row) ([]T, error) {
	return func(r row) ([]T, error) {
		got := list(t, r.Args[1])
		if len(got) != len(shape) {
			t.Fatalf("shape %v", got)
		}
		for i, v := range got {
			if int(v) != shape[i] {
				t.Fatalf("shape %v, expected %v", got, shape)
			}
		}
		coords, values := reals[T](t, r.Args[2]), complexes[T](t, r.Args[3])
		out := make([]Complex[T], gridOutLen(shape, len(coords)/dim, typeOne))
		err := gridCall(dim, typeOne, coords, values, shape, signOf(r.Args[0]), eps, out, gridScratch(t, shape, eps))
		return flat(out), err
	}
}

func gridReplay[T Float](t *testing.T, shape []int, eps T) {
	t.Helper()
	dim := len(shape)
	for _, typeOne := range []bool{true, false} {
		kind := 2
		if typeOne {
			kind = 1
		}
		name := "type" + string(rune('0'+kind)) + "_" + string(rune('0'+dim)) + "d"
		rep := replayFloats(t, name, lineTolerance(eps), gridReplayRun[T](t, dim, typeOne, eps, shape))
		if rep.ErrorRows != 0 {
			t.Errorf("%s: error rows %d", name, rep.ErrorRows)
		}
		t.Logf("%s eps %g: rows %d, worst error/limit %.3g", name, float64(eps), rep.Rows, rep.Worst)
	}
}

func TestNufft12dFixturesF64AndF32(t *testing.T) {
	gridReplay(t, []int{3, 4}, 1e-12)
	gridReplay(t, []int{2, 3, 4}, 1e-12)
	gridReplay(t, []int{3, 4}, float32(1e-5))
	gridReplay(t, []int{2, 3, 4}, float32(1e-5))
}

// gridUnit is e^(sign i k.p) with each position reduced modulo 2 pi.
func gridUnit[T Float](p []T, k [3]float64, sign Sign) Complex[T] {
	phase := 0.0
	for a, x := range p {
		phase += math.Mod(float64(x), math.Pi*2) * k[a]
	}
	s, c := math.Sincos(phase)
	if sign != SignPlus {
		s = -s
	}
	return NewComplex(fromF64[T](c), fromF64[T](s))
}

// gridFrequencies gives the signed frequencies of a flat mode.
func gridFrequencies(flatIndex int, shape []int) [3]float64 {
	var k [3]float64
	for a := len(shape) - 1; a >= 0; a-- {
		k[a] = float64(flatIndex%shape[a]) - float64(shape[a]/2)
		flatIndex /= shape[a]
	}
	return k
}

// gridDirect is the direct sum of the grid transforms.
func gridDirect[T Float](coords []T, values []Complex[T], shape []int, sign Sign, typeOne bool) []Complex[T] {
	dim := len(shape)
	points := len(coords) / dim
	out := make([]Complex[T], gridOutLen(shape, points, typeOne))
	for i := range out {
		var sum Complex[T]
		for j, v := range values {
			if typeOne {
				sum = sum.Add(v.Mul(gridUnit(coords[j*dim:(j+1)*dim], gridFrequencies(i, shape), sign)))
			} else {
				sum = sum.Add(v.Mul(gridUnit(coords[i*dim:(i+1)*dim], gridFrequencies(j, shape), sign)))
			}
		}
		out[i] = sum
	}
	return out
}

// gridCompare is the comparison of tests/grid.rs: a norm limit and an element limit.
func gridCompare[T Float](t *testing.T, a, b, values []Complex[T], eps T) {
	t.Helper()
	scale := 0.0
	for _, v := range values {
		scale += math.Hypot(float64(v.Re), float64(v.Im))
	}
	errSq, norm := 0.0, 0.0
	for i := range a {
		e := math.Hypot(float64(a[i].Re)-float64(b[i].Re), float64(a[i].Im)-float64(b[i].Im))
		errSq += e * e
		norm += float64(b[i].Re)*float64(b[i].Re) + float64(b[i].Im)*float64(b[i].Im)
		if e > 10*float64(eps)*math.Max(scale, 1) {
			t.Fatalf("element %d: error %v", i, e)
		}
	}
	if math.Sqrt(errSq) > 10*float64(eps)*math.Max(math.Sqrt(norm), 1) {
		t.Fatalf("norm error %v", math.Sqrt(errSq))
	}
}

func gridRandomValues[T Float](seed *uint32, n int) []Complex[T] {
	values := make([]Complex[T], n)
	for i := range values {
		re := lcg(seed)
		values[i] = NewComplex(fromF64[T](re), fromF64[T](lcg(seed)))
	}
	return values
}

func gridProperties[T Float](t *testing.T, shape []int, first, last int) {
	t.Helper()
	dim, seed := len(shape), uint32(711)
	coords := make([]T, 7*dim)
	for i := range coords {
		coords[i] = fromF64[T](50 * lcg(&seed))
	}
	for power := first; power <= last; power++ {
		eps := fromF64[T](math.Pow(10, float64(-power)))
		for _, sign := range []Sign{SignMinus, SignPlus} {
			for _, typeOne := range []bool{true, false} {
				count := gridProduct(shape)
				if typeOne {
					count = 7
				}
				values := gridRandomValues[T](&seed, count)
				expected := gridDirect(coords, values, shape, sign, typeOne)
				out := make([]Complex[T], len(expected))
				must(t, gridCall(dim, typeOne, coords, values, shape, sign, eps, out, gridScratch(t, shape, eps)))
				gridCompare(t, out, expected, values, eps)
			}
		}
	}
}

func TestNufft12dRandomShapesAllEpsF64(t *testing.T) {
	gridProperties[float64](t, []int{5, 7}, 1, 12)
	gridProperties[float64](t, []int{1, 5, 2}, 1, 12)
}

func TestNufft12dRandomShapesAllEpsF32(t *testing.T) {
	gridProperties[float32](t, []int{7, 2}, 1, 5)
	gridProperties[float32](t, []int{3, 1, 5}, 1, 5)
}

func TestNufft12dLargerShapesMatchDirectSums(t *testing.T) {
	gridProperties[float64](t, []int{19, 23}, 12, 12)
	gridProperties[float64](t, []int{7, 9, 11}, 12, 12)
	gridProperties[float32](t, []int{19, 23}, 5, 5)
	gridProperties[float32](t, []int{7, 9, 11}, 5, 5)
}

// gridCovarianceAdd adds a rank-one covariance.
func gridCovarianceAdd(v *ComplexVariance[float64], d Complex[float64]) {
	v.Re += d.Re * d.Re
	v.Im += d.Im * d.Im
	v.Covariance += d.Re * d.Im
}

// gridDirectVariance is the independent propagation of tests/grid.rs.
func gridDirectVariance(
	coords []float64, values []Complex[float64], shape []int, sd GridStdDev[float64], sign Sign, typeOne bool,
) []ComplexVariance[float64] {
	dim := len(shape)
	result := make([]ComplexVariance[float64], gridOutLen(shape, len(coords)/dim, typeOne))
	for i := range result {
		v := &result[i]
		var derivative [3]Complex[float64]
		for j := range values {
			var p []float64
			var k [3]float64
			if typeOne {
				p, k = coords[j*dim:(j+1)*dim], gridFrequencies(i, shape)
			} else {
				p, k = coords[i*dim:(i+1)*dim], gridFrequencies(j, shape)
			}
			w, e := gridUnit(p, k, sign), deviation(sd.Strengths, j)
			gridCovarianceAdd(v, w.Mul(NewComplex(e.Re, 0)))
			gridCovarianceAdd(v, w.Mul(NewComplex(0, e.Im)))
			term := values[j].Mul(w)
			for a := 0; a < dim; a++ {
				d := NewComplex(-k[a]*term.Im, k[a]*term.Re)
				if typeOne {
					gridCovarianceAdd(v, d.Mul(NewComplex(deviation(sd.Points, j)[a], 0)))
				} else {
					derivative[a] = derivative[a].Add(d)
				}
			}
		}
		for a := 0; !typeOne && a < dim; a++ {
			gridCovarianceAdd(v, derivative[a].Mul(NewComplex(deviation(sd.Points, i)[a], 0)))
		}
	}
	return result
}

func gridF64[T Float](v []T) []float64 {
	out := make([]float64, len(v))
	for i, x := range v {
		out[i] = float64(x)
	}
	return out
}

func gridC64[T Float](v []Complex[T]) []Complex[float64] {
	out := make([]Complex[float64], len(v))
	for i, x := range v {
		out[i] = NewComplex(float64(x.Re), float64(x.Im))
	}
	return out
}

func gridStd64[T Float](sd GridStdDev[T]) GridStdDev[float64] {
	moved := make([][]float64, len(sd.Points))
	for i, p := range sd.Points {
		moved[i] = gridF64(p)
	}
	return GridStdDev[float64]{Strengths: gridC64(sd.Strengths), Points: moved}
}

func gridBits[T Float](v T) uint64 { return math.Float64bits(float64(v)) }

func gridCheckUncertainty[T Float](
	t *testing.T, coords []T, values []Complex[T], shape []int, sd GridStdDev[T], eps T, typeOne bool,
) {
	t.Helper()
	dim := len(shape)
	n := gridOutLen(shape, len(coords)/dim, typeOne)
	plain, out := make([]Complex[T], n), make([]Complex[T], n)
	variance := make([]ComplexVariance[T], n)
	scratch := gridScratch(t, shape, eps)
	for _, sign := range []Sign{SignMinus, SignPlus} {
		must(t, gridCall(dim, typeOne, coords, values, shape, sign, eps, plain, scratch))
		must(t, gridCallU(dim, typeOne, coords, values, shape, sd, sign, eps, out, variance, scratch))
		for i := range plain {
			if gridBits(plain[i].Re) != gridBits(out[i].Re) || gridBits(plain[i].Im) != gridBits(out[i].Im) {
				t.Fatalf("value %d differs in bits: %v %v", i, plain[i], out[i])
			}
		}
		want := gridDirectVariance(gridF64(coords), gridC64(values), shape, gridStd64(sd), sign, typeOne)
		for i, w := range want {
			g := variance[i]
			for _, p := range [][2]float64{{float64(g.Re), w.Re}, {float64(g.Im), w.Im}, {float64(g.Covariance), w.Covariance}} {
				if math.Abs(p[0]-p[1]) >= 10*float64(eps)*math.Max(math.Abs(p[1]), 1) {
					t.Fatalf("variance %d: %v %v", i, p[0], p[1])
				}
			}
		}
	}
	zero := GridStdDev[T]{Strengths: []Complex[T]{{}}, Points: [][]T{make([]T, dim)}}
	must(t, gridCallU(dim, typeOne, coords, values, shape, zero, SignPlus, eps, out, variance, scratch))
	for i, v := range variance {
		if gridBits(v.Re) != 0 || gridBits(v.Im) != 0 || math.Abs(float64(v.Covariance)) >= 0x1p-52 {
			t.Errorf("variance %d with zero uncertainty: %v", i, v)
		}
	}
}

func gridUncertainty[T Float](t *testing.T, shape []int, eps T) {
	t.Helper()
	dim := len(shape)
	coords := make([]T, 3*dim)
	for j := 0; j < 3; j++ {
		for a := 0; a < dim; a++ {
			coords[j*dim+a] = fromF64[T](float64(j)*0.3 + float64(a)*0.4)
		}
	}
	for _, typeOne := range []bool{true, false} {
		samples := gridProduct(shape)
		if typeOne {
			samples = 3
		}
		values, errs := make([]Complex[T], samples), make([]Complex[T], samples)
		for j := range values {
			values[j] = NewComplex(fromF64[T](0.2+float64(j)*0.1), fromF64[T](-0.3))
			errs[j] = NewComplex(fromF64[T](0.1+float64(j)*0.01), fromF64[T](0.2))
		}
		moved := make([][]T, 3)
		for j := range moved {
			moved[j] = make([]T, dim)
			for a := range moved[j] {
				moved[j][a] = fromF64[T](0.001 * float64(j+a+1))
			}
		}
		gridCheckUncertainty(t, coords, values, shape, GridStdDev[T]{Strengths: errs, Points: moved}, eps, typeOne)
	}
}

func TestGridStdDevUncertaintyMatchesSquaresAndValueBits(t *testing.T) {
	gridUncertainty(t, []int{3, 2}, 1e-12)
	gridUncertainty(t, []int{2, 1, 3}, 1e-12)
	gridUncertainty(t, []int{3, 2}, float32(1e-5))
	gridUncertainty(t, []int{2, 1, 3}, float32(1e-5))
}

func gridMonteCarlo(t *testing.T, shape []int, typeOne bool) {
	t.Helper()
	dim := len(shape)
	coords := make([]float64, 2*dim)
	for j := 0; j < 2; j++ {
		for a := 0; a < dim; a++ {
			coords[j*dim+a] = float64(j)*0.7 + float64(a)*0.2
		}
	}
	count := gridProduct(shape)
	if typeOne {
		count = 2
	}
	values := make([]Complex[float64], count)
	for i := range values {
		values[i] = NewComplex(0.7, -0.4)
	}
	moved := make([]float64, dim)
	for a := range moved {
		moved[a] = 0.0001 * float64(a+1)
	}
	sd := GridStdDev[float64]{Strengths: []Complex[float64]{{}}, Points: [][]float64{moved}}
	baseline := gridDirect(coords, values, shape, SignPlus, typeOne)
	out := make([]Complex[float64], len(baseline))
	variance := make([]ComplexVariance[float64], len(baseline))
	must(t, gridCallU(dim, typeOne, coords, values, shape, sd, SignPlus, 1e-12, out, variance, gridScratch(t, shape, 1e-12)))
	empirical, seed, trials := make([]ComplexVariance[float64], len(baseline)), uint32(891), 12000
	perturbed := make([]float64, len(coords))
	for range trials {
		for i, x := range coords {
			perturbed[i] = x + math.Sqrt(3)*lcg(&seed)*moved[i%dim]
		}
		for i, v := range gridDirect(perturbed, values, shape, SignPlus, typeOne) {
			gridCovarianceAdd(&empirical[i], v.Sub(baseline[i]))
		}
	}
	for i, got := range empirical {
		want := variance[i]
		scale := math.Max(want.Re+want.Im, 1e-20)
		for _, p := range [][2]float64{{got.Re, want.Re}, {got.Im, want.Im}, {got.Covariance, want.Covariance}} {
			if math.Abs(p[0]/float64(trials)-p[1]) >= 0.06*scale {
				t.Errorf("shape %v type1=%v item %d: %v and %v", shape, typeOne, i, p[0]/float64(trials), p[1])
			}
		}
	}
}

func TestGridStdDevPositionDerivativesMatchFixedSeedMonteCarlo(t *testing.T) {
	gridMonteCarlo(t, []int{3, 2}, true)
	gridMonteCarlo(t, []int{3, 2}, false)
	gridMonteCarlo(t, []int{2, 1, 3}, true)
	gridMonteCarlo(t, []int{2, 1, 3}, false)
}

// gridRejectSetup is the one-point input of the rejection tests.
type gridRejectSetup struct {
	dim       int
	typeOne   bool
	uncertain bool
	out       []Complex[float64]
	variance  []ComplexVariance[float64]
}

func (s *gridRejectSetup) run(
	coords []float64, values []Complex[float64], shape []int, eps float64, out, scratch []Complex[float64],
) error {
	moved := make([]float64, s.dim)
	for a := range moved {
		moved[a] = 0.01
	}
	sd := GridStdDev[float64]{Strengths: []Complex[float64]{{Re: 0.1, Im: 0.2}}, Points: [][]float64{moved}}
	if s.uncertain {
		return gridCallU(s.dim, s.typeOne, coords, values, shape, sd, SignPlus, eps, out, s.variance, scratch)
	}
	return gridCall(s.dim, s.typeOne, coords, values, shape, SignPlus, eps, out, scratch)
}

func gridRejects(t *testing.T, dim int, typeOne, uncertain bool) {
	t.Helper()
	s := &gridRejectSetup{dim: dim, typeOne: typeOne, uncertain: uncertain,
		variance: []ComplexVariance[float64]{{Re: 19, Im: 20, Covariance: 21}}}
	shape, ones := make([]int, dim), make([]float64, dim)
	for a := range shape {
		shape[a], ones[a] = 1, 0.1
	}
	nan := make([]float64, dim)
	for a := range nan {
		nan[a] = math.NaN()
	}
	values := []Complex[float64]{{Re: 0.2, Im: 0.3}}
	valuesName := "modes"
	if typeOne {
		valuesName = "strengths"
	}
	out := []Complex[float64]{{Re: 17, Im: 18}}
	scratch := gridScratch(t, shape, 1e-6)
	cases := []struct {
		name   string
		coords []float64
		values []Complex[float64]
		shape  []int
		eps    float64
		out    []Complex[float64]
		work   []Complex[float64]
	}{
		{"points", nan, values, shape, 1e-6, out, scratch},
		{valuesName, ones, nil, shape, 1e-6, out, scratch},
		{"shape", ones, values, make([]int, dim), 1e-6, out, scratch},
		{"eps", ones, values, shape, math.NaN(), out, scratch},
		{"eps", ones, values, shape, 1e-15, out, scratch},
		{"out", ones, values, shape, 1e-6, nil, scratch},
		{"scratch", ones, values, shape, 1e-6, out, nil},
	}
	for _, c := range cases {
		named(t, s.run(c.coords, c.values, c.shape, c.eps, c.out, c.work), c.name)
	}
	if out[0] != (Complex[float64]{Re: 17, Im: 18}) || s.variance[0].Re != 19 {
		t.Errorf("outputs changed: %v %v", out, s.variance)
	}
}

func TestNufft12dRejectsInvalidInputs(t *testing.T)  { gridRejects(t, 2, true, false) }
func TestNufft12dURejectsInvalidInputs(t *testing.T) { gridRejects(t, 2, true, true) }
func TestNufft22dRejectsInvalidInputs(t *testing.T)  { gridRejects(t, 2, false, false) }
func TestNufft22dURejectsInvalidInputs(t *testing.T) { gridRejects(t, 2, false, true) }
func TestNufft13dRejectsInvalidInputs(t *testing.T)  { gridRejects(t, 3, true, false) }
func TestNufft13dURejectsInvalidInputs(t *testing.T) { gridRejects(t, 3, true, true) }
func TestNufft23dRejectsInvalidInputs(t *testing.T)  { gridRejects(t, 3, false, false) }
func TestNufft23dURejectsInvalidInputs(t *testing.T) { gridRejects(t, 3, false, true) }

func gridRejectsUncertainties(t *testing.T, dim int, typeOne bool) {
	t.Helper()
	shape, coords := make([]int, dim), make([]float64, dim)
	for a := range shape {
		shape[a], coords[a] = 1, 0.1
	}
	out := []Complex[float64]{{Re: 17, Im: 18}}
	scratch := gridScratch(t, shape, 1e-6)
	zeroPoint := func() []float64 { return make([]float64, dim) }
	call := func(strengths []Complex[float64], points [][]float64, variance []ComplexVariance[float64]) error {
		sd := GridStdDev[float64]{Strengths: strengths, Points: points}
		return gridCallU(dim, typeOne, coords, []Complex[float64]{{Re: 0.2, Im: 0.3}}, shape, sd,
			SignPlus, 1e-6, out, variance, scratch)
	}
	one, zero := []Complex[float64]{{}}, [][]float64{zeroPoint()}
	variance := make([]ComplexVariance[float64], 1)
	named(t, call(nil, zero, variance), "std_dev")
	named(t, call(one, nil, variance), "std_dev")
	named(t, call(make([]Complex[float64], 2), zero, variance), "std_dev")
	named(t, call(one, [][]float64{zeroPoint(), zeroPoint()}, variance), "std_dev")
	named(t, call(one, [][]float64{make([]float64, dim+1)}, variance), "std_dev")
	named(t, call(one, zero, nil), "variance")
	for _, bad := range []float64{-0.1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		named(t, call([]Complex[float64]{{Re: bad}}, zero, variance), "std_dev")
		named(t, call([]Complex[float64]{{Im: bad}}, zero, variance), "std_dev")
		for axis := 0; axis < dim; axis++ {
			moved := zeroPoint()
			moved[axis] = bad
			named(t, call(one, [][]float64{moved}, variance), "std_dev")
		}
	}
	if out[0] != (Complex[float64]{Re: 17, Im: 18}) {
		t.Errorf("out changed: %v", out)
	}
}

func TestNufft12dURejectsInvalidUncertainties(t *testing.T) { gridRejectsUncertainties(t, 2, true) }
func TestNufft22dURejectsInvalidUncertainties(t *testing.T) { gridRejectsUncertainties(t, 2, false) }
func TestNufft13dURejectsInvalidUncertainties(t *testing.T) { gridRejectsUncertainties(t, 3, true) }
func TestNufft23dURejectsInvalidUncertainties(t *testing.T) { gridRejectsUncertainties(t, 3, false) }

func TestNufft13dUEmptyPointsAndLargeFinitePositions(t *testing.T) {
	shape := [3]int{1, 1, 1}
	scratch := gridScratch(t, shape[:], 1e-9)
	out := []Complex[float64]{{Re: 5, Im: 6}}
	variance := make([]ComplexVariance[float64], 1)
	must(t, Nufft13dU(nil, nil, shape, GridStdDev[float64]{}, SignMinus, 1e-9, out, variance, scratch))
	if out[0] != (Complex[float64]{}) || variance[0] != (ComplexVariance[float64]{}) {
		t.Errorf("empty input: %v %v", out, variance)
	}
	sd := GridStdDev[float64]{Strengths: []Complex[float64]{{}}}
	must(t, Nufft23dU(nil, []Complex[float64]{{}}, shape, sd, SignPlus, 1e-9, nil, nil, scratch))
	must(t, Nufft13d([][3]float64{{math.MaxFloat64, -math.MaxFloat64, 0}}, []Complex[float64]{{Re: 2}},
		shape, SignPlus, 1e-9, out, scratch))
	if math.Abs(out[0].Re-2) >= 1e-8 {
		t.Errorf("large positions: %v", out[0])
	}
}

func TestNufft12dNufftGridScratchLenErrorsMatchRust(t *testing.T) {
	big := math.MaxInt
	for _, c := range []struct {
		shape []int
		eps   float64
		kind  string
		name  string
	}{
		{[]int{big, big, big}, 1e-6, "overflow", ""},
		{[]int{big, big}, 1e-6, "overflow", ""},
		{[]int{1}, 1e-6, "invalid", "shape"},
		{[]int{1, 1, 1, 1}, 1e-6, "invalid", "shape"},
		{[]int{3, 0}, 1e-6, "invalid", "shape"},
		{[]int{3, 4}, math.NaN(), "invalid", "eps"},
		{[]int{3, 4}, 1e-15, "invalid", "eps"},
		{[]int{3, 4}, 0.5, "invalid", "eps"},
	} {
		_, err := NufftGridScratchLen(c.shape, c.eps)
		var ii *InvalidInputError
		var ov *OverflowError
		switch {
		case c.kind == "overflow" && errors.As(err, &ov):
			if ov.Function != "nufft_grid_scratch_len" {
				t.Errorf("%v: function %q", c.shape, ov.Function)
			}
		case c.kind == "invalid" && errors.As(err, &ii):
			if ii.Name != c.name {
				t.Errorf("%v: name %q, expected %q", c.shape, ii.Name, c.name)
			}
		default:
			t.Errorf("%v eps %v: error %v, expected %s %s", c.shape, c.eps, err, c.kind, c.name)
		}
	}
	n, err := NufftGridScratchLen([]int{3, 4}, 1e-9)
	if err != nil || n <= 12 {
		t.Errorf("scratch %d %v", n, err)
	}
}
