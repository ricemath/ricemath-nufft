//go:build cgo

package nufftcgo

// The agreement test: the cgo functions and the pure Go functions run each row
// of tests/fixtures/values.tsv. Both must pass the row check and differ by at
// most twice its tolerance. The row helpers are a short copy of
// go/replay_test.go, which a test package cannot import.

import (
	"errors"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"math"
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"sync"
	"testing"

	nufft "ricemath.com/nufft"
	"ricemath.com/nufft/internal/fixture"
)

const valuesPath = "../../tests/fixtures/values.tsv"

// row is one row of tests/fixtures/values.tsv.
type row struct {
	Args       []string
	Err, Value string
	Scale      string
}

// rowsOfFunction gives the rows of one function.
func rowsOfFunction(t testing.TB, function string) []row {
	t.Helper()
	tab, err := fixture.Read(valuesPath)
	if err != nil {
		t.Fatalf("fixture: %v", err)
	}
	var found []row
	for _, c := range tab.Rows {
		if c[0] == function {
			found = append(found, row{Args: strings.Split(c[1], ";"), Err: c[2], Value: c[3], Scale: c[4]})
		}
	}
	if len(found) == 0 {
		t.Fatalf("no fixture rows for %s", function)
	}
	return found
}

// list gives the numbers of a list with commas.
func list(t testing.TB, text string) []float64 {
	t.Helper()
	var out []float64
	for _, item := range strings.Split(text, ",") {
		if item == "" {
			continue
		}
		v, err := strconv.ParseFloat(item, 64)
		if err != nil {
			t.Fatalf("list %q: %v", text, err)
		}
		out = append(out, v)
	}
	return out
}

func reals[T nufft.Float](t testing.TB, text string) []T {
	t.Helper()
	parts := list(t, text)
	out := make([]T, len(parts))
	for i, p := range parts {
		out[i] = T(p)
	}
	return out
}

func complexes[T nufft.Float](t testing.TB, text string) []cx[T] {
	t.Helper()
	parts := reals[T](t, text)
	out := make([]cx[T], 0, len(parts)/2)
	for i := 0; i+1 < len(parts); i += 2 {
		out = append(out, nufft.NewComplex(parts[i], parts[i+1]))
	}
	return out
}

func atoi(t testing.TB, s string) int {
	t.Helper()
	n, err := strconv.Atoi(s)
	if err != nil {
		t.Fatal(err)
	}
	return n
}

func signOf(arg string) nufft.Sign {
	if arg == "1" {
		return nufft.SignPlus
	}
	return nufft.SignMinus
}

func flatC[T nufft.Float](v []cx[T]) []T {
	out := make([]T, 0, 2*len(v))
	for _, c := range v {
		out = append(out, c.Re, c.Im)
	}
	return out
}

func flatV[T nufft.Float](v []cvar[T]) []T {
	out := make([]T, 0, 3*len(v))
	for _, c := range v {
		out = append(out, c.Re, c.Im, c.Covariance)
	}
	return out
}

// tolerance is a limit of a row.
type tolerance func(r row, expected float64) float64

// scaled is factor * unit * scale, the limit of the replay of the Go package.
func scaled(factor, unit float64) tolerance {
	return func(r row, _ float64) float64 {
		scale, err := strconv.ParseFloat(r.Scale, 64)
		if err != nil {
			return math.NaN()
		}
		return factor * unit * scale
	}
}

// errorMatches reports whether err has the kind (and the input name) of spec.
func errorMatches(err error, spec string) bool {
	kind, name, _ := strings.Cut(spec, ":")
	kinds := map[string]error{
		"invalid_input": nufft.ErrInvalidInput, "length": nufft.ErrLength, "overflow": nufft.ErrOverflow,
	}
	want, ok := kinds[kind]
	if err == nil || !ok || !errors.Is(err, want) {
		return false
	}
	var ii *nufft.InvalidInputError
	var le *nufft.LengthError
	switch {
	case name == "":
		return true
	case errors.As(err, &ii):
		return ii.Name == name
	case errors.As(err, &le):
		return le.Name == name
	}
	return false
}

// rowCheck is the row check of the replay helper: the numbers agree with the
// value of the row within the limit.
func rowCheck(r row, got []float64, tol tolerance) string {
	var expected []float64
	for _, item := range strings.Split(r.Value, ",") {
		if item == "" {
			continue
		}
		v, err := strconv.ParseFloat(item, 64)
		if err != nil {
			return fmt.Sprintf("value %q: %v", r.Value, err)
		}
		expected = append(expected, v)
	}
	if len(expected) != len(got) {
		return fmt.Sprintf("length %d, expected %d", len(got), len(expected))
	}
	for i, e := range expected {
		if limit := tol(r, e); !(math.Abs(got[i]-e) <= limit) {
			return fmt.Sprintf("%v %v limit %v", got[i], e, limit)
		}
	}
	return ""
}

func asFloat64[T nufft.Float](v []T) []float64 {
	out := make([]float64, len(v))
	for i, x := range v {
		out[i] = float64(x)
	}
	return out
}

