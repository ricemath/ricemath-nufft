package nufft

// Tensor Fourier grids: the Go form of src/grid.rs. The last axis varies
// fastest. The Rust code is generic over the number of axes D; this code takes
// the axes as slices and uses the first dim entries of a frequency array.

import "math"

// gridFunction is the name that the Rust errors of the grid sizes give.
const gridFunction = "nufft_grid_scratch_len"

// GridStdDev holds independent standard uncertainties for a tensor transform
// (the Rust GridStdDev). Strengths has one real and imaginary uncertainty for
// each sample, or one pair for all samples. Points has one slice for each
// point, or one slice for all points. Each slice has one standard uncertainty
// for each axis, in radians. All components and all samples are independent.
// Position propagation uses the first derivative. Strength propagation is exact
// up to transform error.
type GridStdDev[T Float] struct {
	// Strengths holds the uncertainties of the complex strengths or modes.
	Strengths []Complex[T]
	// Points holds the uncertainties of each position axis.
	Points [][]T
}

// gridCount gives the checked product of the axis sizes.
func gridCount(shape []int) (int, error) {
	if len(shape) < 2 || len(shape) > 3 {
		return 0, invalid("shape", "needs two or three nonzero axes")
	}
	for _, v := range shape {
		if v <= 0 {
			return 0, invalid("shape", "needs two or three nonzero axes")
		}
	}
	n := 1
	for _, v := range shape {
		if n > math.MaxInt/v || n*v > math.MaxUint32 {
			return 0, &OverflowError{Function: gridFunction}
		}
		n *= v
	}
	return n, nil
}

// gridGeom is the tensor work geometry, with doubled frequencies for the
// uncertainty sums.
type gridGeom struct {
	lengths []int
	width   int
	cells   int
	line    int
	nodes   *nodes
}

// gridGeometry selects a kernel width and the oversampled tensor sizes.
func gridGeometry[T Float](shape []int, eps T) (gridGeom, error) {
	if _, err := gridCount(shape); err != nil {
		return gridGeom{}, err
	}
	g := gridGeom{lengths: make([]int, len(shape)), cells: 1}
	for i, n := range shape {
		if n > (math.MaxInt-1)/2 {
			return gridGeom{}, &OverflowError{Function: gridFunction}
		}
		length, err := ScratchLen(2*n+1, eps)
		if err != nil {
			return gridGeom{}, err
		}
		g.lengths[i] = length
		if g.cells > math.MaxInt/length {
			return gridGeom{}, &OverflowError{Function: gridFunction}
		}
		g.cells *= length
		g.line = max(g.line, length)
	}
	g.width = 7
	for threshold := 0.1; threshold > float64(eps)*1.000001; threshold *= 0.1 {
		g.width++
	}
	g.nodes = newNodes(g.width)
	return g, nil
}

// NufftGridScratchLen gives the number of complex scratch cells that the
// two- and three-dimensional fast functions need (the Rust function
// nufft_grid_scratch_len). Call it before any grid function. All grid
// functions, including the uncertainty forms, use this size. The unit is one
// Complex cell. Extra scratch is accepted.
//
// It returns an *InvalidInputError that names shape for zero axes and for a
// number of axes other than two or three, an *InvalidInputError that names eps
// when eps is not finite or is outside [1e-12, 0.1] (float64) or [1e-5, 0.1]
// (float32), and an *OverflowError when a size does not fit.
func NufftGridScratchLen[T Float](shape []int, eps T) (int, error) {
	g, err := gridGeometry(shape, eps)
	if err != nil {
		return 0, err
	}
	if g.cells > math.MaxInt-g.line {
		return 0, &OverflowError{Function: gridFunction}
	}
	return g.cells + g.line, nil
}

// gridLength checks an exact slice length.
func gridLength(found, expected int, name string) error {
	if found != expected {
		return &LengthError{Name: name, Expected: expected, Found: found}
	}
	return nil
}

