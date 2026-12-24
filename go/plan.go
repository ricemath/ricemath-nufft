package nufft

// Plans: the Go form of src/plan.rs. The points are sorted into grid cells one
// time, then used for many vectors.

import (
	"math"
	"slices"
)

// ModeOrder is the order of the modes in a vector of modes or of a result.
type ModeOrder int

const (
	// ModeOrderRising means that the modes rise from -n/2 to n - n/2 - 1.
	ModeOrderRising ModeOrder = iota
	// ModeOrderFft means that the modes are 0, 1, ..., then the negative
	// modes, as an FFT gives them.
	ModeOrderFft
)

// String gives the name of the order.
func (m ModeOrder) String() string {
	switch m {
	case ModeOrderRising:
		return "Rising"
	case ModeOrderFft:
		return "Fft"
	}
	return "ModeOrder(?)"
}

// modeTarget is the position in a vector in order of the Rising item i.
func modeTarget(order ModeOrder, i, n int) int {
	if order == ModeOrderFft {
		return (i + n - n/2) % n
	}
	return i
}

// Plan1 is a plan for one-dimensional transforms of type 1 and 2 with the same
// points (the Rust Plan1). The plan uses the memory of the caller: order holds
// the sorted point numbers and scratch the grid. SetPoints sorts the points
// into grid cells one time; Execute1 and Execute2 can then run many times. The
// values of a plan can differ in the last bits from Nufft1, because the sum has
// another order; two runs of one plan give the same bits.
type Plan1[T Float] struct {
	n         int
	eps       T
	sign      Sign
	modeOrder ModeOrder
	points    []T
	order     []int
	scratch   []Complex[T]
}

// NewPlan1 makes a plan for one-dimensional transforms of type 1 and 2 with n
// modes (the Rust function Plan1::new). Set the points next with SetPoints.
// The unit of eps is the relative accuracy of the result.
//
// It returns an *InvalidInputError that names modes for n = 0 and eps for a
// tolerance out of range, and a *LengthError that names scratch when it is
// shorter than ScratchLen(n, eps).
func NewPlan1[T Float](
	n int, eps T, sign Sign, modeOrder ModeOrder, order []int, scratch []Complex[T],
) (*Plan1[T], error) {
	if _, _, err := work(scratch, n, eps); err != nil {
		return nil, err
	}
	return &Plan1[T]{n: n, eps: eps, sign: sign, modeOrder: modeOrder, order: order, scratch: scratch}, nil
}

// cellOf is the grid cell that holds the periodic position of x.
func cellOf[T Float](x T, length int) int {
	position := float64(angle(x)*asFloat(length)) / (math.Pi * 2)
	if position < 0.0 {
		position += asFloat(length)
	}
	return int(math.Floor(position))
}

// SetPoints gives a plan its points and sorts them into grid cells one time
// (the Rust function Plan1::set_points). The plan keeps the slice.
//
// It returns an *InvalidInputError that names points when a point is not
// finite, and a *LengthError that names order when the order buffer is shorter
// than points. On error the old points stay.
func (p *Plan1[T]) SetPoints(points []T) error {
	for _, x := range points {
		if !isFinite(x) {
			return invalid("points", "must be finite")
		}
	}
	if len(p.order) < len(points) {
		return &LengthError{Name: "order", Expected: len(points), Found: len(p.order)}
	}
	_, length, err := geometry(p.n, p.eps)
	if err != nil {
		return err
	}
	order := p.order[:len(points)]
	for i := range order {
		order[i] = i
	}
	slices.SortStableFunc(order, func(a, b int) int {
		return cellOf(points[a], length) - cellOf(points[b], length)
	})
	p.points = points
	return nil
}