// agree runs each row of function with the pure Go code (useC false) and with
// the cgo code (useC true), and checks that they agree. It returns the number
// of rows and of rows with equal bits.
func agreeN[T nufft.Float](
	t *testing.T, function string, limit int, tol tolerance, run func(r row, useC bool) ([]T, error),
) (rows, same int) {
	t.Helper()
	all := rowsOfFunction(t, function)
	if limit > 0 && len(all) > limit {
		all = all[:limit]
	}
	for n, r := range all {
		g, gerr := run(r, false)
		c, cerr := run(r, true)
		if r.Err != "" {
			if !errorMatches(gerr, r.Err) || !errorMatches(cerr, r.Err) {
				t.Errorf("%s row %d: errors go %v, cgo %v, expected %s", function, n, gerr, cerr, r.Err)
			}
			continue
		}
		if gerr != nil || cerr != nil {
			t.Errorf("%s row %d: errors go %v, cgo %v", function, n, gerr, cerr)
			continue
		}
		gf, cf := asFloat64(g), asFloat64(c)
		if p := rowCheck(r, gf, tol); p != "" {
			t.Errorf("%s row %d: Go %s", function, n, p)
		}
		if p := rowCheck(r, cf, tol); p != "" {
			t.Errorf("%s row %d: cgo %s", function, n, p)
		}
		equal := len(gf) == len(cf)
		for i := range gf {
			if i >= len(cf) {
				break
			}
			limit := 2 * tol(r, gf[i])
			if !(math.Abs(gf[i]-cf[i]) <= limit) {
				t.Errorf("%s row %d item %d: Go %v, cgo %v, limit %v", function, n, i, gf[i], cf[i], limit)
			}
			equal = equal && math.Float64bits(gf[i]) == math.Float64bits(cf[i])
		}
		if equal {
			same++
		}
	}
	t.Logf("%s %T: %d rows, %d with equal bits", function, T(0), len(all), same)
	return len(all), same
}

// sel gives the pure Go function or the cgo function.
func sel[F any](useC bool, g, c F) F {
	if useC {
		return c
	}
	return g
}

// pick gives the float64 or the float32 function of the cgo package for T.
func pick[F any, T nufft.Float](f64, f32 any) F {
	var zero T
	if _, is64 := any(zero).(float64); is64 {
		return f64.(F)
	}
	return f32.(F)
}

type (
	scratchFn[T nufft.Float] = func(int, T) (int, error)
	lineFn[T nufft.Float]    = func([]T, []cx[T], nufft.Sign, T, []cx[T], []cx[T]) error
	lineUFn[T nufft.Float]   = func(
		[]T, []cx[T], nufft.InputStdDev[T], nufft.Sign, T, []cx[T], []cvar[T], []cx[T]) error
	directFn[T nufft.Float]  = func([]T, []cx[T], nufft.Sign, []cx[T]) error
	directUFn[T nufft.Float] = func(
		[]T, []cx[T], nufft.InputStdDev[T], nufft.Sign, []cx[T], []cvar[T]) error
)

func scratchOf[T nufft.Float](useC bool, n int, eps T) ([]cx[T], error) {
	size, err := sel(useC, nufft.ScratchLen[T], pick[scratchFn[T], T](ScratchLen, ScratchLenF32))(n, eps)
	return make([]cx[T], size), err
}

// lineRows replays type1_1d and type2_1d with the fast and the direct sums.
func lineRows[T nufft.Float](t *testing.T, eps T) {
	t.Helper()
	unit := float64(eps)
	for _, kind := range []int{1, 2} {
		name := fmt.Sprintf("type%d_1d", kind)
		fast := nufft.Nufft1[T]
		fastC := pick[lineFn[T], T](Nufft1, Nufft1F32)
		if kind == 2 {
			fast, fastC = nufft.Nufft2[T], pick[lineFn[T], T](Nufft2, Nufft2F32)
		}
		agree(t, name, scaled(1, unit), func(r row, useC bool) ([]T, error) {
			sign, n := signOf(r.Args[0]), atoi(t, r.Args[1])
			points, values := reals[T](t, r.Args[2]), complexes[T](t, r.Args[3])
			scratch, err := scratchOf(useC, n, eps)
			if err != nil {
				return nil, err
			}
			outLen := n
			if kind == 2 {
				outLen = len(points)
			}
			out := make([]cx[T], outLen)
			err = sel(useC, fast, fastC)(points, values, sign, eps, out, scratch)
			return flatC(out), err
		})
	}
	directTol := scaled(8, math.Pow(2, -52))
	if unsafeFloat32[T]() {
		directTol = scaled(8, math.Pow(2, -23))
	}
	agree(t, "type1_1d", directTol, func(r row, useC bool) ([]T, error) {
		out := make([]cx[T], atoi(t, r.Args[1]))
		fn := sel(useC, nufft.Nudft1Direct[T], pick[directFn[T], T](Nudft1Direct, Nudft1DirectF32))
		err := fn(reals[T](t, r.Args[2]), complexes[T](t, r.Args[3]), signOf(r.Args[0]), out)
		return flatC(out), err
	})
	agree(t, "type2_1d", directTol, func(r row, useC bool) ([]T, error) {
		points := reals[T](t, r.Args[2])
		out := make([]cx[T], len(points))
		fn := sel(useC, nufft.Nudft2Direct[T], pick[directFn[T], T](Nudft2Direct, Nudft2DirectF32))
		err := fn(points, complexes[T](t, r.Args[3]), signOf(r.Args[0]), out)
		return flatC(out), err
	})
}

func unsafeFloat32[T nufft.Float]() bool { return flag[T]() == 1 }

func TestCgoAgreesWithGoOnTheLineFixtures(t *testing.T) {
	lineRows[float64](t, 1e-12)
	lineRows[float32](t, 1e-5)
}

