package nufft

// Fourier sums at arbitrary target frequencies: the Go form of src/targets.rs.
// The Rust code is generic over the number of axes D; this code takes each
// point as a slice and reads D from the length of the first point.

import "math"

// t3Real is an index as a float64; a value above 32 bits is cut to 32 bits.
func t3Real(n int) float64 {
	if n < 0 || int64(n) > math.MaxUint32 {
		return float64(uint32(math.MaxUint32))
	}
	return float64(n)
}

// t3Index is the integer part of a float that is not negative. It reads the
// bits of the float, as the Rust code does; a negative float gives 0.
func t3Index(v float64) int {
	bits := math.Float64bits(v)
	exponent := int((bits>>52)&0x7ff) - 1023
	if exponent < 0 {
		return 0
	}
	mantissa := (bits & (1<<52 - 1)) | 1<<52
	shift := 52 - exponent
	if shift < 0 || shift > 63 {
		shift = 52
	}
	return int(float64(mantissa >> uint(shift)))
}

// t3Phase is e^(i angle) or e^(-i angle) as a Complex of T.
func t3Phase[T Float](angle float64, sign Sign) Complex[T] {
	s, c := math.Sincos(angle)
	if sign != SignPlus {
		s = -s
	}
	return NewComplex(fromF64[T](c), fromF64[T](s))
}

// t3Response is the Fourier transform of the Gaussian at v.
func t3Response(v, alpha float64) float64 {
	return math.Sqrt(math.Pi/alpha) * math.Exp(float64(-v*v)/(4.0*alpha))
}

// t3Axis is the one-dimensional weights of the stencil of one axis.
type t3Axis struct {
	index  []int
	weight []float64
}

// t3Stencil visits the cells of the Gaussian stencil around one position of a
// grid with the given shape. The weight is the product of the axis weights.
func t3Stencil(position []float64, shape []int, radius int, alpha float64, visit func(int, float64)) {
	used := 2*radius + 1
	axes := make([]t3Axis, len(position))
	for a, x := range position {
		axes[a] = t3Axis{index: make([]int, used), weight: make([]float64, used)}
		center := math.Floor(x)
		for offset := 0; offset < used; offset++ {
			cell := float64(center+t3Real(offset)) - t3Real(radius)
			distance := cell - x
			n := t3Real(shape[a])
			axes[a].index[offset] = t3Index(math.Mod(cell+n, n))
			axes[a].weight[offset] = math.Exp(float64(-alpha*distance) * distance)
		}
	}
	t3Walk(axes, shape, 0, 1.0, visit)
}

// t3Walk visits the product of the axis stencils, the last axis fastest.
func t3Walk(axes []t3Axis, shape []int, index int, weight float64, visit func(int, float64)) {
	if len(axes) == 0 {
		visit(index, weight)
		return
	}
	for i, j := range axes[0].index {
		t3Walk(axes[1:], shape[1:], index*shape[0]+j, weight*axes[0].weight[i], visit)
	}
}

// t3Transform takes the Fourier sum along each axis of the grid.
func t3Transform[T Float](grid []Complex[T], shape []int, line []Complex[T], sign Sign) {
	stride := 1
	for a := len(shape) - 1; a >= 0; a-- {
		n := shape[a]
		for start := 0; start+n*stride <= len(grid); start += n * stride {
			block := grid[start : start+n*stride]
			for offset := 0; offset < stride; offset++ {
				for j := 0; j < n; j++ {
					line[j] = block[offset+j*stride]
				}
				transform(line[:n], sign)
				for j := 0; j < n; j++ {
					block[offset+j*stride] = line[j]
				}
			}
		}
		stride *= n
	}
}

// t3Invalid is an error for one input rule.
func t3Invalid(name, reason string) error { return invalid(name, reason) }

// t3Range gives the center and the half width of the values on one axis.
func t3Range[T Float](values [][]T, axis int) (center, half float64) {
	if len(values) == 0 {
		return 0, 0
	}
	low, high := math.Inf(1), math.Inf(-1)
	for _, p := range values {
		x := float64(p[axis])
		low, high = math.Min(low, x), math.Max(high, x)
	}
	return float64(low*0.5) + float64(high*0.5), float64(high*0.5) - float64(low*0.5)
}