// gridValidate runs all checks, in the order of the Rust code, before any
// output is written. points is flat with dim values for each point.
func gridValidate[T Float](
	points []T, dim int, values []Complex[T], shape []int, eps T, out, scratch int, typeOne bool,
) (gridGeom, error) {
	modes, err := gridCount(shape)
	if err != nil {
		return gridGeom{}, err
	}
	name, wantValues, wantOut := "modes", modes, len(points)/dim
	if typeOne {
		name, wantValues, wantOut = "strengths", len(points)/dim, modes
	}
	if err := gridLength(len(values), wantValues, name); err != nil {
		return gridGeom{}, err
	}
	if err := gridLength(out, wantOut, "out"); err != nil {
		return gridGeom{}, err
	}
	for _, x := range points {
		if !isFinite(x) {
			return gridGeom{}, invalid("points", "must be finite")
		}
	}
	for _, c := range values {
		if !isFinite(c.Re) || !isFinite(c.Im) {
			return gridGeom{}, invalid(name, "must be finite")
		}
	}
	needed, err := NufftGridScratchLen(shape, eps)
	if err != nil {
		return gridGeom{}, err
	}
	if scratch < needed {
		return gridGeom{}, &LengthError{Name: "scratch", Expected: needed, Found: scratch}
	}
	return gridGeometry(shape, eps)
}

// tensor is a validated transform: flat points, the shape and the geometry.
type tensor[T Float] struct {
	points []T
	dim    int
	shape  []int
	sign   Sign
	g      gridGeom
}

// count is the number of points.
func (p *tensor[T]) count() int { return len(p.points) / p.dim }

// point is the position of point j.
func (p *tensor[T]) point(j int) []T { return p.points[j*p.dim : (j+1)*p.dim] }

// frequency gives the signed frequencies of a flat rising mode.
func (p *tensor[T]) frequency(flat int) [3]float64 {
	var k [3]float64
	for a := p.dim - 1; a >= 0; a-- {
		n := p.shape[a]
		k[a] = asFloat(flat%n) - asFloat(n/2)
		flat /= n
	}
	return k
}

// coefficient gives the wrapped tensor index and the deconvolution factor of
// one mode.
func (p *tensor[T]) coefficient(k [3]float64, factor float64) (int, float64) {
	index, response0 := 0, 1.0
	for a := 0; a < p.dim; a++ {
		v := float64(k[a] * factor)
		n := p.g.lengths[a]
		absolute := int(math.Abs(v))
		wrapped := absolute
		if v < 0 {
			wrapped = n - absolute
		}
		index = index*n + wrapped
		response0 *= response(v, n, p.g.nodes)
	}
	return index, 1.0 / response0
}

// gridCell is the index and the weight of one stencil cell on one axis.
type gridCell[T Float] struct {
	index  int
	weight T
}

// stencil visits the tensor product of the compact stencils of one axis each.
func (p *tensor[T]) stencil(point []T, factor float64, visit func(int, T)) {
	// The smallest accepted epsilon gives width 18, hence at most 19 cells.
	var weights [3][19]gridCell[T]
	for a := 0; a < p.dim; a++ {
		next := 0
		x := fromF64[T](float64(angle(point[a]) * factor))
		stencil(x, p.g.lengths[a], p.g.width, func(j int, w T) {
			if next < len(weights[a]) {
				weights[a][next] = gridCell[T]{index: j, weight: w}
			}
			next++
		})
	}
	gridWalk(weights[:p.dim], p.g.lengths, p.g.width+1, 0, 1, visit)
}

// gridWalk walks the cached tensor weights.
func gridWalk[T Float](
	axes [][19]gridCell[T], lengths []int, used, index int, weight T, visit func(int, T),
) {
	if len(axes) == 0 {
		visit(index, weight)
		return
	}
	for _, c := range axes[0][:used] {
		gridWalk(axes[1:], lengths[1:], used, index*lengths[0]+c.index, T(weight*c.weight), visit)
	}
}

// spread spreads generated values on the grid, then takes each axis Fourier sum.
func (p *tensor[T]) spread(value func(int) Complex[T], grid, line []Complex[T]) {
	clear(grid)
	for j := 0; j < p.count(); j++ {
		c := value(j)
		p.stencil(p.point(j), 1.0, func(i int, w T) {
			grid[i] = grid[i].Add(c.Mul(NewComplex(w, 0)))
		})
	}
	p.transform(grid, line)
}

// read gives one Fourier coefficient after spreading.
func (p *tensor[T]) read(grid []Complex[T], k [3]float64, factor float64) Complex[T] {
	i, scale := p.coefficient(k, factor)
	return grid[i].Mul(NewComplex(fromF64[T](scale), 0))
}

// modes fills the deconvolved modes, then takes each axis Fourier sum.
func (p *tensor[T]) modes(value func(int) Complex[T], grid, line []Complex[T]) {
	clear(grid)
	count, _ := gridCount(p.shape)
	for i := 0; i < count; i++ {
		j, scale := p.coefficient(p.frequency(i), 1.0)
		grid[j] = value(i).Mul(NewComplex(fromF64[T](scale), 0))
	}
	p.transform(grid, line)
}

