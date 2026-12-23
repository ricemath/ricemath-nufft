package nufft

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-nufft/go/internal/fixture"
)

func TestVersionMatchesCargo(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	for _, l := range strings.Split(string(data), "\n") {
		if strings.HasPrefix(l, "version") {
			want := strings.Trim(strings.TrimSpace(strings.SplitN(l, "=", 2)[1]), `"`)
			if Version != want {
				t.Fatalf("Version %q, Cargo.toml %q", Version, want)
			}
			return
		}
	}
	t.Fatal("no version line")
}

func TestErrors(t *testing.T) {
	sentinels := []error{ErrInvalidInput, ErrLength, ErrOverflow, ErrWrite}
	cases := []struct {
		err  error
		self error
		text string
	}{
		{&InvalidInputError{Name: "n", Reason: "must be positive"}, ErrInvalidInput, "n: must be positive"},
		{&LengthError{Name: "x", Expected: 4, Found: 3}, ErrLength, "x: length 3, expected 4"},
		{&OverflowError{Function: "f"}, ErrOverflow, "f: the value does not fit"},
		{&WriteError{}, ErrWrite, "the writer reported an error"},
	}
	for _, c := range cases {
		wrapped := fmt.Errorf("context: %w", c.err)
		for _, s := range sentinels {
			if got := errors.Is(wrapped, s); got != errors.Is(c.self, s) {
				t.Errorf("%T Is %v = %v", c.err, s, got)
			}
		}
		if c.err.Error() != c.text {
			t.Errorf("text %q, want %q", c.err.Error(), c.text)
		}
	}
	var ii *InvalidInputError
	if !errors.As(fmt.Errorf("w: %w", cases[0].err), &ii) || ii.Name != "n" || ii.Reason != "must be positive" {
		t.Error("As InvalidInputError")
	}
	var le *LengthError
	if !errors.As(fmt.Errorf("w: %w", cases[1].err), &le) || le.Expected != 4 || le.Found != 3 {
		t.Error("As LengthError")
	}
	var oe *OverflowError
	if !errors.As(fmt.Errorf("w: %w", cases[2].err), &oe) || oe.Function != "f" {
		t.Error("As OverflowError")
	}
	var we *WriteError
	if !errors.As(fmt.Errorf("w: %w", cases[3].err), &we) {
		t.Error("As WriteError")
	}
}

func TestFixtureValues(t *testing.T) {
	tab, err := fixture.Read("../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if len(tab.Rows) != 128 {
		t.Fatalf("rows %d, want 128", len(tab.Rows))
	}
	want := []string{"function", "args", "error", "value", "scale"}
	if !reflect.DeepEqual(tab.Columns, want) {
		t.Fatalf("columns %v", tab.Columns)
	}
	if tab.Col("value") != 3 || tab.Col("zzz") != -1 {
		t.Fatal("Col")
	}
}

func TestFixtureHeaderAndFields(t *testing.T) {
	dir := t.TempDir()
	good := filepath.Join(dir, "a.tsv")
	if err := os.WriteFile(good, []byte("# c\nx\ty\n1\t2\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	tab, err := fixture.Read(good)
	if err != nil || !reflect.DeepEqual(tab.Columns, []string{"x", "y"}) || len(tab.Rows) != 1 {
		t.Fatalf("good: %v %v", tab, err)
	}
	bad := filepath.Join(dir, "b.tsv")
	if err := os.WriteFile(bad, []byte("x\ty\n1\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := fixture.Read(bad); err == nil {
		t.Fatal("missing field accepted")
	}
}

func TestFixtureNumbers(t *testing.T) {
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Error("dash")
	}
	for s, f := range map[string]func(float64) bool{
		"nan": math.IsNaN, "inf": func(v float64) bool { return math.IsInf(v, 1) },
		"-inf": func(v float64) bool { return math.IsInf(v, -1) }, "1.5": func(v float64) bool { return v == 1.5 },
	} {
		v, ok, err := fixture.Float(s)
		if err != nil || !ok || !f(v) {
			t.Errorf("Float(%q) = %v %v %v", s, v, ok, err)
		}
	}
	if _, _, err := fixture.Float("x"); err == nil {
		t.Error("bad float")
	}
	if v, err := fixture.Floats("-", ","); err != nil || len(v) != 0 {
		t.Error("Floats dash")
	}
	if v, err := fixture.Floats("1,2.5", ","); err != nil || !reflect.DeepEqual(v, []float64{1, 2.5}) {
		t.Errorf("Floats %v %v", v, err)
	}
}