// t3Geom is the size of the grids of one transform.
type t3Geom struct {
	dim    int
	center []float64
	target []float64
	step   []float64
	shape  []int
	fft    []int
	cells  int
	modes  int
	radius int
	alpha  float64
	needed int
}

// t3Product gives the product of the sizes, which must fit in 32 bits.
func t3Product(shape []int) (int, error) {
	total := 1
	for _, n := range shape {
		if n != 0 && total > math.MaxUint32/n {
			return 0, t3Invalid("targets", "grid must have fewer than 2^32 cells")
		}
		total *= n
	}
	return total, nil
}

// t3Dimension gives the number of axes of the points and the targets.
func t3Dimension[T Float](points, targets [][]T) (int, error) {
	dim := 0
	for _, set := range []struct {
		name   string
		values [][]T
	}{{"points", points}, {"targets", targets}} {
		for _, p := range set.values {
			if dim == 0 {
				dim = len(p)
			}
			if len(p) != dim || dim < 1 || dim > 3 {
				return 0, t3Invalid(set.name, "dimension must be 1, 2 or 3")
			}
		}
	}
	if dim == 0 {
		dim = 1
	}
	return dim, nil
}

// t3Finite checks that all coordinates are finite.
func t3Finite[T Float](values [][]T, name string) error {
	for _, p := range values {
		for _, x := range p {
			if !isFinite(x) {
				return t3Invalid(name, "must be finite")
			}
		}
	}
	return nil
}

// t3Axes sets the grid of each axis.
func t3Axes[T Float](points, targets [][]T, g *t3Geom) error {
	phaseBound := 0.0
	for axis := 0; axis < g.dim; axis++ {
		x, xr := t3Range(points, axis)
		s, sr := t3Range(targets, axis)
		h := math.Max(xr, 1.0)
		if sr > 0.0 {
			h = math.Min(math.Pi/4/sr, h)
		}
		extent := float64(xr/h+t3Real(g.radius)) + 2.0
		phaseBound += float64(float64((math.Abs(x)+xr)*(math.Abs(s)+sr)) * 2.0)
		if math.IsInf(extent, 0) || math.IsNaN(extent) || extent > float64(math.MaxUint32/4) ||
			math.IsInf(phaseBound, 0) || math.IsNaN(phaseBound) || h == 0.0 {
			return t3Invalid("targets", "range product or phase is too large")
		}
		n := t3Index(math.Ceil(extent))*2 + 1
		fft := 1
		for fft < n*2 {
			fft *= 2
		}
		g.center[axis], g.target[axis], g.step[axis], g.shape[axis], g.fft[axis] = x, s, h, n, fft
	}
	return nil
}

// t3Geometry checks eps and the coordinates and sizes the grids.
func t3Geometry[T Float](points, targets [][]T, eps T) (*t3Geom, error) {
	dim, err := t3Dimension(points, targets)
	if err != nil {
		return nil, err
	}
	if _, err := ScratchLen(1, eps); err != nil {
		return nil, err
	}
	if err := t3Finite(points, "points"); err != nil {
		return nil, err
	}
	if err := t3Finite(targets, "targets"); err != nil {
		return nil, err
	}
	log := -math.Log(float64(eps) * 0.0001)
	alpha := float64(math.Pi*math.Pi) / (2.0 * log)
	g := &t3Geom{
		dim: dim, center: make([]float64, dim), target: make([]float64, dim), step: make([]float64, dim),
		shape: make([]int, dim), fft: make([]int, dim), alpha: alpha,
		radius: t3Index(math.Ceil(math.Sqrt(float64(1.25*log)/alpha))) + 1,
	}
	if err := t3Axes(points, targets, g); err != nil {
		return nil, err
	}
	if g.cells, err = t3Product(g.fft); err != nil {
		return nil, err
	}
	if g.modes, err = t3Product(g.shape); err != nil {
		return nil, err
	}
	g.needed = g.cells + g.modes + slicesMax(g.fft)
	return g, nil
}