// interpolate interpolates a point from the periodic tensor grid.
func (p *tensor[T]) interpolate(point []T, grid []Complex[T], factor float64) Complex[T] {
	var sum Complex[T]
	p.stencil(point, factor, func(j int, w T) {
		sum = sum.Add(grid[j].Mul(NewComplex(w, 0)))
	})
	return sum
}

// transform takes the Fourier sum along each axis, the last axis first. The
// line buffer has the largest axis length.
func (p *tensor[T]) transform(grid, line []Complex[T]) {
	stride := 1
	for a := p.dim - 1; a >= 0; a-- {
		length := p.g.lengths[a]
		for start := 0; start+length*stride <= len(grid); start += length * stride {
			block := grid[start : start+length*stride]
			for offset := 0; offset < stride; offset++ {
				for j := 0; j < length; j++ {
					line[j] = block[offset+j*stride]
				}
				transform(line[:length], p.sign)
				for j := 0; j < length; j++ {
					block[offset+j*stride] = line[j]
				}
			}
		}
		stride *= length
	}
}

// execute is the common value transform. The geometry has been validated.
func (p *tensor[T]) execute(values, out, scratch []Complex[T], typeOne bool) {
	grid, line := scratch[:p.g.cells], scratch[p.g.cells:]
	value := func(j int) Complex[T] { return values[j] }
	if typeOne {
		p.spread(value, grid, line)
		for i := range out {
			out[i] = p.read(grid, p.frequency(i), 1.0)
		}
		return
	}
	p.modes(value, grid, line)
	for j := range out {
		out[j] = p.interpolate(p.point(j), grid, 1.0)
	}
}

// gridRun is the common body of the four value functions.
func gridRun[T Float](
	points []T, dim int, values []Complex[T], shape []int, sign Sign, eps T,
	out, scratch []Complex[T], typeOne bool,
) error {
	g, err := gridValidate(points, dim, values, shape, eps, len(out), len(scratch), typeOne)
	if err != nil {
		return err
	}
	p := &tensor[T]{points: points, dim: dim, shape: shape, sign: sign, g: g}
	p.execute(values, out, scratch, typeOne)
	return nil
}

// flatten2 gives the flat points of a list of two-axis points.
func flatten2[T Float](points [][2]T) []T {
	flat := make([]T, 0, 2*len(points))
	for _, p := range points {
		flat = append(flat, p[:]...)
	}
	return flat
}

// flatten3 gives the flat points of a list of three-axis points.
func flatten3[T Float](points [][3]T) []T {
	flat := make([]T, 0, 3*len(points))
	for _, p := range points {
		flat = append(flat, p[:]...)
	}
	return flat
}

// gridDeviations validates both uncertainty lists with the shared name
// std_dev. Each position item needs one value for each axis.
func gridDeviations[T Float](stdDev GridStdDev[T], samples, points, dim int) error {
	if l := len(stdDev.Strengths); l != 1 {
		if err := gridLength(l, samples, "std_dev"); err != nil {
			return err
		}
	}
	if l := len(stdDev.Points); l != 1 {
		if err := gridLength(l, points, "std_dev"); err != nil {
			return err
		}
	}
	good := func(v T) bool { return isFinite(v) && v >= 0 }
	for _, s := range stdDev.Strengths {
		if !good(s.Re) || !good(s.Im) {
			return invalid("std_dev", "must be finite and not negative")
		}
	}
	for _, p := range stdDev.Points {
		if err := gridLength(len(p), dim, "std_dev"); err != nil {
			return err
		}
		for _, v := range p {
			if !good(v) {
				return invalid("std_dev", "must be finite and not negative")
			}
		}
	}
	return nil
}

// gridAdd adds a rank-one derivative covariance.
func gridAdd[T Float](to *ComplexVariance[T], d Complex[T]) {
	to.Re += T(d.Re * d.Re)
	to.Im += T(d.Im * d.Im)
	to.Covariance += T(d.Re * d.Im)
}

// sampleVariance propagates independent sample errors through a doubled
// Fourier transform.
func (p *tensor[T]) sampleVariance(
	stdDev GridStdDev[T], variance []ComplexVariance[T], scratch []Complex[T], typeOne bool,
) {
	grid, line := scratch[:p.g.cells], scratch[p.g.cells:]
	samples := p.count()
	if !typeOne {
		samples, _ = gridCount(p.shape)
	}
	total := squares(stdDev.Strengths, samples)
	value := differences(stdDev.Strengths)
	if typeOne {
		p.spread(value, grid, line)
	} else {
		p.modes(value, grid, line)
	}
	half := fromF64[T](0.5)
	for i := range variance {
		var q Complex[T]
		if typeOne {
			q = p.read(grid, p.frequency(i), 2.0)
		} else {
			q = p.interpolate(p.point(i), grid, 2.0)
		}
		variance[i] = ComplexVariance[T]{
			Re:         T(half * T(total+q.Re)),
			Im:         T(half * T(total-q.Re)),
			Covariance: T(half * q.Im),
		}
	}
}