// lineURows replays type1_1d_u (variance rows), the direct sum with
// uncertainty, and Nufft2U with zero uncertainty (value rows of type2_1d).
func lineURows[T nufft.Float](t *testing.T, eps T) {
	t.Helper()
	agree(t, "type1_1d_u", scaled(1, float64(eps)), func(r row, useC bool) ([]T, error) {
		n := atoi(t, r.Args[0])
		points, values := reals[T](t, r.Args[1]), complexes[T](t, r.Args[2])
		sd := nufft.InputStdDev[T]{Strengths: complexes[T](t, r.Args[3]), Points: reals[T](t, r.Args[4])}
		out, variance := make([]cx[T], n), make([]cvar[T], n)
		scratch, err := scratchOf(useC, 2*n+1, eps)
		if err != nil {
			return nil, err
		}
		fn := sel(useC, nufft.Nufft1U[T], pick[lineUFn[T], T](Nufft1U, Nufft1UF32))
		err = fn(points, values, sd, nufft.SignPlus, eps, out, variance, scratch)
		return flatV(variance), err
	})
	unit := math.Pow(2, -52)
	if unsafeFloat32[T]() {
		unit = math.Pow(2, -23)
	}
	agree(t, "type1_1d_u", scaled(8, unit), func(r row, useC bool) ([]T, error) {
		n := atoi(t, r.Args[0])
		sd := nufft.InputStdDev[T]{Strengths: complexes[T](t, r.Args[3]), Points: reals[T](t, r.Args[4])}
		out, variance := make([]cx[T], n), make([]cvar[T], n)
		fn := sel(useC, nufft.Nudft1DirectU[T], pick[directUFn[T], T](Nudft1DirectU, Nudft1DirectUF32))
		err := fn(reals[T](t, r.Args[1]), complexes[T](t, r.Args[2]), sd, nufft.SignPlus, out, variance)
		return flatV(variance), err
	})
	agree(t, "type2_1d", scaled(1, float64(eps)), func(r row, useC bool) ([]T, error) {
		n := atoi(t, r.Args[1])
		points := reals[T](t, r.Args[2])
		out, variance := make([]cx[T], len(points)), make([]cvar[T], len(points))
		scratch, err := scratchOf(useC, n, eps)
		if err != nil {
			return nil, err
		}
		zero := nufft.InputStdDev[T]{Strengths: []cx[T]{{}}, Points: []T{0}}
		fn := sel(useC, nufft.Nufft2U[T], pick[lineUFn[T], T](Nufft2U, Nufft2UF32))
		err = fn(points, complexes[T](t, r.Args[3]), zero, signOf(r.Args[0]), eps, out, variance, scratch)
		return flatC(out), err
	})
}

func TestCgoAgreesWithGoOnTheUncertaintyFixtures(t *testing.T) {
	lineURows[float64](t, 1e-12)
	lineURows[float32](t, 1e-5)
}

type (
	grid2Fn[T nufft.Float]  = func([][2]T, []cx[T], [2]int, nufft.Sign, T, []cx[T], []cx[T]) error
	grid3Fn[T nufft.Float]  = func([][3]T, []cx[T], [3]int, nufft.Sign, T, []cx[T], []cx[T]) error
	grid2UFn[T nufft.Float] = func(
		[][2]T, []cx[T], [2]int, nufft.GridStdDev[T], nufft.Sign, T, []cx[T], []cvar[T], []cx[T]) error
	grid3UFn[T nufft.Float] = func(
		[][3]T, []cx[T], [3]int, nufft.GridStdDev[T], nufft.Sign, T, []cx[T], []cvar[T], []cx[T]) error
	gridLenFn[T nufft.Float] = func([]int, T) (int, error)
)

func rows2[T nufft.Float](c []T) [][2]T {
	out := make([][2]T, 0, len(c)/2)
	for i := 0; i+2 <= len(c); i += 2 {
		out = append(out, [2]T(c[i:i+2]))
	}
	return out
}

func rows3[T nufft.Float](c []T) [][3]T {
	out := make([][3]T, 0, len(c)/3)
	for i := 0; i+3 <= len(c); i += 3 {
		out = append(out, [3]T(c[i:i+3]))
	}
	return out
}

