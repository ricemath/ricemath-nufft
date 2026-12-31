package nufft

// Tests of targets.go: the Go form of tests/targets.rs, and the test that
// every public Rust function has a Go function.

import (
	"io/fs"
	"math"
	"os"
	"reflect"
	"regexp"
	"slices"
	"sort"
	"strconv"
	"strings"
	"testing"
)

// t3Coordinates cuts a flat list into points of dim values.
func t3Coordinates[T Float](values []T, dim int) [][]T {
	out := make([][]T, 0, len(values)/dim)
	for i := 0; i+dim <= len(values); i += dim {
		out = append(out, values[i:i+dim])
	}
	return out
}

// t3ReplayRows replays the rows of type3_<dim>d.
func t3ReplayRows[T Float](t *testing.T, dim int, eps T) {
	t.Helper()
	tol := func(r row, _ float64) float64 {
		scale, err := strconv.ParseFloat(r.Scale, 64)
		if err != nil {
			return math.NaN()
		}
		return 10 * float64(eps) * scale
	}
	name := "type3_" + strconv.Itoa(dim) + "d"
	rep := replayFloats(t, name, tol, func(r row) ([]T, error) {
		targets := t3Coordinates(reals[T](t, r.Args[1]), dim)
		points := t3Coordinates(reals[T](t, r.Args[2]), dim)
		strengths := complexes[T](t, r.Args[3])
		size, err := Nufft3ScratchLen(points, targets, eps)
		if err != nil {
			return nil, err
		}
		out := make([]Complex[T], len(targets))
		err = Nufft3(points, strengths, targets, planSign(r.Args[0]), eps, out, make([]Complex[T], size))
		return flat(out), err
	})
	t.Logf("%s %T eps %v: %+v", name, eps, eps, rep)
}

func TestNufft3Fixtures1D(t *testing.T) {
	t3ReplayRows(t, 1, 1e-12)
	t3ReplayRows[float32](t, 1, 1e-5)
}

func TestNufft3Fixtures2D(t *testing.T) {
	t3ReplayRows(t, 2, 1e-12)
	t3ReplayRows[float32](t, 2, 1e-5)
}

func TestNufft3Fixtures3D(t *testing.T) {
	t3ReplayRows(t, 3, 1e-12)
	t3ReplayRows[float32](t, 3, 1e-5)
}

// t3Direct is the defining sum of the type 3 transform.
func t3Direct[T Float](points [][]T, strengths []Complex[T], targets [][]T, sign Sign) []Complex[T] {
	out := make([]Complex[T], len(targets))
	for k, s := range targets {
		var sum Complex[T]
		for j, p := range points {
			sn, cs := math.Sincos(t3Dot(p, s))
			if sign != SignPlus {
				sn = -sn
			}
			sum = sum.Add(strengths[j].Mul(NewComplex(fromF64[T](cs), fromF64[T](sn))))
		}
		out[k] = sum
	}
	return out
}

// t3Fill makes count points of dim values: spread * random + offset.
func t3Fill[T Float](seed *uint32, count, dim int, spread, offset float64) [][]T {
	out := make([][]T, count)
	for i := range out {
		out[i] = make([]T, dim)
		for a := range out[i] {
			out[i][a] = fromF64[T](spread*lcg(seed) + offset)
		}
	}
	return out
}

func t3Strengths[T Float](seed *uint32, count int) []Complex[T] {
	out := make([]Complex[T], count)
	for i := range out {
		re := lcg(seed)
		out[i] = NewComplex(fromF64[T](re), fromF64[T](lcg(seed)))
	}
	return out
}

func t3Property[T Float](t *testing.T, dim int, eps T, count, targetCount int, offset float64) {
	t.Helper()
	seed := uint32(183)
	points := t3Fill[T](&seed, count, dim, 0.3, offset)
	targets := t3Fill[T](&seed, targetCount, dim, 0.7, -offset)
	strengths := t3Strengths[T](&seed, count)
	size, err := Nufft3ScratchLen(points, targets, eps)
	must(t, err)
	scratch, out := make([]Complex[T], size), make([]Complex[T], targetCount)
	for _, sign := range []Sign{SignPlus, SignMinus} {
		must(t, Nufft3(points, strengths, targets, sign, eps, out, scratch))
		expected := t3Direct(points, strengths, targets, sign)
		var errSum, norm float64
		for i, a := range out {
			b := expected[i]
			errSum += sq(float64(a.Re)-float64(b.Re)) + sq(float64(a.Im)-float64(b.Im))
			norm += sq(float64(b.Re)) + sq(float64(b.Im))
		}
		if math.Sqrt(errSum) > 10*float64(eps)*math.Sqrt(norm) {
			t.Errorf("D=%d eps=%v relative=%v", dim, eps, math.Sqrt(errSum/norm))
		}
	}
}