// Execute1 runs the type 1 transform with the plan, for each new vector of
// strengths: out[k] = sum over j of strengths[j] e^(sign i k points[j]) in the
// order of the plan (the Rust function Plan1::execute1).
//
// It returns a *LengthError that names strengths or out for a wrong length,
// and an *InvalidInputError that names strengths for a value that is not
// finite. On error out is unchanged.
func (p *Plan1[T]) Execute1(strengths, out []Complex[T]) error {
	if err := checkInputs(p.points, strengths, len(p.points), "strengths"); err != nil {
		return err
	}
	if err := outputLen(len(out), p.n, "out"); err != nil {
		return err
	}
	grid, width, err := work(p.scratch, p.n, p.eps)
	if err != nil {
		return err
	}
	clear(grid)
	length := len(grid)
	for _, j := range p.order[:len(p.points)] {
		c := strengths[j]
		stencil(p.points[j], length, width, func(i int, weight T) {
			grid[i] = grid[i].Add(c.Mul(NewComplex(weight, 0)))
		})
	}
	transform(grid, p.sign)
	middle, nd := p.n/2, newNodes(width)
	for i := 0; i < p.n; i++ {
		out[modeTarget(p.modeOrder, i, p.n)] = coefficient(grid, i, middle, nd)
	}
	return nil
}

// Execute2 runs the type 2 transform with the plan, for each new vector of
// modes: out[j] = sum over k of modes[k] e^(sign i k points[j]), modes in the
// order of the plan (the Rust function Plan1::execute2).
//
// It returns a *LengthError that names modes or out for a wrong length, and an
// *InvalidInputError that names modes for a value that is not finite. On error
// out is unchanged.
func (p *Plan1[T]) Execute2(modes, out []Complex[T]) error {
	if err := checkInputs(p.points, modes, p.n, "modes"); err != nil {
		return err
	}
	if err := outputLen(len(out), len(p.points), "out"); err != nil {
		return err
	}
	grid, width, err := work(p.scratch, p.n, p.eps)
	if err != nil {
		return err
	}
	n, order := p.n, p.modeOrder
	modeGrid(n, func(i int) Complex[T] { return modes[modeTarget(order, i, n)] }, p.sign, grid, width)
	for _, j := range p.order[:len(p.points)] {
		out[j] = interpolate(p.points[j], grid, width)
	}
	return nil
}

// rotateLeft moves the items of v to the left by k places, in a ring.
func rotateLeft[S any](v []S, k int) {
	if len(v) == 0 {
		return
	}
	k %= len(v)
	slices.Reverse(v[:k])
	slices.Reverse(v[k:])
	slices.Reverse(v)
}

// Execute1U is Execute1 plus the variance of each mode (the Rust function
// Plan1::execute1_u). out has the same bits as Execute1. The scratch must fit
// 2 n + 1 modes. variance is in the order of the plan. The units of variance
// are the squares of the units of the strengths.
//
// It returns the errors of Nufft1U. On error out and variance are unchanged.
func (p *Plan1[T]) Execute1U(
	strengths []Complex[T], stdDev InputStdDev[T], out []Complex[T], variance []ComplexVariance[T],
) error {
	if err := outputLen(len(out), p.n, "out"); err != nil {
		return err
	}
	if err := Nufft1U(p.points, strengths, stdDev, p.sign, p.eps, out, variance, p.scratch); err != nil {
		return err
	}
	if p.modeOrder == ModeOrderFft {
		rotateLeft(variance, p.n/2)
	}
	return p.Execute1(strengths, out)
}

// Execute2U is Execute2 plus the variance of each output value (the Rust
// function Plan1::execute2_u). It works only with ModeOrderRising.
//
// It returns an *InvalidInputError that names mode_order for the Fft order,
// and the errors of Nufft2U.
func (p *Plan1[T]) Execute2U(
	modes []Complex[T], stdDev InputStdDev[T], out []Complex[T], variance []ComplexVariance[T],
) error {
	if p.modeOrder != ModeOrderRising {
		return invalid("mode_order", "must be Rising for uncertainties")
	}
	if err := Nufft2U(p.points, modes, stdDev, p.sign, p.eps, out, variance, p.scratch); err != nil {
		return err
	}
	return p.Execute2(modes, out)
}

