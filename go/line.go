package nufft

import "math"

// real is an index as a float64. Length validation bounds all indices to 32 bits.
func real(i int) float64 { return float64(i) }

// invalid is an error for one input rule.
func invalid(name, reason string) error {
	return &InvalidInputError{Name: name, Reason: reason}
}

// geometry gives the kernel width and the smallest grid length.
func geometry[T Float](n int, eps T) (width, grid int, err error) {
	minimum := 1e-12
	if is32[T]() {
		minimum = 1e-5
	}
	if !isFinite(eps) || eps < fromF64[T](minimum) || eps > fromF64[T](0.1) {
		return 0, 0, invalid("eps", "must be between the precision limit and 0.1")
	}
	if n == 0 {
		return 0, 0, invalid("modes", "must not be empty")
	}
	width = 7
	for threshold := 0.1; threshold > float64(eps)*1.000001; threshold *= 0.1 {
		width++
	}
	grid = 1
	for grid < max(n, width) {
		grid *= 2
		if grid <= 0 {
			return 0, 0, &OverflowError{Function: "nufft_scratch_len"}
		}
	}
	if int64(grid) > math.MaxUint32/2 {
		return 0, 0, &OverflowError{Function: "nufft_scratch_len"}
	}
	return width, grid * 2, nil
}

// NufftScratchLen gives the number of complex scratch cells that Nufft1,
// Nufft2, Nufft1U and Nufft2U need for n modes (the Rust function
// nufft_scratch_len). The grid has twice the next power of two of
// max(n, kernel width) cells. For Nufft1U give 2n + 1 modes. The unit is one
// Complex cell. Extra scratch is accepted.
//
// It returns an *InvalidInputError that names eps when eps is not finite or is
// outside [1e-12, 0.1] (float64) or [1e-5, 0.1] (float32), an
// *InvalidInputError that names modes when n is 0, and an *OverflowError when
// the grid does not fit in 32 bits.
func NufftScratchLen[T Float](n int, eps T) (int, error) {
	_, grid, err := geometry(n, eps)
	return grid, err
}

// checkInputs checks the lengths and the finite values before any output is
// changed.
func checkInputs[T Float](points []T, values []Complex[T], expected int, name string) error {
	if len(values) != expected {
		return &LengthError{Name: name, Expected: expected, Found: len(values)}
	}
	for _, x := range points {
		if !isFinite(x) {
			return invalid("points", "must be finite")
		}
	}
	for _, c := range values {
		if !isFinite(c.Re) || !isFinite(c.Im) {
			return invalid(name, "must be finite")
		}
	}
	return nil
}

// work selects the grid prefix of scratch and gives the kernel width.
func work[T Float](scratch []Complex[T], n int, eps T) ([]Complex[T], int, error) {
	width, length, err := geometry(n, eps)
	if err != nil {
		return nil, 0, err
	}
	if len(scratch) < length {
		return nil, 0, &LengthError{Name: "scratch", Expected: length, Found: len(scratch)}
	}
	return scratch[:length], width, nil
}

// angle reduces a position modulo 2 pi before a multiplication.
func angle[T Float](x T) float64 { return math.Mod(float64(x), math.Pi*2) }

// kernel is the exponential-of-semicircle kernel at a grid distance.
func kernel(distance float64, width int) float64 {
	t := distance * 2.0 / real(width)
	if math.Abs(t) >= 1.0 {
		return 0.0
	}
	return math.Exp(float64(2.3*real(width)) * (math.Sqrt(1.0-float64(t*t)) - 1.0))
}

// nodeSteps is the number of quadrature nodes of the Fourier integral less one.
const nodeSteps = 256

// nodes are the quadrature nodes of the Fourier integral. They depend only on
// the kernel width.
type nodes struct {
	// half is half the kernel width.
	half float64
	// sines is the sine of each node angle.
	sines [nodeSteps + 1]float64
	// weights is weight times exponential times cosine of each node.
	weights [nodeSteps + 1]float64
}

// newNodes computes the nodes for one kernel width.
func newNodes(width int) *nodes {
	n := &nodes{half: real(width) / 2.0}
	step := math.Pi / 2 / real(nodeSteps)
	for j := range n.sines {
		s, c := math.Sincos(real(j) * step)
		weight := 1.0
		if j == 0 || j == nodeSteps {
			weight = 0.5
		}
		n.sines[j] = s
		n.weights[j] = float64(weight*math.Exp(float64(2.3*real(width))*(c-1.0))) * c
	}
	return n
}