// positionsOne adds the type 1 position covariance: two doubled-frequency
// sums for each axis.
func (p *tensor[T]) positionsOne(
	values []Complex[T], stdDev GridStdDev[T], variance []ComplexVariance[T], scratch []Complex[T],
) {
	grid, line := scratch[:p.g.cells], scratch[p.g.cells:]
	half := fromF64[T](0.5)
	for axis := 0; axis < p.dim; axis++ {
		move := func(j int) T { return deviation(stdDev.Points, j)[axis] }
		p.spread(func(j int) Complex[T] {
			c, m := values[j], move(j)
			diff := T(T(c.Im*c.Im) - T(c.Re*c.Re))
			cross := T(T(-fromF64[T](2.0)*c.Re) * c.Im)
			return NewComplex(T(T(diff*m)*m), T(T(cross*m)*m))
		}, grid, line)
		var total T
		for j, c := range values {
			m := move(j)
			sum := T(T(c.Re*c.Re) + T(c.Im*c.Im))
			total += T(T(sum*m) * m)
		}
		for i, to := range variance {
			k := p.frequency(i)
			q := p.read(grid, k, 2.0)
			v := fromF64[T](k[axis])
			scale := T(T(v*v) * half)
			to.Re += T(scale * T(total+q.Re))
			to.Im += T(scale * T(total-q.Re))
			to.Covariance += T(scale * q.Im)
			variance[i] = to
		}
	}
}

// positionsTwo adds the type 2 position covariance: one derivative transform
// for each axis.
func (p *tensor[T]) positionsTwo(
	values []Complex[T], stdDev GridStdDev[T], variance []ComplexVariance[T], scratch []Complex[T],
) {
	grid, line := scratch[:p.g.cells], scratch[p.g.cells:]
	for axis := 0; axis < p.dim; axis++ {
		p.modes(func(j int) Complex[T] {
			c := values[j]
			k := fromF64[T](p.frequency(j)[axis])
			return NewComplex(T(-k*c.Im), T(k*c.Re))
		}, grid, line)
		for j := 0; j < p.count() && j < len(variance); j++ {
			m := deviation(stdDev.Points, j)[axis]
			gridAdd(&variance[j], p.interpolate(p.point(j), grid, 1.0).Mul(NewComplex(m, 0)))
		}
	}
}

// gridRunU is the common body of the four uncertainty functions.
func gridRunU[T Float](
	points []T, dim int, values []Complex[T], shape []int, stdDev GridStdDev[T], sign Sign, eps T,
	out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T], typeOne bool,
) error {
	g, err := gridValidate(points, dim, values, shape, eps, len(out), len(scratch), typeOne)
	if err != nil {
		return err
	}
	if err := gridDeviations(stdDev, len(values), len(points)/dim, dim); err != nil {
		return err
	}
	if err := gridLength(len(variance), len(out), "variance"); err != nil {
		return err
	}
	p := &tensor[T]{points: points, dim: dim, shape: shape, sign: sign, g: g}
	p.execute(values, out, scratch, typeOne)
	p.sampleVariance(stdDev, variance, nil, scratch, typeOne)
	if typeOne {
		p.positionsOne(values, stdDev, variance, scratch)
	} else {
		p.positionsTwo(values, stdDev, variance, scratch)
	}
	return nil
}

// Nufft12d is the type 1 transform for points in the plane (the Rust function
// nufft1_2d): it turns strengths at scattered points (x, y) into a
// two-dimensional block of Fourier modes. out[i] = sum over j of strengths[j]
// e^(sign i (kx x_j + ky y_j)), where k rises from -shape[axis]/2 on each axis
// and the last axis varies fastest. Points are angles in radians, reduced
// modulo 2 pi. The tensor kernel uses an oversampled grid and a Fourier sum
// along each axis. Get scratch from NufftGridScratchLen.
//
// It returns an *InvalidInputError that names points, strengths, shape or eps,
// a *LengthError that names strengths, out or scratch, and an *OverflowError for
// sizes that do not fit. out is then unchanged.
func Nufft12d[T Float](
	points [][2]T, strengths []Complex[T], shape [2]int, sign Sign, eps T, out, scratch []Complex[T],
) error {
	return gridRun(flatten2(points), 2, strengths, shape[:], sign, eps, out, scratch, true)
}