func TestNufft3RandomFast1D(t *testing.T) {
	for _, eps := range []float64{0.1, 1e-6, 1e-12} {
		t3Property(t, 1, eps, 67, 65, 10.0)
	}
	t3Property[float32](t, 1, 1e-5, 67, 65, 10.0)
}

func TestNufft3RandomFast2D(t *testing.T) {
	for _, eps := range []float64{0.1, 1e-6, 1e-12} {
		t3Property(t, 2, eps, 67, 65, 1.0)
	}
	t3Property[float32](t, 2, 1e-5, 67, 65, 1.0)
}

func TestNufft3RandomFast3D(t *testing.T) {
	t3Property(t, 3, 1e-12, 67, 65, 1.0)
	t3Property[float32](t, 3, 1e-5, 67, 65, 1.0)
}

// t3ReferenceVariance is the variance by the direct sum of the first
// derivative.
func t3ReferenceVariance[T Float](
	points [][]T, strengths []Complex[T], targets [][]T, stdDev GridStdDev[T], sign Sign,
) []ComplexVariance[float64] {
	out := make([]ComplexVariance[float64], len(targets))
	for k, s := range targets {
		var v ComplexVariance[float64]
		for j, p := range points {
			sn, cs := math.Sincos(t3Dot(p, s))
			if sign == SignMinus {
				sn = -sn
			}
			sigma := t3Deviation(stdDev.Strengths, j)
			a, b := sq(float64(sigma.Re)), sq(float64(sigma.Im))
			v.Re += cs*cs*a + sn*sn*b
			v.Im += sn*sn*a + cs*cs*b
			v.Covariance += cs * sn * (a - b)
			c := strengths[j]
			re := float64(c.Re)*cs - float64(c.Im)*sn
			im := float64(c.Re)*sn + float64(c.Im)*cs
			for a, frequency := range s {
				scale := sq(float64(frequency) * float64(t3Deviation(stdDev.Points, j)[a]))
				v.Re += im * im * scale
				v.Im += re * re * scale
				v.Covariance -= re * im * scale
			}
		}
		out[k] = v
	}
	return out
}

// t3ZeroUncertainty checks that exact inputs give a zero variance.
func t3ZeroUncertainty[T Float](t *testing.T, points [][]T, strengths []Complex[T], targets [][]T, eps T, scratch []Complex[T]) {
	t.Helper()
	count, dim := len(points), len(points[0])
	out, variance := make([]Complex[T], len(targets)), make([]ComplexVariance[T], len(targets))
	zeros := make([][]T, count)
	for i := range zeros {
		zeros[i] = make([]T, dim)
	}
	for _, stdDev := range []GridStdDev[T]{
		{Strengths: []Complex[T]{{}}, Points: [][]T{make([]T, dim)}},
		{Strengths: make([]Complex[T], count), Points: zeros},
	} {
		must(t, Nufft3U(points, strengths, targets, stdDev, SignPlus, eps, out, variance, scratch))
		for _, v := range variance {
			if v != (ComplexVariance[T]{}) {
				t.Fatalf("variance %v is not zero", v)
			}
		}
	}
}