// response is the Fourier integral of the kernel. The sine substitution
// removes the endpoint root.
func response(k float64, length int, n *nodes) float64 {
	step := math.Pi / 2 / real(nodeSteps)
	phase := float64(float64(math.Pi*2*k) * n.half)
	size := real(length)
	sum := 0.0
	for i, s := range n.sines {
		sum += float64(n.weights[i] * math.Cos(float64(phase*s)/size))
	}
	return float64(float64(2.0*n.half)*step) * sum
}

// stencil visits the compact support around one periodic point.
func stencil[T Float](x T, length, width int, visit func(int, T)) {
	position := float64(angle(x)*real(length)) / (math.Pi * 2)
	if position < 0.0 {
		position += real(length)
	}
	center := math.Floor(position)
	half := width / 2
	origin := int(center) + length - half
	for offset := 0; offset <= width; offset++ {
		cell := center + real(offset) - real(half)
		wrapped := ((origin+offset)%length + length) % length
		visit(wrapped, fromF64[T](kernel(cell-position, width)))
	}
}

// spread spreads generated strengths on the grid and takes their Fourier sum.
func spread[T Float](points []T, coefficient func(int) Complex[T], sign Sign, grid []Complex[T], width int) {
	clear(grid)
	for j, x := range points {
		c := coefficient(j)
		stencil(x, len(grid), width, func(i int, weight T) {
			grid[i] = grid[i].Add(c.Mul(NewComplex(weight, 0)))
		})
	}
	transform(grid, sign)
}

// frequencyIndex selects a signed Fourier frequency from the periodic grid.
func frequencyIndex(i, middle, length int) int {
	if i >= middle {
		return i - middle
	}
	return length - (middle - i)
}

// coefficient deconvolves one Fourier coefficient.
func coefficient[T Float](grid []Complex[T], i, middle int, n *nodes) Complex[T] {
	k := real(i) - real(middle)
	value := grid[frequencyIndex(i, middle, len(grid))]
	scale := fromF64[T](1.0 / response(k, len(grid), n))
	return value.Mul(NewComplex(scale, 0))
}

// Nufft1 is the fast type 1 transform (the Rust function nufft1): it turns
// strengths at scattered points into evenly numbered Fourier modes, to the
// accuracy eps. out[i] = sum over j of strengths[j] e^(sign i k points[j]) with
// k = i - len(out)/2. The points are angles in radians, reduced modulo 2 pi.
// The grid uses the exponential-of-semicircle kernel. Get scratch from
// NufftScratchLen.
//
// It returns a *LengthError that names strengths, out or scratch, and an
// *InvalidInputError that names strengths, points, out or eps. out is then
// unchanged.
func Nufft1[T Float](points []T, strengths []Complex[T], sign Sign, eps T, out, scratch []Complex[T]) error {
	if err := checkInputs(points, strengths, len(points), "strengths"); err != nil {
		return err
	}
	if len(out) == 0 {
		return invalid("out", "must not be empty")
	}
	grid, width, err := work(scratch, len(out), eps)
	if err != nil {
		return err
	}
	spread(points, func(j int) Complex[T] { return strengths[j] }, sign, grid, width)
	middle := len(out) / 2
	n := newNodes(width)
	for i := range out {
		out[i] = coefficient(grid, i, middle, n)
	}
	return nil
}

// modeGrid fills the grid with deconvolved modes and takes its Fourier sum.
func modeGrid[T Float](count int, value func(int) Complex[T], sign Sign, grid []Complex[T], width int) {
	clear(grid)
	length := len(grid)
	n := newNodes(width)
	for i := 0; i < count; i++ {
		scale := fromF64[T](1.0 / response(real(i)-real(count/2), length, n))
		grid[frequencyIndex(i, count/2, length)] = value(i).Mul(NewComplex(scale, 0))
	}
	transform(grid, sign)
}

// interpolate interpolates the Fourier grid at one point.
func interpolate[T Float](x T, grid []Complex[T], width int) Complex[T] {
	var sum Complex[T]
	stencil(x, len(grid), width, func(i int, weight T) {
		sum = sum.Add(grid[i].Mul(NewComplex(weight, 0)))
	})
	return sum
}

// outputLen checks an output length.
func outputLen(found, expected int, name string) error {
	if found != expected {
		return &LengthError{Name: name, Expected: expected, Found: found}
	}
	return nil
}

