package nufft

// The replay helper: the Go form of tests/common/mod.rs. A later row adds one
// replay call for each function.

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-nufft/go/internal/fixture"
)

const valuesPath = "../tests/fixtures/values.tsv"

// row is one row of tests/fixtures/values.tsv.
type row struct {
	// Args are the arguments.
	Args []string
	// Err is empty, or the kind of the error ("kind" or "kind:name").
	Err string
	// Value is the expected value.
	Value string
	// Scale is the size for an error limit, or empty.
	Scale string
}

// reporter is the part of testing.TB that the replay uses.
type reporter interface {
	Helper()
	Errorf(format string, args ...any)
	Fatalf(format string, args ...any)
}

// report is the result of a replay.
type report struct {
	// Rows is the number of rows of the function.
	Rows int
	// ErrorRows is the number of rows that expect an error.
	ErrorRows int
	// Worst is the largest ratio of an error to its limit.
	Worst float64
}

// rows gives the rows of one function. It stops the test when the function has
// no row, when a row has no argument, when a row has both an error and a value,
// and when a scale has a semicolon.
func rows(t reporter, function string) []row {
	t.Helper()
	tab, err := fixture.Read(valuesPath)
	if err != nil {
		t.Fatalf("fixture: %v", err)
	}
	var found []row
	for _, c := range tab.Rows {
		if c[0] != function {
			continue
		}
		r := row{Args: strings.Split(c[1], ";"), Err: c[2], Value: c[3], Scale: c[4]}
		whole := len(r.Args) > 0 && (r.Err == "" || r.Value == "")
		if !whole || strings.Contains(r.Scale, ";") {
			t.Fatalf("bad fixture row of %s: %v", function, c)
		}
		found = append(found, r)
	}
	if len(found) == 0 {
		t.Fatalf("no fixture rows for %s", function)
	}
	return found
}