// slicesMax is the largest item of a slice that is not empty.
func slicesMax(v []int) int {
	best := 0
	for _, x := range v {
		best = max(best, x)
	}
	return best
}

// Nufft3ScratchLen gives the number of complex scratch cells that Nufft3 and
// Nufft3U need (the Rust function nufft3_scratch_len). The number depends on
// the extent of the points and of the targets: modes of the spread grid plus
// cells of the padded Fourier grid plus one line. The dimension is the length
// of one point (1, 2 or 3). The unit is one Complex cell. Extra scratch is
// accepted.
//
// It returns an *InvalidInputError that names points or targets for a value
// that is not finite or a dimension that is not 1, 2 or 3, that names eps for
// a tolerance out of range, and that names targets when the range product or
// the grid is too large.
func Nufft3ScratchLen[T Float](points [][]T, targets [][]T, eps T) (int, error) {
	g, err := t3Geometry(points, targets, eps)
	if err != nil {
		return 0, err
	}
	return g.needed, nil
}

// t3Dot is the sum of the products of the coordinates, in float64.
func t3Dot[T Float](p, q []T) float64 {
	sum := 0.0
	for i, x := range p {
		sum += float64(float64(x) * float64(q[i]))
	}
	return sum
}

// t3Run holds the inputs that all the sums of one call share.
type t3Run[T Float] struct {
	points, targets [][]T
	sign            Sign
	scratch         []Complex[T]
	g               *t3Geom
}

// execute computes, for each target s, the sum over j of value(j) e^(sign i
// factor p_j s), and gives it to output. Small sums avoid the FFT set up; both
// paths use the same generated values.
func (r *t3Run[T]) execute(value func(int) Complex[T], factor float64, output func(int, Complex[T])) {
	if len(r.points) != 0 && len(r.targets) > 4096/len(r.points) {
		r.fast(value, factor, output)
		return
	}
	for k, s := range r.targets {
		var sum Complex[T]
		for j, p := range r.points {
			sum = sum.Add(value(j).Mul(t3Phase[T](float64(factor*t3Dot(p, s)), r.sign)))
		}
		output(k, sum)
	}
}

// fast is execute with a spread, a Fourier sum and an interpolation.
func (r *t3Run[T]) fast(value func(int) Complex[T], factor float64, output func(int, Complex[T])) {
	g := r.g
	modes, rest := r.scratch[:g.modes], r.scratch[g.modes:]
	grid, line := rest[:g.cells], rest[g.cells:]
	r.spread(value, factor, modes)
	t3TypeTwo(modes, grid, line, g, r.sign)
	position := make([]float64, g.dim)
	for k, s := range r.targets {
		correction := NewComplex(fromF64[T](1), 0)
		for a := range position {
			v := float64(float64(factor*(float64(s[a])-g.target[a])) * g.step[a])
			correction = correction.Mul(NewComplex(fromF64[T](1.0/t3Response(v, g.alpha)), 0))
			position[a] = float64(math.Mod(v/(math.Pi*2)+1.0, 1.0)) * t3Real(g.fft[a])
		}
		var sum Complex[T]
		t3Stencil(position, g.fft, g.radius, g.alpha, func(j int, w float64) {
			sum = sum.Add(grid[j].Mul(NewComplex(fromF64[T](w), 0)))
		})
		shift := 0.0
		for a, x := range s {
			shift += float64(float64(float64(x)*g.center[a]) * factor)
		}
		output(k, sum.Mul(correction).Mul(t3Phase[T](shift, r.sign)))
	}
}