// Nufft2 is the fast type 2 transform (the Rust function nufft2): it finds the
// wave sum at scattered points from evenly numbered modes, to the accuracy eps.
// out[j] = sum over k of modes[k] e^(sign i k points[j]) with k rising from
// -len(modes)/2. The points are angles in radians with period 2 pi.
//
// It returns a *LengthError that names modes, out or scratch, and an
// *InvalidInputError that names modes, points or eps. out is then unchanged.
func Nufft2[T Float](points []T, modes []Complex[T], sign Sign, eps T, out, scratch []Complex[T]) error {
	if err := checkInputs(points, modes, len(modes), "modes"); err != nil {
		return err
	}
	if err := outputLen(len(out), len(points), "out"); err != nil {
		return err
	}
	grid, width, err := work(scratch, len(modes), eps)
	if err != nil {
		return err
	}
	modeGrid(len(modes), func(i int) Complex[T] { return modes[i] }, sign, grid, width)
	for j, x := range points {
		out[j] = interpolate(x, grid, width)
	}
	return nil
}

// Nudft2Direct is the type 2 transform by its defining sum, the slow exact way
// (the Rust function nudft2_direct): out[j] = sum over k of
// modes[k] e^(sign i k points[j]) with k rising from -len(modes)/2. The points
// are angles in radians, reduced modulo 2 pi. With no points the output is
// empty.
//
// It returns a *LengthError that names modes or out, and an *InvalidInputError
// that names points or modes (not finite, empty, or more than 32 bits). out is
// then unchanged.
func Nudft2Direct[T Float](points []T, modes []Complex[T], sign Sign, out []Complex[T]) error {
	if err := checkInputs(points, modes, len(modes), "modes"); err != nil {
		return err
	}
	if err := outputLen(len(out), len(points), "out"); err != nil {
		return err
	}
	if len(modes) == 0 || int64(len(modes)) > math.MaxUint32 {
		return invalid("modes", "length must fit in 32 bits and not be zero")
	}
	direction := -1.0
	if sign == SignPlus {
		direction = 1.0
	}
	for j, x := range points {
		var sum Complex[T]
		for i, c := range modes {
			s, cosine := math.Sincos(float64(direction*(real(i)-real(len(modes)/2))) * angle(x))
			sum = sum.Add(c.Mul(NewComplex(fromF64[T](cosine), fromF64[T](s))))
		}
		out[j] = sum
	}
	return nil
}

// deviations validates both uncertainty lists. Both use the name std_dev.
func deviations[T Float](stdDev InputStdDev[T], samples, points int) error {
	if l := len(stdDev.Strengths); l != 1 && l != samples {
		return &LengthError{Name: "std_dev", Expected: samples, Found: l}
	}
	if l := len(stdDev.Points); l != 1 && l != points {
		return &LengthError{Name: "std_dev", Expected: points, Found: l}
	}
	good := func(v T) bool { return isFinite(v) && v >= 0 }
	for _, s := range stdDev.Strengths {
		if !good(s.Re) || !good(s.Im) {
			return invalid("std_dev", "must be finite and not negative")
		}
	}
	for _, p := range stdDev.Points {
		if !good(p) {
			return invalid("std_dev", "must be finite and not negative")
		}
	}
	return nil
}

// deviation broadcasts a standard uncertainty after validation.
func deviation[S any](values []S, i int) S {
	if len(values) == 1 {
		return values[0]
	}
	return values[i]
}

// squares gives the sum of the squares of the parts of the uncertainties.
func squares[T Float](list []Complex[T], count int) T {
	var total T
	for j := 0; j < count; j++ {
		s := deviation(list, j)
		total = T(total+T(s.Re*s.Re)) + T(s.Im*s.Im)
	}
	return total
}

// differences is the Complex(re^2 - im^2, 0) of an uncertainty.
func differences[T Float](list []Complex[T]) func(int) Complex[T] {
	return func(j int) Complex[T] {
		s := deviation(list, j)
		return NewComplex(T(s.Re*s.Re)-T(s.Im*s.Im), 0)
	}
}

// strengthVariance sets the variance from the doubled-frequency coefficients
// of the grid.
func strengthVariance[T Float](variance []ComplexVariance[T], grid []Complex[T], total T, middle int, n *nodes) {
	half := fromF64[T](0.5)
	for i := range variance {
		q := coefficient(grid, 2*i, 2*middle, n)
		variance[i] = ComplexVariance[T]{
			Re:         T(half * T(total+q.Re)),
			Im:         T(half * T(total-q.Re)),
			Covariance: T(half * q.Im),
		}
	}
}