// gridCall runs the grid function of dim axes and type kind, with zero
// uncertainties when u is true.
func gridCall[T nufft.Float](
	useC, u bool, dim, kind int, coords []T, values []cx[T], shape []int, sign nufft.Sign, eps T,
	out []cx[T], variance []cvar[T], scratch []cx[T],
) error {
	zero := nufft.GridStdDev[T]{Strengths: []cx[T]{{}}, Points: [][]T{make([]T, dim)}}
	switch {
	case dim == 2 && kind == 1 && !u:
		return sel(useC, nufft.Nufft12d[T], pick[grid2Fn[T], T](Nufft12d, Nufft12dF32))(
			rows2(coords), values, [2]int(shape), sign, eps, out, scratch)
	case dim == 2 && kind == 2 && !u:
		return sel(useC, nufft.Nufft22d[T], pick[grid2Fn[T], T](Nufft22d, Nufft22dF32))(
			rows2(coords), values, [2]int(shape), sign, eps, out, scratch)
	case dim == 3 && kind == 1 && !u:
		return sel(useC, nufft.Nufft13d[T], pick[grid3Fn[T], T](Nufft13d, Nufft13dF32))(
			rows3(coords), values, [3]int(shape), sign, eps, out, scratch)
	case dim == 3 && kind == 2 && !u:
		return sel(useC, nufft.Nufft23d[T], pick[grid3Fn[T], T](Nufft23d, Nufft23dF32))(
			rows3(coords), values, [3]int(shape), sign, eps, out, scratch)
	case dim == 2 && kind == 1:
		return sel(useC, nufft.Nufft12dU[T], pick[grid2UFn[T], T](Nufft12dU, Nufft12dUF32))(
			rows2(coords), values, [2]int(shape), zero, sign, eps, out, variance, scratch)
	case dim == 2:
		return sel(useC, nufft.Nufft22dU[T], pick[grid2UFn[T], T](Nufft22dU, Nufft22dUF32))(
			rows2(coords), values, [2]int(shape), zero, sign, eps, out, variance, scratch)
	case kind == 1:
		return sel(useC, nufft.Nufft13dU[T], pick[grid3UFn[T], T](Nufft13dU, Nufft13dUF32))(
			rows3(coords), values, [3]int(shape), zero, sign, eps, out, variance, scratch)
	}
	return sel(useC, nufft.Nufft23dU[T], pick[grid3UFn[T], T](Nufft23dU, Nufft23dUF32))(
		rows3(coords), values, [3]int(shape), zero, sign, eps, out, variance, scratch)
}

func gridRows[T nufft.Float](t *testing.T, eps T) {
	t.Helper()
	for _, dim := range []int{2, 3} {
		for _, kind := range []int{1, 2} {
			for _, u := range []bool{false, true} {
				name := fmt.Sprintf("type%d_%dd", kind, dim)
				agreeN(t, name, rowLimit(u), scaled(1, float64(eps)), func(r row, useC bool) ([]T, error) {
					shape := make([]int, 0, 3)
					for _, v := range list(t, r.Args[1]) {
						shape = append(shape, int(v))
					}
					coords, values := reals[T](t, r.Args[2]), complexes[T](t, r.Args[3])
					size, err := sel(useC, nufft.GridScratchLen[T], pick[gridLenFn[T], T](GridScratchLen, GridScratchLenF32))(
						shape, eps)
					if err != nil {
						return nil, err
					}
					count := 1
					for _, v := range shape {
						count *= v
					}
					if kind == 2 {
						count = len(coords) / dim
					}
					out, variance := make([]cx[T], count), make([]cvar[T], count)
					err = gridCall(useC, u, dim, kind, coords, values, shape, signOf(r.Args[0]), eps,
						out, variance, make([]cx[T], size))
					if u && err == nil {
						for _, v := range flatV(variance) {
							if v != 0 {
								t.Errorf("%s: variance %v is not zero", name, v)
							}
						}
					}
					return flatC(out), err
				})
			}
		}
	}
}

func TestCgoAgreesWithGoOnTheGridFixtures(t *testing.T) {
	gridRows[float64](t, 1e-12)
	gridRows[float32](t, 1e-5)
}

type (
	t3Fn[T nufft.Float]  = func([][]T, []cx[T], [][]T, nufft.Sign, T, []cx[T], []cx[T]) error
	t3UFn[T nufft.Float] = func(
		[][]T, []cx[T], [][]T, nufft.GridStdDev[T], nufft.Sign, T, []cx[T], []cvar[T], []cx[T]) error
	t3LenFn[T nufft.Float] = func([][]T, [][]T, T) (int, error)
)

func axes[T nufft.Float](values []T, dim int) [][]T {
	out := make([][]T, 0, len(values)/dim)
	for i := 0; i+dim <= len(values); i += dim {
		out = append(out, values[i:i+dim])
	}
	return out
}

func type3Rows[T nufft.Float](t *testing.T, eps T) {
	t.Helper()
	for _, dim := range []int{1, 2, 3} {
		for _, u := range []bool{false, true} {
			agreeN(t, fmt.Sprintf("type3_%dd", dim), rowLimit(u), scaled(1, float64(eps)), func(r row, useC bool) ([]T, error) {
				targets, points := axes(reals[T](t, r.Args[1]), dim), axes(reals[T](t, r.Args[2]), dim)
				values := complexes[T](t, r.Args[3])
				size, err := sel(useC, nufft.Nufft3ScratchLen[T], pick[t3LenFn[T], T](Nufft3ScratchLen, Nufft3ScratchLenF32))(
					points, targets, eps)
				if err != nil {
					return nil, err
				}
				out, variance := make([]cx[T], len(targets)), make([]cvar[T], len(targets))
				scratch, sign := make([]cx[T], size), signOf(r.Args[0])
				if !u {
					fn := sel(useC, nufft.Nufft3[T], pick[t3Fn[T], T](Nufft3, Nufft3F32))
					err = fn(points, values, targets, sign, eps, out, scratch)
					return flatC(out), err
				}
				zero := nufft.GridStdDev[T]{Strengths: []cx[T]{{}}, Points: [][]T{make([]T, dim)}}
				fn := sel(useC, nufft.Nufft3U[T], pick[t3UFn[T], T](Nufft3U, Nufft3UF32))
				err = fn(points, values, targets, zero, sign, eps, out, variance, scratch)
				return flatC(out), err
			})
		}
	}
}

func TestCgoAgreesWithGoOnTheType3Fixtures(t *testing.T) {
	type3Rows[float64](t, 1e-12)
	type3Rows[float32](t, 1e-5)
}