// BatchSetup is the shape of a batch: how many vectors, and how to transform
// each (the Rust BatchSetup).
type BatchSetup[T Float] struct {
	// Count is the number of vectors. It must not be zero.
	Count int
	// Sign is the sign of the exponent.
	Sign Sign
	// Eps is the tolerance, see ScratchLen.
	Eps T
	// ModeOrder is the order of the modes in the input or the output.
	ModeOrder ModeOrder
}

// Memory is the memory of the caller for a batch (the Rust Memory).
type Memory[T Float] struct {
	// Order holds point numbers; at least as long as the points.
	Order []int
	// Scratch is the grid, see ScratchLen.
	Scratch []Complex[T]
}

// vectorOf gives vector k of a batch of vectors with each items, or nothing.
func vectorOf[S any](all []S, k, each int) []S {
	if (k+1)*each > len(all) {
		return nil
	}
	return all[k*each : (k+1)*each]
}

// batchLen checks the length of a batch of count vectors with each items.
func batchLen(count, each, found int, name string) error {
	if each != 0 && count > math.MaxInt/each {
		return &OverflowError{Function: "batch"}
	}
	return outputLen(found, count*each, name)
}

// newBatchPlan makes a plan and gives it the points.
func newBatchPlan[T Float](points []T, n int, setup BatchSetup[T], memory Memory[T]) (*Plan1[T], error) {
	plan, err := NewPlan1(n, setup.Eps, setup.Sign, setup.ModeOrder, memory.Order, memory.Scratch)
	if err != nil {
		return nil, err
	}
	return plan, plan.SetPoints(points)
}

// batchSizes checks count and gives the size of one vector.
func batchSizes(count, total int) (int, error) {
	if count == 0 {
		return 0, invalid("count", "must not be zero")
	}
	return total / count, nil
}

// Nufft1Batch runs the type 1 transform on many strength vectors that share
// the same points (the Rust function nufft1_batch). Each result is
// len(out)/Count long, in the order setup.ModeOrder:
// out[k] = sum over j of strengths[j] e^(sign i k points[j]). Each vector
// gives the same bits as Plan1.Execute1 for it alone.
//
// It returns an *InvalidInputError that names count for Count = 0, a
// *LengthError that names strengths or out for a length that does not fit
// Count, an *OverflowError, and the errors of NewPlan1 and Plan1.Execute1.
func Nufft1Batch[T Float](
	points []T, strengths []Complex[T], setup BatchSetup[T], out []Complex[T], memory Memory[T],
) error {
	n, err := batchSizes(setup.Count, len(out))
	if err != nil {
		return err
	}
	if err := batchLen(setup.Count, n, len(out), "out"); err != nil {
		return err
	}
	if err := batchLen(setup.Count, len(points), len(strengths), "strengths"); err != nil {
		return err
	}
	plan, err := newBatchPlan(points, n, setup, memory)
	if err != nil {
		return err
	}
	for k := 0; k < setup.Count; k++ {
		if err := plan.Execute1(vectorOf(strengths, k, len(points)), out[k*n:(k+1)*n]); err != nil {
			return err
		}
	}
	return nil
}

// Nufft2Batch runs the type 2 transform on many mode vectors that share the
// same points (the Rust function nufft2_batch). Each result has len(points)
// items: out[j] = sum over k of modes[k] e^(sign i k points[j]). Each vector
// gives the same bits as Plan1.Execute2 for it alone.
//
// It returns an *InvalidInputError that names count for Count = 0, a
// *LengthError that names modes or out for a length that does not fit Count,
// an *OverflowError, and the errors of NewPlan1 and Plan1.Execute2.
func Nufft2Batch[T Float](
	points []T, modes []Complex[T], setup BatchSetup[T], out []Complex[T], memory Memory[T],
) error {
	n, err := batchSizes(setup.Count, len(modes))
	if err != nil {
		return err
	}
	if err := batchLen(setup.Count, n, len(modes), "modes"); err != nil {
		return err
	}
	if err := batchLen(setup.Count, len(points), len(out), "out"); err != nil {
		return err
	}
	plan, err := newBatchPlan(points, n, setup, memory)
	if err != nil {
		return err
	}
	m := len(points)
	for k := 0; k < setup.Count; k++ {
		if err := plan.Execute2(vectorOf(modes, k, n), out[k*m:(k+1)*m]); err != nil {
			return err
		}
	}
	return nil
}