// spread puts the generated values on the grid of modes.
func (r *t3Run[T]) spread(value func(int) Complex[T], factor float64, modes []Complex[T]) {
	g := r.g
	clear(modes)
	position := make([]float64, g.dim)
	for j, p := range r.points {
		shift := 0.0
		for a := range position {
			x := float64(p[a]) - g.center[a]
			shift += float64(float64(x*g.target[a]) * factor)
			position[a] = x/g.step[a] + t3Real(g.shape[a]/2)
		}
		c := value(j).Mul(t3Phase[T](shift, r.sign))
		t3Stencil(position, g.shape, g.radius, g.alpha, func(i int, w float64) {
			modes[i] = modes[i].Add(c.Mul(NewComplex(fromF64[T](w), 0)))
		})
	}
}

// t3TypeTwo deconvolves the modes into the padded grid and takes its Fourier
// sum.
func t3TypeTwo[T Float](modes, grid, line []Complex[T], g *t3Geom, sign Sign) {
	clear(grid)
	for i, c := range modes {
		flat, index, stride, scale := i, 0, 1, 1.0
		for a := g.dim - 1; a >= 0; a-- {
			n, fft := g.shape[a], g.fft[a]
			j := flat % n
			flat /= n
			k := t3Real(j) - t3Real(n/2)
			wrapped := j - n/2
			if j < n/2 {
				wrapped = fft - (n/2 - j)
			}
			index += wrapped * stride
			stride *= fft
			scale /= t3Response(float64(math.Pi*2*k)/t3Real(fft), g.alpha)
		}
		grid[index] = c.Mul(NewComplex(fromF64[T](scale), 0))
	}
	t3Transform(grid, g.fft, line, sign)
}

// t3Validate runs the checks of Nufft3 and Nufft3U before any output changes.
func t3Validate[T Float](
	points [][]T, strengths []Complex[T], targets [][]T, eps T, out, scratch int,
) (*t3Geom, error) {
	if err := outputLen(len(strengths), len(points), "strengths"); err != nil {
		return nil, err
	}
	if err := outputLen(out, len(targets), "out"); err != nil {
		return nil, err
	}
	for _, c := range strengths {
		if !isFinite(c.Re) || !isFinite(c.Im) {
			return nil, t3Invalid("strengths", "must be finite")
		}
	}
	g, err := t3Geometry(points, targets, eps)
	if err != nil {
		return nil, err
	}
	if scratch < g.needed {
		return nil, &LengthError{Name: "scratch", Expected: g.needed, Found: scratch}
	}
	return g, nil
}

// Nufft3 is the type 3 transform, from scattered points to scattered target
// frequencies, to the accuracy eps (the Rust function nufft3):
// out[k] = sum over j of strengths[j] e^(sign i points[j] . targets[k]), with
// the dot product over the axes. The points and the targets are in radians
// and in 1/radian. Small sums are computed directly; large sums use Gaussian
// gridding. Get scratch from Nufft3ScratchLen.
//
// It returns a *LengthError that names strengths, out or scratch, and an
// *InvalidInputError that names strengths, points, targets or eps. out is then
// unchanged.
func Nufft3[T Float](
	points [][]T, strengths []Complex[T], targets [][]T, sign Sign, eps T, out, scratch []Complex[T],
) error {
	g, err := t3Validate(points, strengths, targets, eps, len(out), len(scratch))
	if err != nil {
		return err
	}
	run := &t3Run[T]{points: points, targets: targets, sign: sign, scratch: scratch, g: g}
	run.execute(func(j int) Complex[T] { return strengths[j] }, 1.0, func(k int, v Complex[T]) { out[k] = v })
	return nil
}

// t3Deviation broadcasts a standard uncertainty: the only item for a list of
// one item, else item i; a missing item is the zero value.
func t3Deviation[S any](values []S, i int) S {
	if len(values) == 1 {
		i = 0
	}
	if i < len(values) {
		return values[i]
	}
	var zero S
	return zero
}