type (
	polarFn[T nufft.Float] = func(cx[T], cvar[T]) (nufft.Polar[T], error)
)

func TestCgoAgreesWithGoOnThePolarFixtures(t *testing.T) {
	run := func(r row, useC bool) ([]float64, error) {
		v := reals[float64](t, strings.Join(r.Args, ","))
		fn := sel(useC, nufft.NewPolar[float64], NewPolar)
		p, err := fn(nufft.NewComplex(v[0], v[1]), cvar[float64]{Re: v[2], Im: v[3], Covariance: v[4]})
		return []float64{p.Amplitude, p.AmplitudeStdDev, p.Phase, p.PhaseStdDev}, err
	}
	agree(t, "polar", func(_ row, e float64) float64 { return 1e-14 * (1 + math.Abs(e)) }, run)
	run32 := func(r row, useC bool) ([]float32, error) {
		v := reals[float32](t, strings.Join(r.Args, ","))
		fn := sel(useC, nufft.NewPolar[float32], pick[polarFn[float32], float32](NewPolar, NewPolarF32))
		p, err := fn(nufft.NewComplex(v[0], v[1]), cvar[float32]{Re: v[2], Im: v[3], Covariance: v[4]})
		return []float32{p.Amplitude, p.AmplitudeStdDev, p.Phase, p.PhaseStdDev}, err
	}
	agree(t, "polar", func(_ row, e float64) float64 { return 1e-5 * (1 + math.Abs(e)) }, run32)
}

type (
	batchFn[T nufft.Float]  = func([]T, []cx[T], nufft.BatchSetup[T], []cx[T], nufft.Memory[T]) error
	batchUFn[T nufft.Float] = func(
		[]T, []cx[T], nufft.InputStdDev[T], nufft.BatchSetup[T], []cx[T], []cvar[T], nufft.Memory[T]) error
)

// batchRows replays the rows of type1_1d and type2_1d through the batch
// functions, with count 1 and with count 2 (the vector twice).
func batchRows[T nufft.Float](t *testing.T, eps T) {
	t.Helper()
	for _, kind := range []int{1, 2} {
		for _, u := range []bool{false, true} {
			name := fmt.Sprintf("type%d_1d", kind)
			agreeN(t, name, rowLimit(u), scaled(1, float64(eps)), func(r row, useC bool) ([]T, error) {
				n := atoi(t, r.Args[1])
				points, values := reals[T](t, r.Args[2]), complexes[T](t, r.Args[3])
				scratch, err := scratchOf(useC, 2*n+1, eps)
				if err != nil {
					return nil, err
				}
				outLen := n
				if kind == 2 {
					outLen = len(points)
				}
				const count = 2
				values = append(append([]cx[T]{}, values...), values...)
				out, variance := make([]cx[T], count*outLen), make([]cvar[T], outLen)
				setup := nufft.BatchSetup[T]{Count: count, Sign: signOf(r.Args[0]), Eps: eps, ModeOrder: nufft.ModeOrderRising}
				memory := nufft.Memory[T]{Order: make([]int, len(points)), Scratch: scratch}
				zero := nufft.InputStdDev[T]{Strengths: []cx[T]{{}}, Points: []T{0}}
				switch {
				case kind == 1 && !u:
					err = sel(useC, nufft.Nufft1Batch[T], pick[batchFn[T], T](Nufft1Batch, Nufft1BatchF32))(
						points, values, setup, out, memory)
				case kind == 2 && !u:
					err = sel(useC, nufft.Nufft2Batch[T], pick[batchFn[T], T](Nufft2Batch, Nufft2BatchF32))(
						points, values, setup, out, memory)
				case kind == 1:
					err = sel(useC, nufft.Nufft1BatchU[T], pick[batchUFn[T], T](Nufft1BatchU, Nufft1BatchUF32))(
						points, values, zero, setup, out, variance, memory)
				default:
					err = sel(useC, nufft.Nufft2BatchU[T], pick[batchUFn[T], T](Nufft2BatchU, Nufft2BatchUF32))(
						points, values, zero, setup, out, variance, memory)
				}
				if err != nil {
					return nil, err
				}
				if got := flatC(out); string(fmt.Append(nil, got[:2*outLen])) != string(fmt.Append(nil, got[2*outLen:])) {
					t.Errorf("%s: the two vectors differ", name)
				}
				return flatC(out[:outLen]), nil
			})
		}
	}
}

func TestCgoAgreesWithGoOnTheBatchFixtures(t *testing.T) {
	batchRows[float64](t, 1e-12)
	batchRows[float32](t, 1e-5)
}

func TestScratchLengthsAgree(t *testing.T) {
	for _, n := range []int{1, 2, 7, 64, 1000} {
		for _, eps := range []float64{1e-3, 1e-8, 1e-12} {
			g, gerr := nufft.ScratchLen(n, eps)
			c, cerr := ScratchLen(n, eps)
			if g != c || (gerr == nil) != (cerr == nil) {
				t.Errorf("ScratchLen(%d, %v): Go %d %v, cgo %d %v", n, eps, g, gerr, c, cerr)
			}
			g, gerr = nufft.GridScratchLen([]int{n, 3}, eps)
			c, cerr = GridScratchLen([]int{n, 3}, eps)
			if g != c || (gerr == nil) != (cerr == nil) {
				t.Errorf("GridScratchLen(%d): Go %d %v, cgo %d %v", n, g, gerr, c, cerr)
			}
			g, gerr = nufft.Nufft3ScratchLen([][]float64{{0.5}, {2}}, [][]float64{{1}, {float64(n)}}, eps)
			c, cerr = Nufft3ScratchLen([][]float64{{0.5}, {2}}, [][]float64{{1}, {float64(n)}}, eps)
			if g != c || (gerr == nil) != (cerr == nil) {
				t.Errorf("Nufft3ScratchLen(%d): Go %d %v, cgo %d %v", n, g, gerr, c, cerr)
			}
		}
	}
}