// Nufft12dU is Nufft12d plus the uncertainty of each mode (the Rust function
// nufft1_2d_u). Use it when the strengths or the positions are measured values
// with errors. Strength variances use the exact linear rule through doubled
// frequencies; position variances use the first derivative; all components,
// samples and axes are independent. The values have the same bits as Nufft12d.
// Zero uncertainties give zero covariance. The positions are in radians.
//
// It returns the errors of Nufft12d. The std_dev lists need one item or one
// item for each sample or point; each component must be finite and not
// negative; a position item needs one value for each axis. These errors name
// std_dev. variance must have the length of out and, if not, the error names
// variance. out and variance are then unchanged.
func Nufft12dU[T Float](
	points [][2]T, strengths []Complex[T], shape [2]int, stdDev GridStdDev[T], sign Sign, eps T,
	out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T],
) error {
	return gridRunU(flatten2(points), 2, strengths, shape[:], stdDev, sign, eps, out, variance, scratch, true)
}

// Nufft22d is the type 2 transform for points in the plane (the Rust function
// nufft2_2d): it finds the wave sum at scattered points (x, y) from a
// two-dimensional block of modes. out[j] = sum over modes of modes[i]
// e^(sign i (kx x_j + ky y_j)), with k as in Nufft12d. Points are angles in
// radians, reduced modulo 2 pi. Get scratch from NufftGridScratchLen.
//
// It returns an *InvalidInputError that names points, modes, shape or eps, a
// *LengthError that names modes, out or scratch, and an *OverflowError for sizes
// that do not fit. out is then unchanged.
func Nufft22d[T Float](
	points [][2]T, modes []Complex[T], shape [2]int, sign Sign, eps T, out, scratch []Complex[T],
) error {
	return gridRun(flatten2(points), 2, modes, shape[:], sign, eps, out, scratch, false)
}

// Nufft22dU is Nufft22d plus the uncertainty of each output value (the Rust
// function nufft2_2d_u). The propagation rules and the errors are those of
// Nufft12dU, with modes in place of strengths.
func Nufft22dU[T Float](
	points [][2]T, modes []Complex[T], shape [2]int, stdDev GridStdDev[T], sign Sign, eps T,
	out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T],
) error {
	return gridRunU(flatten2(points), 2, modes, shape[:], stdDev, sign, eps, out, variance, scratch, false)
}

// Nufft13d is the type 1 transform for points in space (the Rust function
// nufft1_3d): it turns strengths at scattered points (x, y, z) into a
// three-dimensional block of Fourier modes. The formula, the units and the
// errors are those of Nufft12d with three axes.
func Nufft13d[T Float](
	points [][3]T, strengths []Complex[T], shape [3]int, sign Sign, eps T, out, scratch []Complex[T],
) error {
	return gridRun(flatten3(points), 3, strengths, shape[:], sign, eps, out, scratch, true)
}

// Nufft13dU is Nufft13d plus the uncertainty of each mode (the Rust function
// nufft1_3d_u). The propagation rules and the errors are those of Nufft12dU
// with three axes.
func Nufft13dU[T Float](
	points [][3]T, strengths []Complex[T], shape [3]int, stdDev GridStdDev[T], sign Sign, eps T,
	out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T],
) error {
	return gridRunU(flatten3(points), 3, strengths, shape[:], stdDev, sign, eps, out, variance, scratch, true)
}

// Nufft23d is the type 2 transform for points in space (the Rust function
// nufft2_3d): it finds the wave sum at scattered points (x, y, z) from a
// three-dimensional block of modes. The formula, the units and the errors are
// those of Nufft22d with three axes.
func Nufft23d[T Float](
	points [][3]T, modes []Complex[T], shape [3]int, sign Sign, eps T, out, scratch []Complex[T],
) error {
	return gridRun(flatten3(points), 3, modes, shape[:], sign, eps, out, scratch, false)
}

// Nufft23dU is Nufft23d plus the uncertainty of each output value (the Rust
// function nufft2_3d_u). The propagation rules and the errors are those of
// Nufft22dU with three axes.
func Nufft23dU[T Float](
	points [][3]T, modes []Complex[T], shape [3]int, stdDev GridStdDev[T], sign Sign, eps T,
	out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T],
) error {
	return gridRunU(flatten3(points), 3, modes, shape[:], stdDev, sign, eps, out, variance, scratch, false)
}