// t3Deviations validates both uncertainty lists with the name std_dev.
func t3Deviations[T Float](stdDev GridStdDev[T], count, dim int) error {
	for _, n := range []int{len(stdDev.Strengths), len(stdDev.Points)} {
		if n != 1 {
			if err := outputLen(n, count, "std_dev"); err != nil {
				return err
			}
		}
	}
	good := func(v T) bool { return isFinite(v) && v >= 0 }
	for _, s := range stdDev.Strengths {
		if !good(s.Re) || !good(s.Im) {
			return t3Invalid("std_dev", "must be finite and not negative")
		}
	}
	for _, p := range stdDev.Points {
		if err := outputLen(len(p), dim, "std_dev"); err != nil {
			return err
		}
		for _, v := range p {
			if !good(v) {
				return t3Invalid("std_dev", "must be finite and not negative")
			}
		}
	}
	return nil
}

// sampleVariance sets the part of the variance that the strengths give.
func (r *t3Run[T]) sampleVariance(stdDev GridStdDev[T], variance []ComplexVariance[T]) {
	var total T
	for j := range r.points {
		s := t3Deviation(stdDev.Strengths, j)
		total = T(total+T(s.Re*s.Re)) + T(s.Im*s.Im)
	}
	half := fromF64[T](0.5)
	r.execute(func(j int) Complex[T] {
		s := t3Deviation(stdDev.Strengths, j)
		return NewComplex(T(s.Re*s.Re)-T(s.Im*s.Im), 0)
	}, 2.0, func(k int, q Complex[T]) {
		variance[k] = ComplexVariance[T]{
			Re:         T(half * T(total+q.Re)),
			Im:         T(half * T(total-q.Re)),
			Covariance: T(half * q.Im),
		}
	})
}

// positionVariance adds the part of the variance that the positions give.
func (r *t3Run[T]) positionVariance(strengths []Complex[T], stdDev GridStdDev[T], variance []ComplexVariance[T]) {
	for axis := 0; axis < r.g.dim; axis++ {
		value := func(j int) Complex[T] {
			var p T
			if row := t3Deviation(stdDev.Points, j); axis < len(row) {
				p = row[axis]
			}
			return strengths[j].Mul(NewComplex(p, 0))
		}
		var total T
		for j := range r.points {
			v := value(j)
			total = T(total+T(v.Re*v.Re)) + T(v.Im*v.Im)
		}
		r.execute(func(j int) Complex[T] {
			v := value(j)
			return v.Mul(v)
		}, 2.0, func(k int, q Complex[T]) {
			s := r.targets[k][axis]
			half := T(T(s*s) * fromF64[T](0.5))
			variance[k].Re += T(half * T(total-q.Re))
			variance[k].Im += T(half * T(total+q.Re))
			variance[k].Covariance -= T(half * q.Im)
		})
	}
}

// Nufft3U is Nufft3 plus the variance of each output value (the Rust function
// nufft3_u), for strengths and positions that are measured values. The part of
// the strengths is exact linear propagation. The part of the positions is the
// first derivative with respect to each axis; it needs the target times the
// uncertainty small against 1. stdDev.Strengths has one pair for each point or
// one pair for all; stdDev.Points has one slice (one value for each axis) for
// each point or one for all. The values of out have the same bits as Nufft3.
// The units of variance are the squares of the units of the strengths.
//
// It returns the errors of Nufft3, a *LengthError or an *InvalidInputError that
// names std_dev for a wrong length or an invalid value, and a *LengthError that
// names variance. The outputs are then unchanged.
func Nufft3U[T Float](
	points [][]T, strengths []Complex[T], targets [][]T, stdDev GridStdDev[T], sign Sign, eps T,
	out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T],
) error {
	g, err := t3Validate(points, strengths, targets, eps, len(out), len(scratch))
	if err != nil {
		return err
	}
	if err := t3Deviations(stdDev, len(points), g.dim); err != nil {
		return err
	}
	if err := outputLen(len(variance), len(targets), "variance"); err != nil {
		return err
	}
	run := &t3Run[T]{points: points, targets: targets, sign: sign, scratch: scratch, g: g}
	run.execute(func(j int) Complex[T] { return strengths[j] }, 1.0, func(k int, v Complex[T]) { out[k] = v })
	run.sampleVariance(stdDev, variance)
	run.positionVariance(strengths, stdDev, variance)
	return nil
}