// sameError checks that the cgo error has the type and the input name of the
// error of package nufft.
func sameError(t *testing.T, name string, goErr, cErr error) {
	t.Helper()
	var gi, ci *nufft.InvalidInputError
	var gl, cl *nufft.LengthError
	switch {
	case errors.As(goErr, &gi):
		if !errors.As(cErr, &ci) || ci.Name != gi.Name {
			t.Errorf("%s: Go %v, cgo %v", name, goErr, cErr)
		}
	case errors.As(goErr, &gl):
		if !errors.As(cErr, &cl) || cl.Name != gl.Name || cl.Expected != gl.Expected || cl.Found != gl.Found {
			t.Errorf("%s: Go %v, cgo %v", name, goErr, cErr)
		}
	default:
		t.Errorf("%s: Go gives %v, expected an input or length error", name, goErr)
	}
}

func TestInvalidInputsGiveTheErrorsOfPackageNufft(t *testing.T) {
	one := []cx[float64]{{Re: 1}, {Re: 2}}
	pts := []float64{0.1, 0.2}
	scratch := make([]cx[float64], 64)
	out := make([]cx[float64], 3)
	cases := map[string][2]error{}
	cases["nan point"] = [2]error{
		nufft.Nufft1([]float64{0, math.NaN()}, one, nufft.SignPlus, 1e-6, out, scratch),
		Nufft1([]float64{0, math.NaN()}, one, nufft.SignPlus, 1e-6, out, scratch),
	}
	cases["short strengths"] = [2]error{
		nufft.Nufft1(pts, one[:1], nufft.SignPlus, 1e-6, out, scratch),
		Nufft1(pts, one[:1], nufft.SignPlus, 1e-6, out, scratch),
	}
	cases["zero eps"] = [2]error{
		nufft.Nufft2(pts, one, nufft.SignPlus, 0, out, scratch),
		Nufft2(pts, one, nufft.SignPlus, 0, out, scratch),
	}
	bad := nufft.InputStdDev[float64]{Strengths: []cx[float64]{{Re: -1}}, Points: []float64{0}}
	cases["negative std dev"] = [2]error{
		nufft.Nufft1U(pts, one, bad, nufft.SignPlus, 1e-6, out, make([]cvar[float64], 3), scratch),
		Nufft1U(pts, one, bad, nufft.SignPlus, 1e-6, out, make([]cvar[float64], 3), scratch),
	}
	cases["empty shape axis"] = [2]error{
		nufft.Nufft12d([][2]float64{{0, 0}}, one[:1], [2]int{0, 3}, nufft.SignPlus, 1e-6, out, scratch),
		Nufft12d([][2]float64{{0, 0}}, one[:1], [2]int{0, 3}, nufft.SignPlus, 1e-6, out, scratch),
	}
	cases["short grid out"] = [2]error{
		nufft.Nufft13d([][3]float64{{0, 0, 0}}, one[:1], [3]int{2, 2, 2}, nufft.SignPlus, 1e-6, out, scratch),
		Nufft13d([][3]float64{{0, 0, 0}}, one[:1], [3]int{2, 2, 2}, nufft.SignPlus, 1e-6, out, scratch),
	}
	mixed := [][]float64{{0}, {1, 2}}
	cases["mixed dimensions"] = [2]error{
		nufft.Nufft3(mixed, one, [][]float64{{1}}, nufft.SignPlus, 1e-6, out[:1], scratch),
		Nufft3(mixed, one, [][]float64{{1}}, nufft.SignPlus, 1e-6, out[:1], scratch),
	}
	_, gErr := nufft.NewPolar(nufft.NewComplex(0.0, 0), cvar[float64]{Re: 1, Im: 1})
	_, cErr := NewPolar(nufft.NewComplex(0.0, 0), cvar[float64]{Re: 1, Im: 1})
	cases["zero polar value"] = [2]error{gErr, cErr}
	setup := nufft.BatchSetup[float64]{Count: 0, Eps: 1e-6}
	cases["zero count"] = [2]error{
		nufft.Nufft1Batch(pts, one, setup, out, nufft.Memory[float64]{Order: make([]int, 2), Scratch: scratch}),
		Nufft1Batch(pts, one, setup, out, nufft.Memory[float64]{Order: make([]int, 2), Scratch: scratch}),
	}
	for name, e := range cases {
		sameError(t, name, e[0], e[1])
	}
}