func t3Uncertainty[T Float](t *testing.T, dim int, eps T, count, targetCount int) {
	t.Helper()
	seed := uint32(617)
	spread := 1.0
	if dim == 3 {
		spread = 0.1
	}
	points := t3Fill[T](&seed, count, dim, spread, 0.3)
	targets := t3Fill[T](&seed, targetCount, dim, spread, -0.2)
	strengths := t3Strengths[T](&seed, count)
	sigmas := make([]Complex[T], count)
	for i := range sigmas {
		re := 0.1 * math.Abs(lcg(&seed))
		sigmas[i] = NewComplex(fromF64[T](re), fromF64[T](0.2*math.Abs(lcg(&seed))))
	}
	positions := make([][]T, count)
	for i := range positions {
		positions[i] = make([]T, dim)
		for a := range positions[i] {
			positions[i][a] = fromF64[T](0.01 * math.Abs(lcg(&seed)))
		}
	}
	size, err := Nufft3ScratchLen(points, targets, eps)
	must(t, err)
	scratch := make([]Complex[T], size)
	out, plain := make([]Complex[T], targetCount), make([]Complex[T], targetCount)
	variance := make([]ComplexVariance[T], targetCount)
	signs := []Sign{SignPlus, SignMinus}
	if dim == 3 {
		signs = signs[:1]
	}
	stdDev := GridStdDev[T]{Strengths: sigmas, Points: positions}
	for _, sign := range signs {
		must(t, Nufft3(points, strengths, targets, sign, eps, plain, scratch))
		must(t, Nufft3U(points, strengths, targets, stdDev, sign, eps, out, variance, scratch))
		sameBits(t, out, plain)
		for k, ref := range t3ReferenceVariance(points, strengths, targets, stdDev, sign) {
			a := variance[k]
			pairs := [][2]float64{{float64(a.Re), ref.Re}, {float64(a.Im), ref.Im}, {float64(a.Covariance), ref.Covariance}}
			for _, p := range pairs {
				if !(math.Abs(p[0]-p[1]) < 10*float64(eps)*math.Max(math.Abs(p[1]), 1)) {
					t.Errorf("D=%d %v != %v", dim, p[0], p[1])
				}
			}
		}
	}
	if dim != 3 {
		t3ZeroUncertainty(t, points, strengths, targets, eps, scratch)
	}
}

func TestNufft3UncertaintyDirectAllDimensions(t *testing.T) {
	for dim := 1; dim <= 3; dim++ {
		t3Uncertainty(t, dim, 1e-12, 13, 11)
		t3Uncertainty[float32](t, dim, 1e-5, 13, 11)
	}
}

func TestNufft3UncertaintyFast1D(t *testing.T) {
	t3Uncertainty(t, 1, 1e-12, 67, 65)
	t3Uncertainty[float32](t, 1, 1e-5, 67, 65)
}

func TestNufft3UncertaintyFast2D(t *testing.T) {
	t3Uncertainty(t, 2, 1e-12, 67, 65)
	t3Uncertainty[float32](t, 2, 1e-5, 67, 65)
}

func TestNufft3UncertaintyFast3D(t *testing.T) {
	t3Uncertainty[float32](t, 3, 1e-5, 67, 65)
}

func TestNufft3InputErrorsAndUnchangedBuffers(t *testing.T) {
	points, targets := [][]float64{{0.5}}, [][]float64{{0.3}}
	strengths := []Complex[float64]{NewComplex(1.0, 2.0)}
	size, err := Nufft3ScratchLen(points, targets, 1e-9)
	must(t, err)
	scratch := make([]Complex[float64], size)
	sentinel := NewComplex(23.0, 17.0)
	out := []Complex[float64]{sentinel}
	named(t, Nufft3(points, strengths, targets, SignPlus, 1e-9, nil, scratch), "out")
	named(t, Nufft3(points, strengths, targets, SignPlus, 1e-9, out, nil), "scratch")
	call := func(p [][]float64, c []Complex[float64], s [][]float64, eps float64) error {
		return Nufft3(p, c, s, SignPlus, eps, out, scratch)
	}
	named(t, call(points, nil, targets, 1e-9), "strengths")
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		named(t, call([][]float64{{bad}}, strengths, targets, 1e-9), "points")
		named(t, call(points, []Complex[float64]{NewComplex(bad, 0)}, targets, 1e-9), "strengths")
		named(t, call(points, strengths, [][]float64{{bad}}, 1e-9), "targets")
	}
	for _, eps := range []float64{0, -1, 0.2, 1e-13, math.NaN(), math.Inf(1)} {
		named(t, call(points, strengths, targets, eps), "eps")
	}
	big := func(n int, v float64) [][]float64 {
		low, high := make([]float64, n), make([]float64, n)
		for i := range low {
			low[i], high[i] = -v, v
		}
		return [][]float64{low, high}
	}
	cases := []struct {
		points, targets [][]float64
		name            string
	}{
		{[][]float64{{}}, [][]float64{{}}, "points"},
		{[][]float64{make([]float64, 4)}, [][]float64{make([]float64, 4)}, "points"},
		{big(1, 1e12), big(1, 1e12), "targets"},
		{big(3, 100), big(3, 100), "targets"},
		{[][]float64{{math.MaxFloat64}}, [][]float64{{math.MaxFloat64}}, "targets"},
	}
	for _, c := range cases {
		_, err := Nufft3ScratchLen(c.points, c.targets, 1e-9)
		named(t, err, c.name)
	}
	if out[0] != sentinel {
		t.Fatalf("out changed: %v", out)
	}
}

