package nufft

import (
	"math"
	"testing"
)

func TestComplexArithmetic(t *testing.T) {
	a, b := NewComplex(1.0, 2.0), NewComplex(3.0, -4.0)
	if got := a.Add(b); got != NewComplex(4.0, -2.0) {
		t.Errorf("Add %v", got)
	}
	if got := a.Sub(b); got != NewComplex(-2.0, 6.0) {
		t.Errorf("Sub %v", got)
	}
	if got := a.Mul(b); got != NewComplex(11.0, 2.0) {
		t.Errorf("Mul %v", got)
	}
	var zero Complex[float32]
	if zero.Re != 0 || zero.Im != 0 || NewComplex[float32](1, 2).Mul(zero) != zero {
		t.Error("zero")
	}
}

func checkFloatHelpers[T Float](t *testing.T, bits32 bool) {
	t.Helper()
	if is32[T]() != bits32 {
		t.Errorf("is32 = %v", is32[T]())
	}
	wantEps := math.Pow(2, -52)
	if bits32 {
		wantEps = math.Pow(2, -23)
	}
	if float64(epsilon[T]()) != wantEps {
		t.Errorf("epsilon %v", epsilon[T]())
	}
	if round(T(2.5)) != 3 || round(T(-2.5)) != -3 || round(T(0.4)) != 0 {
		t.Error("round")
	}
	if sqrt(T(9)) != 3 || cos(T(0)) != 1 || ln(T(1)) != 0 || exp(T(0)) != 1 || hypot(T(3), T(4)) != 5 {
		t.Error("sqrt, cos, ln, exp or hypot")
	}
	if s, c := sinCos(T(0)); s != 0 || c != 1 {
		t.Error("sinCos")
	}
	if atan2(T(1), T(0)) != fromF64[T](math.Pi/2) {
		t.Error("atan2")
	}
	if isFinite(fromF64[T](math.NaN())) || isFinite(fromF64[T](math.Inf(-1))) || !isFinite(T(1)) {
		t.Error("isFinite")
	}
}

func TestComplexFloatHelpers(t *testing.T) {
	checkFloatHelpers[float64](t, false)
	checkFloatHelpers[float32](t, true)
}