func TestConcurrentCallsKeepTheirOwnResults(t *testing.T) {
	const goroutines, rounds = 8, 200
	var wg sync.WaitGroup
	for g := 0; g < goroutines; g++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			value := float64(g + 1)
			scratch, err := scratchOf(true, 5, 1e-9)
			if err != nil {
				t.Errorf("goroutine %d: %v", g, err)
				return
			}
			for round := 0; round < rounds; round++ {
				out := make([]cx[float64], 5)
				if g%2 == 0 { // valid: a point at 0 gives the strength in every mode
					err := Nufft1([]float64{0}, []cx[float64]{{Re: value}}, nufft.SignPlus, 1e-9, out, scratch)
					for _, o := range out {
						if err != nil || math.Abs(o.Re-value) > 1e-7 || math.Abs(o.Im) > 1e-7 {
							t.Errorf("goroutine %d: out %v, err %v", g, o, err)
							return
						}
					}
					continue
				}
				// invalid: g strengths for 2 points, so the error has found g
				err := Nufft1([]float64{0, 1}, make([]cx[float64], g), nufft.SignPlus, 1e-9, out, scratch)
				var le *nufft.LengthError
				if !errors.As(err, &le) || le.Name != "strengths" || le.Found != g || le.Expected != 2 {
					t.Errorf("goroutine %d: error %v", g, err)
					return
				}
			}
		}()
	}
	wg.Wait()
}

// firstGood gives the first row of a function that has a value.
func firstGood(b testing.TB, function string) row {
	b.Helper()
	for _, r := range rowsOfFunction(b, function) {
		if r.Err == "" {
			return r
		}
	}
	b.Fatalf("no good row for %s", function)
	return row{}
}

func benchBatch(b *testing.B, useC bool) {
	r := firstGood(b, "type1_1d")
	n := atoi(b, r.Args[1])
	points, values := reals[float64](b, r.Args[2]), complexes[float64](b, r.Args[3])
	scratch, err := scratchOf(useC, n, 1e-12)
	if err != nil {
		b.Fatal(err)
	}
	setup := nufft.BatchSetup[float64]{Count: 1, Sign: signOf(r.Args[0]), Eps: 1e-12, ModeOrder: nufft.ModeOrderRising}
	memory := nufft.Memory[float64]{Order: make([]int, len(points)), Scratch: scratch}
	out := make([]cx[float64], n)
	fn := sel(useC, nufft.Nufft1Batch[float64], Nufft1Batch)
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if err := fn(points, values, setup, out, memory); err != nil {
			b.Fatal(err)
		}
	}
}