func TestNufft3UStdDevErrorsLeaveBothOutputsUnchanged(t *testing.T) {
	points := [][]float64{{0.3}}
	strengths := []Complex[float64]{NewComplex(1.0, 2.0)}
	size, err := Nufft3ScratchLen(points, points, 1e-9)
	must(t, err)
	scratch := make([]Complex[float64], size)
	out := []Complex[float64]{NewComplex(3.0, 4.0)}
	variance := []ComplexVariance[float64]{{Re: 5, Im: 6, Covariance: 7}}
	call := func(stdDev GridStdDev[float64]) error {
		return Nufft3U(points, strengths, points, stdDev, SignPlus, 1e-9, out, variance, scratch)
	}
	zero := []Complex[float64]{{}}
	for _, bad := range []float64{-0.1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		named(t, call(GridStdDev[float64]{Strengths: []Complex[float64]{NewComplex(bad, 0)}, Points: [][]float64{{0}}}), "std_dev")
		named(t, call(GridStdDev[float64]{Strengths: []Complex[float64]{NewComplex(0, bad)}, Points: [][]float64{{0}}}), "std_dev")
		named(t, call(GridStdDev[float64]{Strengths: zero, Points: [][]float64{{bad}}}), "std_dev")
	}
	for _, std := range []GridStdDev[float64]{
		{Strengths: nil, Points: [][]float64{{0}}},
		{Strengths: make([]Complex[float64], 2), Points: [][]float64{{0}}},
		{Strengths: zero, Points: nil},
		{Strengths: zero, Points: [][]float64{{0}, {0}}},
		{Strengths: zero, Points: [][]float64{{0, 0}}},
	} {
		named(t, call(std), "std_dev")
	}
	good := GridStdDev[float64]{Strengths: zero, Points: [][]float64{{0}}}
	named(t, Nufft3U(points, strengths, points, good, SignPlus, 1e-9, out, nil, scratch), "variance")
	if out[0] != NewComplex(3.0, 4.0) || variance[0] != (ComplexVariance[float64]{Re: 5, Im: 6, Covariance: 7}) {
		t.Fatalf("outputs changed: %v %v", out, variance)
	}
}

func TestNufft3EmptyRepeatedAndDegenerateRanges(t *testing.T) {
	repeat := func(v float64, n int) [][]float64 {
		out := make([][]float64, n)
		for i := range out {
			out[i] = []float64{v}
		}
		return out
	}
	cases := [][2][][]float64{
		{nil, {{0.0}}},
		{{{0.0}}, nil},
		{nil, nil},
		{repeat(7, 67), repeat(3, 65)},
		{repeat(1e-200, 67), repeat(1e-200, 65)},
	}
	for i, c := range cases {
		points, targets := c[0], c[1]
		strengths := slices.Repeat([]Complex[float64]{NewComplex(0.2, -0.1)}, len(points))
		out := make([]Complex[float64], len(targets))
		size, err := Nufft3ScratchLen(points, targets, 1e-12)
		must(t, err)
		must(t, Nufft3(points, strengths, targets, SignPlus, 1e-12, out, make([]Complex[float64], size)))
		for k, b := range t3Direct(points, strengths, targets, SignPlus) {
			if math.Hypot(out[k].Re-b.Re, out[k].Im-b.Im) >= 1e-10 {
				t.Errorf("case %d target %d: %v and %v", i, k, out[k], b)
			}
		}
	}
	small, err := Nufft3ScratchLen([][]float64{{-0.1}, {0.1}}, [][]float64{{-0.1}, {0.1}}, 1e-9)
	must(t, err)
	large, err := Nufft3ScratchLen([][]float64{{-10.0}, {10.0}}, [][]float64{{-10.0}, {10.0}}, 1e-9)
	must(t, err)
	if large <= small {
		t.Errorf("scratch %d for a large range is not above %d", large, small)
	}
}