// sharedStdDev checks that the batch uncertainties do not depend on the
// vector.
func sharedStdDev[T Float](stdDev InputStdDev[T]) error {
	for _, p := range stdDev.Points {
		if p != 0 {
			return invalid("std_dev", "point uncertainties must be zero in a batch")
		}
	}
	return nil
}

// Nufft1BatchU is Nufft1Batch with the variance of each mode (the Rust function
// nufft1_batch_u). One stdDev serves all vectors. The uncertainties of the
// positions must be zero, so the variances do not depend on the strengths:
// variance has one result of len(out)/Count items, computed one time. The
// scratch must fit 2 n + 1 modes. The values have the same bits as Nufft1Batch.
//
// It returns the errors of Nufft1Batch, a *LengthError that names variance,
// and an *InvalidInputError or *LengthError that names std_dev for a bad list
// or a point uncertainty that is not zero.
func Nufft1BatchU[T Float](
	points []T, strengths []Complex[T], stdDev InputStdDev[T], setup BatchSetup[T],
	out []Complex[T], variance []ComplexVariance[T], memory Memory[T],
) error {
	if err := sharedStdDev(stdDev); err != nil {
		return err
	}
	if err := deviations(stdDev, len(points), len(points)); err != nil {
		return err
	}
	n, err := batchSizes(setup.Count, len(out))
	if err != nil {
		return err
	}
	if err := batchLen(setup.Count, n, len(out), "out"); err != nil {
		return err
	}
	if err := batchLen(setup.Count, len(points), len(strengths), "strengths"); err != nil {
		return err
	}
	if err := outputLen(len(variance), n, "variance"); err != nil {
		return err
	}
	plan, err := newBatchPlan(points, n, setup, memory)
	if err != nil {
		return err
	}
	if err := plan.Execute1U(vectorOf(strengths, 0, len(points)), stdDev, out[:n], variance); err != nil {
		return err
	}
	for k := 1; k < setup.Count; k++ {
		if err := plan.Execute1(vectorOf(strengths, k, len(points)), out[k*n:(k+1)*n]); err != nil {
			return err
		}
	}
	return nil
}

// Nufft2BatchU is Nufft2Batch with the variance of each output value (the Rust
// function nufft2_batch_u), for ModeOrderRising only. One stdDev serves all
// vectors. The uncertainties of the positions must be zero: variance has one
// result of len(points) items, computed one time. The values have the same bits
// as Nufft2Batch.
//
// It returns the errors of Nufft2Batch, an *InvalidInputError that names
// mode_order for the Fft order, and an *InvalidInputError or *LengthError that
// names std_dev for a bad list or a point uncertainty that is not zero.
func Nufft2BatchU[T Float](
	points []T, modes []Complex[T], stdDev InputStdDev[T], setup BatchSetup[T],
	out []Complex[T], variance []ComplexVariance[T], memory Memory[T],
) error {
	if err := sharedStdDev(stdDev); err != nil {
		return err
	}
	n, err := batchSizes(setup.Count, len(modes))
	if err != nil {
		return err
	}
	if err := batchLen(setup.Count, n, len(modes), "modes"); err != nil {
		return err
	}
	if err := batchLen(setup.Count, len(points), len(out), "out"); err != nil {
		return err
	}
	if setup.ModeOrder != ModeOrderRising {
		return invalid("mode_order", "must be Rising for uncertainties")
	}
	plan, err := newBatchPlan(points, n, setup, memory)
	if err != nil {
		return err
	}
	m := len(points)
	if err := plan.Execute2U(vectorOf(modes, 0, n), stdDev, out[:m], variance); err != nil {
		return err
	}
	for k := 1; k < setup.Count; k++ {
		if err := plan.Execute2(vectorOf(modes, k, n), out[k*m:(k+1)*m]); err != nil {
			return err
		}
	}
	return nil
}