// Nufft1U is Nufft1 plus the variance of each mode (the Rust function
// nufft1_u), for strengths and positions that are measured values. The part of
// the strengths is exact linear propagation. The part of the positions is the
// first derivative: it needs |k| times the uncertainty small against 1. Each
// list of stdDev has one item or one item for each point. The values of out
// have the same bits as Nufft1. The units of variance are the squares of the
// units of the strengths. Scratch needs NufftScratchLen(2 len(out) + 1, eps)
// cells.
//
// It returns the errors of Nufft1, a *LengthError or an *InvalidInputError that
// names std_dev for a wrong length or an invalid value, a *LengthError that
// names variance, and an *OverflowError. The outputs are then unchanged.
func Nufft1U[T Float](
	points []T, strengths []Complex[T], stdDev InputStdDev[T], sign Sign, eps T,
	out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T],
) error {
	if err := deviations(stdDev, len(points), len(points)); err != nil {
		return err
	}
	if err := outputLen(len(variance), len(out), "variance"); err != nil {
		return err
	}
	if len(out) > (math.MaxInt-1)/2 {
		return &OverflowError{Function: "nufft1_u"}
	}
	doubled := 2*len(out) + 1
	if _, _, err := work(scratch, doubled, eps); err != nil {
		return err
	}
	if err := Nufft1(points, strengths, sign, eps, out, scratch); err != nil {
		return err
	}
	grid, width, _ := work(scratch, doubled, eps)
	n, middle := newNodes(width), len(out)/2
	total := squares(stdDev.Strengths, len(points))
	spread(points, differences(stdDev.Strengths), sign, grid, width)
	strengthVariance(variance, grid, total, middle, n)
	var moved T
	for j, c := range strengths {
		p := deviation(stdDev.Points, j)
		moved = moved + T(T(p*p)*T(T(c.Re*c.Re)+T(c.Im*c.Im)))
	}
	spread(points, func(j int) Complex[T] {
		p, c := deviation(stdDev.Points, j), strengths[j]
		return c.Mul(c).Mul(NewComplex(T(p*p), 0))
	}, sign, grid, width)
	positionVariance(variance, grid, moved, middle, n)
	return nil
}

// positionVariance adds the part of the positions to the variance.
func positionVariance[T Float](variance []ComplexVariance[T], grid []Complex[T], moved T, middle int, n *nodes) {
	half := fromF64[T](0.5)
	for i := range variance {
		q := coefficient(grid, 2*i, 2*middle, n)
		k := fromF64[T](real(i) - real(middle))
		factor := T(T(half*k) * k)
		variance[i].Re = variance[i].Re + T(factor*T(moved-q.Re))
		variance[i].Im = variance[i].Im + T(factor*T(moved+q.Re))
		variance[i].Covariance = variance[i].Covariance - T(factor*q.Im)
	}
}

// Nufft2U is Nufft2 plus the variance of each output value (the Rust function
// nufft2_u), for modes and positions that are measured values. stdDev.Strengths
// has one pair for each mode or one pair for all modes; stdDev.Points has one
// value for each output point or one for all. The part of the modes is exact
// linear propagation. The part of the positions is the first derivative from one
// more transform with the factors i k; a position error changes only its own
// output. The values of out have the same bits as Nufft2.
//
// It returns the errors of Nufft2, a *LengthError or an *InvalidInputError that
// names std_dev, and a *LengthError that names variance. The outputs are then
// unchanged.
func Nufft2U[T Float](
	points []T, modes []Complex[T], stdDev InputStdDev[T], sign Sign, eps T,
	out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T],
) error {
	if err := deviations(stdDev, len(modes), len(points)); err != nil {
		return err
	}
	if err := outputLen(len(variance), len(points), "variance"); err != nil {
		return err
	}
	if err := Nufft2(points, modes, sign, eps, out, scratch); err != nil {
		return err
	}
	grid, width, _ := work(scratch, len(modes), eps)
	total := squares(stdDev.Strengths, len(modes))
	modeGrid(len(modes), differences(stdDev.Strengths), sign, grid, width)
	half := fromF64[T](0.5)
	for j, x := range points {
		q := interpolate(fromF64[T](2.0*angle(x)), grid, width)
		variance[j] = ComplexVariance[T]{
			Re:         T(half * T(total+q.Re)),
			Im:         T(half * T(total-q.Re)),
			Covariance: T(half * q.Im),
		}
	}
	modeGrid(len(modes), func(j int) Complex[T] {
		c := modes[j]
		k := fromF64[T](real(j) - real(len(modes)/2))
		return NewComplex(T(-k*c.Im), T(k*c.Re))
	}, sign, grid, width)
	for j, x := range points {
		p := deviation(stdDev.Points, j)
		d := interpolate(x, grid, width).Mul(NewComplex(p, 0))
		variance[j].Re = variance[j].Re + T(d.Re*d.Re)
		variance[j].Im = variance[j].Im + T(d.Im*d.Im)
		variance[j].Covariance = variance[j].Covariance + T(d.Re*d.Im)
	}
	return nil
}