func TestNufft3UPositionUncertaintyMonteCarloFixedSeed(t *testing.T) {
	points := [][]float64{{0.3, -0.4}, {-0.8, 0.1}}
	targets := [][]float64{{0.7, -1.2}}
	strengths := []Complex[float64]{NewComplex(0.8, -0.2), NewComplex(-0.3, 0.6)}
	stdDev := GridStdDev[float64]{Strengths: []Complex[float64]{{}}, Points: [][]float64{{0.0001, 0.0002}}}
	size, err := Nufft3ScratchLen(points, targets, 1e-12)
	must(t, err)
	out, variance := make([]Complex[float64], 1), make([]ComplexVariance[float64], 1)
	must(t, Nufft3U(points, strengths, targets, stdDev, SignMinus, 1e-12, out, variance, make([]Complex[float64], size)))
	seed := uint32(881)
	var mean Complex[float64]
	var observed ComplexVariance[float64]
	const samples = 40000
	for i := 0; i < samples; i++ {
		moved := make([][]float64, len(points))
		for j, p := range points {
			moved[j] = make([]float64, len(p))
			for a := range p {
				moved[j][a] = p[a] + math.Sqrt(3)*lcg(&seed)*stdDev.Points[0][a]
			}
		}
		delta := t3Direct(moved, strengths, targets, SignMinus)[0].Sub(out[0])
		mean = mean.Add(delta)
		observed.Re += delta.Re * delta.Re
		observed.Im += delta.Im * delta.Im
		observed.Covariance += delta.Re * delta.Im
	}
	n := float64(samples)
	observed.Re = observed.Re/n - sq(mean.Re/n)
	observed.Im = observed.Im/n - sq(mean.Im/n)
	observed.Covariance = observed.Covariance/n - mean.Re*mean.Im/(n*n)
	for _, p := range [][2]float64{{observed.Re, variance[0].Re}, {observed.Im, variance[0].Im}, {observed.Covariance, variance[0].Covariance}} {
		if !(math.Abs(p[0]-p[1]) <= 0.04*math.Abs(p[1])) {
			t.Errorf("observed %v, computed %v", p[0], p[1])
		}
	}
}