func benchPolar(b *testing.B, useC bool) {
	r := firstGood(b, "polar")
	v := reals[float64](b, strings.Join(r.Args, ","))
	value, variance := nufft.NewComplex(v[0], v[1]), cvar[float64]{Re: v[2], Im: v[3], Covariance: v[4]}
	fn := sel(useC, nufft.NewPolar[float64], NewPolar)
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if _, err := fn(value, variance); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkNufft1BatchGo(b *testing.B)  { benchBatch(b, false) }
func BenchmarkNufft1BatchCgo(b *testing.B) { benchBatch(b, true) }
func BenchmarkNewPolarGo(b *testing.B)     { benchPolar(b, false) }
func BenchmarkNewPolarCgo(b *testing.B)    { benchPolar(b, true) }

// agree is agreeN for all the rows.
func agree[T nufft.Float](
	t *testing.T, function string, tol tolerance, run func(r row, useC bool) ([]T, error),
) (rows, same int) {
	t.Helper()
	return agreeN(t, function, 0, tol, run)
}

// rowLimit is the number of rows of a run with zero uncertainties: the value
// rows of the plain function are the proof, so the first rows are enough.
func rowLimit(u bool) int {
	if u {
		return 2
	}
	return 0
}

// freshRows gives the 1D rows of the generated fresh points: fields of one tab row.
func freshRows(t testing.TB) [][]string {
	t.Helper()
	tab, err := fixture.Read("../../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Fatalf("fresh points: %v", err)
	}
	var found [][]string
	for _, c := range tab.Rows {
		if c[0] == "type1_1d" || c[0] == "type2_1d" {
			found = append(found, c)
		}
	}
	if len(found) == 0 {
		t.Fatal("no fresh 1D rows")
	}
	return found
}

// freshReplay runs every fresh row through Go and cgo: each must meet eps*scale.
func freshReplay[T nufft.Float](t *testing.T, eps T) {
	t.Helper()
	for n, c := range freshRows(t) {
		scale, err := strconv.ParseFloat(c[7], 64)
		if err != nil {
			scale = 1
		}
		limit := float64(eps) * scale
		want := list(t, c[6])
		one := c[0] == "type1_1d"
		points, values := reals[T](t, c[3]), complexes[T](t, c[4])
		size := atoi(t, c[2])
		outLen := size
		if !one {
			outLen = len(points)
		}
		for _, useC := range []bool{false, true} {
			fn := nufft.Nufft1[T]
			fnC := pick[lineFn[T], T](Nufft1, Nufft1F32)
			if !one {
				fn, fnC = nufft.Nufft2[T], pick[lineFn[T], T](Nufft2, Nufft2F32)
			}
			scratch, err := scratchOf(useC, size, eps)
			if err != nil {
				t.Fatalf("row %d scratch: %v", n, err)
			}
			out := make([]cx[T], outLen)
			if err := sel(useC, fn, fnC)(points, values, signOf(c[1]), eps, out, scratch); err != nil {
				t.Fatalf("row %d (cgo %v): %v", n, useC, err)
			}
			got := flatC(out)
			if len(got) != len(want) {
				t.Fatalf("row %d: length %d, want %d", n, len(got), len(want))
			}
			for i := range got {
				if math.Abs(float64(got[i])-want[i]) > limit {
					t.Errorf("row %d (cgo %v) item %d: %v, want %v, limit %v", n, useC, i, got[i], want[i], limit)
				}
			}
		}
	}
}

func TestFreshOracle(t *testing.T) {
	freshReplay(t, 1e-12)
	freshReplay[float32](t, 1e-5)
}

// exportedFuncs gives the exported function names of the non-test files of a folder.
func exportedFuncs(t *testing.T, dir string) map[string]bool {
	t.Helper()
	files, err := filepath.Glob(filepath.Join(dir, "*.go"))
	if err != nil {
		t.Fatal(err)
	}
	found := map[string]bool{}
	for _, f := range files {
		if strings.HasSuffix(f, "_test.go") {
			continue
		}
		parsed, err := parser.ParseFile(token.NewFileSet(), f, nil, 0)
		if err != nil {
			t.Fatal(err)
		}
		for _, d := range parsed.Decls {
			if fn, ok := d.(*ast.FuncDecl); ok && fn.Recv == nil && fn.Name.IsExported() {
				found[fn.Name.Name] = true
			}
		}
	}
	return found
}

func TestPublicPrecisionMatrix(t *testing.T) {
	wrappers := exportedFuncs(t, ".")
	pure := exportedFuncs(t, "..")
	var tests strings.Builder
	files, _ := filepath.Glob("*_test.go")
	for _, f := range files {
		text, err := os.ReadFile(f) // #nosec G304 -- f comes from Glob of the package directory
		if err != nil {
			t.Fatal(err)
		}
		tests.Write(text)
	}
	source := tests.String()
	if len(wrappers) < 40 {
		t.Fatalf("only %d cgo wrappers found", len(wrappers))
	}
	for name := range wrappers {
		base := strings.TrimSuffix(name, "F32")
		if !wrappers[base] || !wrappers[base+"F32"] {
			t.Errorf("%s: no float64/float32 pair in the cgo package", name)
		}
		if !pure[base] {
			t.Errorf("%s: no function %s in the pure Go package", name, base)
		}
		// Every wrapper is named in a call or a precision pick of the tests.
		if !regexp.MustCompile(`\b` + name + `\b`).MatchString(source) {
			t.Errorf("%s: no test calls this wrapper", name)
		}
	}
}

// TestErrorTableKindNameReason: NaN, bad eps and short scratch give the same kind, name and text in Go and cgo.
func TestErrorTableKindNameReason(t *testing.T) {
	one := []cx[float64]{{Re: 1}}
	out := make([]cx[float64], 3)
	scratch := make([]cx[float64], 64)
	huge := []cx[float64]{{Re: math.MaxFloat64}, {Re: math.MaxFloat64}}
	table := []struct {
		label, name string
		goErr, cErr error
	}{
		{
			"NaN point", "points",
			nufft.Nufft1([]float64{math.NaN()}, one, nufft.SignPlus, 1e-6, out, scratch),
			Nufft1([]float64{math.NaN()}, one, nufft.SignPlus, 1e-6, out, scratch),
		},
		{
			"bad eps", "eps",
			nufft.Nufft1([]float64{0}, one, nufft.SignPlus, 0, out, scratch),
			Nufft1([]float64{0}, one, nufft.SignPlus, 0, out, scratch),
		},
		{
			"short strengths", "strengths",
			nufft.Nudft1Direct([]float64{0}, one[:0], nufft.SignPlus, out),
			Nudft1Direct([]float64{0}, one[:0], nufft.SignPlus, out),
		},
		{
			"short scratch", "scratch",
			nufft.Nufft1([]float64{0}, one, nufft.SignPlus, 1e-6, out, scratch[:1]),
			Nufft1([]float64{0}, one, nufft.SignPlus, 1e-6, out, scratch[:1]),
		},
		{
			"short variance output", "variance",
			nufft.Nudft1DirectU([]float64{0}, one, nufft.InputStdDev[float64]{Strengths: one, Points: []float64{0}}, nufft.SignPlus, out, make([]nufft.ComplexVariance[float64], 2)),
			Nudft1DirectU([]float64{0}, one, nufft.InputStdDev[float64]{Strengths: one, Points: []float64{0}}, nufft.SignPlus, out, make([]nufft.ComplexVariance[float64], 2)),
		},
	}
	for _, c := range table {
		if c.goErr == nil || c.cErr == nil {
			t.Errorf("%s: expected an error, got Go %v, cgo %v", c.label, c.goErr, c.cErr)
			continue
		}
		if c.goErr.Error() != c.cErr.Error() || !strings.Contains(c.cErr.Error(), c.name) {
			t.Errorf("%s: Go %q, cgo %q, name %q", c.label, c.goErr, c.cErr, c.name)
		}
		sameError(t, c.label, c.goErr, c.cErr)
	}
	// Both implementations must name finite-input overflow.
	goErr := nufft.Nudft1Direct([]float64{0, 0}, huge, nufft.SignPlus, out)
	err := Nudft1Direct([]float64{0, 0}, huge, nufft.SignPlus, out)
	var goOverflow *nufft.OverflowError
	if !errors.As(goErr, &goOverflow) || goOverflow.Function != "nudft1_direct" || goErr.Error() != err.Error() {
		t.Errorf("overflow parity: Go %v, cgo %v", goErr, err)
	}
	var oe *nufft.OverflowError
	if !errors.Is(err, nufft.ErrOverflow) || !errors.As(err, &oe) || oe.Function != "nudft1_direct" ||
		err.Error() != "nudft1_direct: the value does not fit" {
		t.Errorf("native overflow through cgo: %v", err)
	}
}