// list gives the items of a list with commas. An empty item is skipped.
func list(t reporter, text string) []float64 {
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

// reals gives the numbers of a list as T.
func reals[T Float](t reporter, text string) []T {
	t.Helper()
	parts := list(t, text)
	out := make([]T, len(parts))
	for i, p := range parts {
		out[i] = fromF64[T](p)
	}
	return out
}

// complexes gives the pairs of a list as complex numbers.
func complexes[T Float](t reporter, text string) []Complex[T] {
	t.Helper()
	parts := reals[T](t, text)
	out := make([]Complex[T], 0, len(parts)/2)
	for i := 0; i+1 < len(parts); i += 2 {
		out = append(out, NewComplex(parts[i], parts[i+1]))
	}
	return out
}

// scaleTolerance is the limit of tests/nudft.rs: factor * epsilon * scale.
func scaleTolerance[T Float](factor float64) func(row, float64) float64 {
	return func(r row, _ float64) float64 {
		scale, err := strconv.ParseFloat(r.Scale, 64)
		if err != nil {
			return math.NaN()
		}
		return factor * float64(epsilon[T]()) * scale
	}
}

// absoluteTolerance is the limit of tests/polar.rs: 1e-14 * (1 + |e|).
func absoluteTolerance(_ row, e float64) float64 { return 1e-14 * (1 + math.Abs(e)) }

// errorMatches reports whether err has the kind (and the input name) of spec.
func errorMatches(err error, spec string) bool {
	kind, name, _ := strings.Cut(spec, ":")
	kinds := map[string]error{
		"invalid_input": ErrInvalidInput, "length": ErrLength,
		"overflow": ErrOverflow, "write": ErrWrite,
	}
	want, ok := kinds[kind]
	if err == nil || !ok || !errors.Is(err, want) {
		return false
	}
	if name == "" {
		return true
	}
	var ii *InvalidInputError
	var le *LengthError
	switch {
	case errors.As(err, &ii):
		return ii.Name == name
	case errors.As(err, &le):
		return le.Name == name
	}
	return false
}

// compare checks the numbers of one row and gives the worst ratio, or a text.
func compare(r row, got []float64, tol func(row, float64) float64) (worst float64, problem string) {
	expected := make([]float64, 0, len(got))
	for _, item := range strings.Split(r.Value, ",") {
		if item == "" {
			continue
		}
		v, err := strconv.ParseFloat(item, 64)
		if err != nil {
			return 0, fmt.Sprintf("value %q: %v", r.Value, err)
		}
		expected = append(expected, v)
	}
	if len(expected) != len(got) {
		return 0, fmt.Sprintf("length %d, expected %d", len(got), len(expected))
	}
	for i, e := range expected {
		diff, limit := math.Abs(got[i]-e), tol(r, e)
		if !(diff <= limit) {
			return math.Inf(1), fmt.Sprintf("%v %v limit %v", got[i], e, limit)
		}
		if diff > 0 {
			worst = math.Max(worst, diff/limit)
		}
	}
	return worst, ""
}

// replayFloats runs every row of a function through run and compares the
// numbers with the value of the row, or the error with the error of the row.
// It collects all failures and reports them in one Errorf that starts with
// "failed rows".
func replayFloats[T Float](
	t reporter, function string, tol func(row, float64) float64,
	run func(r row) ([]T, error),
) report {
	t.Helper()
	all := rows(t, function)
	rep := report{Rows: len(all)}
	var failed []string
	for n, r := range all {
		got, err := run(r)
		problem := ""
		if r.Err != "" {
			rep.ErrorRows++
			if !errorMatches(err, r.Err) {
				problem = fmt.Sprintf("error %v, expected %s", err, r.Err)
			}
		} else if err != nil {
			problem = fmt.Sprintf("unexpected error: %v", err)
		} else {
			f := make([]float64, len(got))
			for i, g := range got {
				f[i] = float64(g)
			}
			var worst float64
			worst, problem = compare(r, f, tol)
			rep.Worst = math.Max(rep.Worst, worst)
		}
		if problem != "" {
			failed = append(failed, fmt.Sprintf("row %d: %s", n, problem))
		}
	}
	if len(failed) > 0 {
		t.Errorf("failed rows (%d of %d): %s", len(failed), len(all), strings.Join(failed, "; "))
	}
	return rep
}

// recorder is a reporter that keeps the messages.
type recorder struct{ errors, fatals []string }

func (r *recorder) Helper() {}
func (r *recorder) Errorf(format string, args ...any) {
	r.errors = append(r.errors, fmt.Sprintf(format, args...))
}

func (r *recorder) Fatalf(format string, args ...any) {
	r.fatals = append(r.fatals, fmt.Sprintf(format, args...))
}

func TestReplayFailsOnAWrongValue(t *testing.T) {
	rec := &recorder{}
	replayFloats(rec, "polar", absoluteTolerance, func(r row) ([]float64, error) {
		v := reals[float64](t, r.Args[0]+","+r.Args[1])
		variance := ComplexVariance[float64]{Re: fromF64[float64](list(t, r.Args[2])[0])}
		_ = v
		_ = variance
		exp := list(t, r.Value)
		for i := range exp {
			exp[i] *= 1 + 1e-6
		}
		return exp, nil
	})
	if len(rec.errors) != 1 || !strings.HasPrefix(rec.errors[0], "failed rows") {
		t.Fatalf("messages %v", rec.errors)
	}
}

func TestReplayNeedsRows(t *testing.T) {
	rec := &recorder{}
	rows(rec, "no_such_function")
	if len(rec.fatals) != 1 || !strings.Contains(rec.fatals[0], "no fixture rows") {
		t.Fatalf("fatals %v", rec.fatals)
	}
}

func TestReplayErrorKinds(t *testing.T) {
	bad := &InvalidInputError{Name: "points", Reason: "x"}
	cases := []struct {
		err  error
		spec string
		want bool
	}{
		{bad, "invalid_input", true},
		{bad, "invalid_input:points", true},
		{bad, "invalid_input:value", false},
		{bad, "length", false},
		{&LengthError{Name: "out"}, "length:out", true},
		{nil, "length", false},
		{bad, "unknown", false},
	}
	for _, c := range cases {
		if got := errorMatches(c.err, c.spec); got != c.want {
			t.Errorf("errorMatches(%v, %q) = %v", c.err, c.spec, got)
		}
	}
}

func TestReplayList(t *testing.T) {
	got := list(t, "1,,2.5")
	if len(got) != 2 || got[0] != 1 || got[1] != 2.5 {
		t.Fatalf("list %v", got)
	}
	if len(list(t, "")) != 0 {
		t.Fatal("empty list")
	}
}