// publicRustFunctions gives the hand-written function names of the pub use
// lines of src/lib.rs: the names that start with a lower case letter.
func publicRustFunctions(t *testing.T) []string {
	t.Helper()
	text, err := os.ReadFile("../src/lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	generatedFS := os.DirFS("../src/generated")
	paths, err := fs.Glob(generatedFS, "*.rs")
	if err != nil {
		t.Fatal(err)
	}
	var generated strings.Builder
	for _, path := range paths {
		code, err := fs.ReadFile(generatedFS, path)
		if err != nil {
			t.Fatal(err)
		}
		generated.Write(code)
		generated.WriteByte('\n')
	}
	return rustFunctionNames(string(text), generated.String())
}

// rustFunctionNames excludes only number forms declared in generated code.
func rustFunctionNames(text, generated string) []string {
	generatedNames := make(map[string]bool)
	for _, match := range regexp.MustCompile(`\bpub fn ([A-Za-z_][A-Za-z0-9_]*(?:_f32|_ratio))\b`).FindAllStringSubmatch(generated, -1) {
		generatedNames[match[1]] = true
	}
	var names []string
	for _, use := range regexp.MustCompile(`(?s)pub use [^;]*;`).FindAllString(text, -1) {
		for _, word := range regexp.MustCompile(`[A-Za-z_][A-Za-z0-9_]*`).FindAllString(strings.TrimPrefix(use, "pub use"), -1) {
			if word[0] >= 'a' && word[0] <= 'z' && !slices.Contains(names, word) {
				names = append(names, word)
			}
		}
	}
	// The module names are the first word of a path, not functions.
	modules := []string{"complex", "error", "number", "float", "nudft", "uncertainty", "line", "grid", "plan", "targets"}
	return slices.DeleteFunc(names, func(n string) bool {
		return slices.Contains(modules, n) || generatedNames[n]
	})
}

func TestRustFunctionNames(t *testing.T) {
	text := `pub use line::{nufft1, nufft1_u, nufft1_f32, nufft1_ratio,
        manual_f32, manual_ratio, ManualType};`
	generated := `pub fn nufft1_f32() {} pub fn nufft1_ratio() {}
        pub fn nufft1_u() {}`
	want := []string{"nufft1", "nufft1_u", "manual_f32", "manual_ratio"}
	if got := rustFunctionNames(text, generated); !slices.Equal(got, want) {
		t.Errorf("Rust functions %v, want %v", got, want)
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	goFunctions := map[string]any{
		"polar":                  NewPolar[float64],
		"nudft1_direct":          Nudft1Direct[float64],
		"nudft1_direct_u":        Nudft1DirectU[float64],
		"nudft2_direct":          Nudft2Direct[float64],
		"nufft_scratch_len":      ScratchLen[float64],
		"nufft1":                 Nufft1[float64],
		"nufft1_u":               Nufft1U[float64],
		"nufft2":                 Nufft2[float64],
		"nufft2_u":               Nufft2U[float64],
		"nufft_grid_scratch_len": GridScratchLen[float64],
		"nufft1_2d":              Nufft12d[float64],
		"nufft1_2d_u":            Nufft12dU[float64],
		"nufft1_3d":              Nufft13d[float64],
		"nufft1_3d_u":            Nufft13dU[float64],
		"nufft2_2d":              Nufft22d[float64],
		"nufft2_2d_u":            Nufft22dU[float64],
		"nufft2_3d":              Nufft23d[float64],
		"nufft2_3d_u":            Nufft23dU[float64],
		"nufft1_batch":           Nufft1Batch[float64],
		"nufft1_batch_u":         Nufft1BatchU[float64],
		"nufft2_batch":           Nufft2Batch[float64],
		"nufft2_batch_u":         Nufft2BatchU[float64],
		"nufft3":                 Nufft3[float64],
		"nufft3_scratch_len":     Nufft3ScratchLen[float64],
		"nufft3_u":               Nufft3U[float64],
	}
	if len(goFunctions) != 25 {
		t.Fatalf("the map has %d names, expected 25", len(goFunctions))
	}
	for name, f := range goFunctions {
		if v := reflect.ValueOf(f); v.Kind() != reflect.Func || v.IsNil() {
			t.Errorf("%s is not a function", name)
		}
	}
	rust := publicRustFunctions(t)
	want := make([]string, 0, len(goFunctions))
	for name := range goFunctions {
		want = append(want, name)
	}
	sort.Strings(rust)
	sort.Strings(want)
	if !slices.Equal(rust, want) {
		t.Errorf("Rust functions %v, Go functions %v", rust, want)
	}
}

// TestFreshOracle replays the generated fresh 1D points in both precisions.
func TestFreshOracle(t *testing.T) {
	text, err := os.ReadFile("../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, line := range strings.Split(strings.TrimSpace(string(text)), "\n")[2:] {
		c := strings.Split(line, "\t")
		if c[0] != "type1_1d" && c[0] != "type2_1d" {
			continue
		}
		freshRow[float64](t, c, 1e-12)
		freshRow[float32](t, c, 1e-5)
		count++
	}
	if count == 0 {
		t.Fatal("no fresh 1D rows")
	}
}

func freshFloats[T Float](t *testing.T, s string) []T {
	t.Helper()
	var out []T
	for _, item := range strings.Split(s, ",") {
		if item == "" {
			continue
		}
		v, err := strconv.ParseFloat(item, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, T(v))
	}
	return out
}

func freshRow[T Float](t *testing.T, c []string, eps T) {
	t.Helper()
	scale, err := strconv.ParseFloat(c[7], 64)
	if err != nil {
		scale = 1
	}
	limit := 10 * float64(eps) * scale
	size, _ := strconv.Atoi(c[2])
	points, flat := freshFloats[T](t, c[3]), freshFloats[T](t, c[4])
	values := make([]Complex[T], len(flat)/2)
	for i := range values {
		values[i] = NewComplex(flat[2*i], flat[2*i+1])
	}
	sign := SignMinus
	if c[1] == "1" {
		sign = SignPlus
	}
	n, run := size, Nufft1[T]
	if c[0] == "type2_1d" {
		n, run = len(points), Nufft2[T]
	}
	scratch, err := ScratchLen(size, eps)
	if err != nil {
		t.Fatal(err)
	}
	out := make([]Complex[T], n)
	if err := run(points, values, sign, eps, out, make([]Complex[T], scratch)); err != nil {
		t.Fatal(err)
	}
	want := freshFloats[float64](t, c[6])
	if len(want) != 2*n {
		t.Fatalf("%s: length %d, want %d", c[0], 2*n, len(want))
	}
	for i, g := range out {
		if math.Abs(float64(g.Re)-want[2*i]) > limit || math.Abs(float64(g.Im)-want[2*i+1]) > limit {
			t.Errorf("%s item %d: %v, want %v %v, limit %v", c[0], i, g, want[2*i], want[2*i+1], limit)
		}
	}
}
