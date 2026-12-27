//! Plans: the points are sorted into grid cells one time, then used for many vectors.

use crate::line::{
    Nodes, cell_of, coefficient, deviations, geometry, inputs, interpolate, invalid, mode_grid,
    nufft1_u, nufft2_u, output_len, stencil, work,
};
use crate::{Complex, ComplexVariance, Error, Float, InputStdDev, Sign, fft};

/// The order of the modes in a vector of modes or of a result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeOrder {
    /// The modes rise from `-n/2` to `n - n/2 - 1`.
    Rising,
    /// The modes are `0, 1, ...`, then the negative modes, as an FFT gives them.
    Fft,
}

/// The position in a vector in `order` of the `Rising` item `i`.
fn target(order: ModeOrder, i: usize, n: usize) -> usize {
    match order {
        ModeOrder::Rising => i,
        ModeOrder::Fft => (i + n - n / 2) % n,
    }
}

/// A plan for one-dimensional transforms of type 1 and 2 with the same points.
///
/// The plan borrows the memory of the caller: `order` holds the sorted point numbers and
/// `scratch` the grid. [`Plan1::set_points`] sorts the points into grid cells one time;
/// [`Plan1::execute1`] and [`Plan1::execute2`] can then run many times.
/// The values of a plan can differ in the last bits from [`crate::nufft1`], because the
/// sum has another order; two runs of one plan give the same bits.
///
/// # Examples
/// ```
/// use ricemath_nufft::{Complex, ModeOrder, Plan1, Sign};
/// let mut order = [0_usize; 1];
/// let mut scratch = [Complex::ZERO; 64];
/// let mut plan = Plan1::new(3, 1e-6_f64, Sign::Plus, ModeOrder::Fft, &mut order, &mut scratch)?;
/// plan.set_points(&[0.0])?;
/// let mut out = [Complex::ZERO; 3];
/// plan.execute1(&[Complex::new(1.0, 0.0)], &mut out)?;
/// assert!((out[0].re - 1.0).abs() < 1e-5);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
#[derive(Debug)]
pub struct Plan1<'a, T> {
    n: usize,
    eps: T,
    sign: Sign,
    mode_order: ModeOrder,
    points: &'a [T],
    order: &'a mut [usize],
    scratch: &'a mut [Complex<T>],
}

impl<'a, T: Float> Plan1<'a, T> {
    /// Makes a plan for one-dimensional transforms of type 1 and 2 with `n` modes. Set the points next.
    ///
    /// A plan for `n` modes. The points come with [`Plan1::set_points`].
    ///
    /// # How it fits
    ///
    /// Next call [`Plan1::set_points`](crate::Plan1::set_points), then
    /// [`Plan1::execute1`](crate::Plan1::execute1) or [`Plan1::execute2`](crate::Plan1::execute2) as
    /// often as you like. The batch functions [`nufft1_batch`](crate::nufft1_batch) and
    /// [`nufft2_batch`](crate::nufft2_batch) do these steps for you.
    ///
    /// Points and position uncertainties are in radians, with point period `2 pi`.
    /// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
    /// The mode order is `ModeOrder::Rising` or `ModeOrder::Fft`, as selected for the plan or batch.
    /// For f32, geometry and kernel coefficients are computed in f64 and rounded at conversion.
    /// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
    /// No published coefficient table is used.
    /// Use `eps` in `[1e-12, 0.1]` for f64 or `[1e-5, 0.1]` for f32.
    /// On error no plan is returned and the buffers are unchanged.
    ///
    /// # Errors
    /// An error names `modes` for `n` = 0, `eps` for a tolerance out of range, and `scratch`
    /// when it is shorter than [`crate::nufft_scratch_len`]`(n, eps)`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_nufft::{BatchSetup, Complex, ComplexVariance, InputStdDev, Memory, ModeOrder, Plan1, Sign, nufft_scratch_len, nufft1_batch_u, nufft2_batch_u};
    /// let eps = 1e-5_f32;
    /// let mut order = [0; 1];
    /// let mut scratch = vec![Complex::ZERO; nufft_scratch_len(7, eps)?];
    /// let mut plan = Plan1::new(3, eps, Sign::Plus, ModeOrder::Rising, &mut order, &mut scratch)?;
    /// plan.set_points(&[0.0])?;
    /// let mut out = [Complex::ZERO; 3];
    /// plan.execute1(&[Complex::new(1.0, 0.0)], &mut out)?;
    /// assert!((out[1].re - 1.0).abs() < eps);
    /// # Ok::<(), ricemath_nufft::Error>(())
    /// ```
    ///
    pub fn new(
        n: usize,
        eps: T,
        sign: Sign,
        mode_order: ModeOrder,
        order: &'a mut [usize],
        scratch: &'a mut [Complex<T>],
    ) -> Result<Self, Error> {
        work(scratch, n, eps)?;
        Ok(Self {
            n,
            eps,
            sign,
            mode_order,
            points: &[],
            order,
            scratch,
        })
    }

    /// Gives a plan its points. It sorts them into grid cells one time.
    ///
    /// Set the points and sort them into grid cells.
    ///
    /// # How it fits
    ///
    /// Call it after [`Plan1::new`](crate::Plan1::new) and before
    /// [`Plan1::execute1`](crate::Plan1::execute1), [`Plan1::execute2`](crate::Plan1::execute2) and the
    /// `_u` forms.
    ///
    /// Points and position uncertainties are in radians, with point period `2 pi`.
    /// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
    /// The mode order is `ModeOrder::Rising` or `ModeOrder::Fft`, as selected for the plan or batch.
    /// For f32, geometry and kernel coefficients are computed in f64 and rounded at conversion.
    /// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
    /// No published coefficient table is used.
    /// Points must be finite and fit the order buffer.
    /// On error the old points and buffers are unchanged.
    ///
    /// # Errors
    /// An error names `points` when a point is not finite, and `order` when the order buffer
    /// is shorter than `points`. On error the old points stay.
    ///
    /// # Examples
    /// ```
    /// use ricemath_nufft::{BatchSetup, Complex, ComplexVariance, InputStdDev, Memory, ModeOrder, Plan1, Sign, nufft_scratch_len, nufft1_batch_u, nufft2_batch_u};
    /// let eps = 1e-5_f32;
    /// let mut order = [0; 1];
    /// let mut scratch = vec![Complex::ZERO; nufft_scratch_len(7, eps)?];
    /// let mut plan = Plan1::new(3, eps, Sign::Plus, ModeOrder::Rising, &mut order, &mut scratch)?;
    /// plan.set_points(&[0.0])?;
    /// let mut out = [Complex::ZERO; 3];
    /// plan.execute1(&[Complex::new(1.0, 0.0)], &mut out)?;
    /// assert!((out[1].re - 1.0).abs() < eps);
    /// # Ok::<(), ricemath_nufft::Error>(())
    /// ```
    ///
    pub fn set_points(&mut self, points: &'a [T]) -> Result<(), Error> {
        if !points.iter().all(|x| x.is_finite()) {
            return Err(invalid("points", "must be finite"));
        }
        let found = self.order.len();
        let order = self.order.get_mut(..points.len()).ok_or(Error::Length {
            name: "order",
            expected: points.len(),
            found,
        })?;
        let (_, len) = geometry(self.n, self.eps)?;
        for (i, to) in order.iter_mut().enumerate() {
            *to = i;
        }
        order.sort_unstable_by_key(|&j| points.get(j).map_or(0, |&x| cell_of(x, len)));
        self.points = points;
        Ok(())
    }

    /// Runs the type 1 transform with the plan. Use it for each new vector of strengths.
    ///
    /// Type 1: `out[k] = sum_j strengths[j] exp(sign i k points[j])` in the order of the plan.
    ///
    /// # How it fits
    ///
    /// The same transform for one call is [`nufft1`](crate::nufft1). Many vectors at once:
    /// [`nufft1_batch`](crate::nufft1_batch). With uncertainties:
    /// [`Plan1::execute1_u`](crate::Plan1::execute1_u). Type 2:
    /// [`Plan1::execute2`](crate::Plan1::execute2).
    ///
    /// Points and position uncertainties are in radians, with point period `2 pi`.
    /// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
    /// The mode order is `ModeOrder::Rising` or `ModeOrder::Fft`, as selected for the plan or batch.
    /// For f32, geometry and kernel coefficients are computed in f64 and rounded at conversion.
    /// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
    /// No published coefficient table is used.
    /// Validation errors leave output buffers unchanged.
    ///
    /// # Errors
    /// An error names `strengths` or `out` for a wrong length, and `strengths` for a value
    /// that is not finite. On error `out` is unchanged.
    ///
    /// # Examples
    /// ```
    /// use ricemath_nufft::{BatchSetup, Complex, ComplexVariance, InputStdDev, Memory, ModeOrder, Plan1, Sign, nufft_scratch_len, nufft1_batch_u, nufft2_batch_u};
    /// let eps = 1e-5_f32;
    /// let mut order = [0; 1];
    /// let mut scratch = vec![Complex::ZERO; nufft_scratch_len(7, eps)?];
    /// let mut plan = Plan1::new(3, eps, Sign::Plus, ModeOrder::Rising, &mut order, &mut scratch)?;
    /// plan.set_points(&[0.0])?;
    /// let mut out = [Complex::ZERO; 3];
    /// plan.execute1(&[Complex::new(1.0, 0.0)], &mut out)?;
    /// assert!((out[1].re - 1.0).abs() < eps);
    /// # Ok::<(), ricemath_nufft::Error>(())
    /// ```
    ///
    /// <!-- bibliography:begin -->
    ///
    /// # References
    ///
    /// - Barnett, A. H., Magland, J., af Klinteberg, L. (2019), A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel: constants, not read.
    /// - Dutt, A., Rokhlin, V. (1993), Fast Fourier Transforms for Nonequispaced Data: algorithm, not read.
    /// - Greengard, L., Lee, J. Y. (2004), Accelerating the Nonuniform Fast Fourier Transform: algorithm, not read.
    /// - Method: `docs/methods/plan.md#plan1execute1`.
    /// <!-- bibliography:end -->
    pub fn execute1(
        &mut self,
        strengths: &[Complex<T>],
        out: &mut [Complex<T>],
    ) -> Result<(), Error> {
        inputs(self.points, strengths, self.points.len(), "strengths")?;
        output_len(out.len(), self.n, "out")?;
        let (grid, width) = work(self.scratch, self.n, self.eps)?;
        grid.fill(Complex::ZERO);
        let len = grid.len();
        for &j in self.order.iter().take(self.points.len()) {
            let c = strengths.get(j).copied().unwrap_or(Complex::ZERO);
            let x = self.points.get(j).copied().unwrap_or(T::ZERO);
            stencil(x, len, width, |i, weight| {
                if let Some(to) = grid.get_mut(i) {
                    *to = *to + c * Complex::new(weight, T::ZERO);
                }
            });
        }
        fft::transform(grid, self.sign);
        let middle = self.n / 2;
        let nodes = Nodes::new(width);
        for i in 0..self.n {
            if let Some(to) = out.get_mut(target(self.mode_order, i, self.n)) {
                *to = coefficient(grid, i, middle, &nodes);
            }
        }
        Ok(())
    }

    /// Runs the type 2 transform with the plan. Use it for each new vector of modes.
    ///
    /// Type 2: `out[j] = sum_k modes[k] exp(sign i k points[j])`, modes in the order of the plan.
    ///
    /// # How it fits
    ///
    /// The same transform for one call is [`nufft2`](crate::nufft2). Many vectors at once:
    /// [`nufft2_batch`](crate::nufft2_batch). With uncertainties:
    /// [`Plan1::execute2_u`](crate::Plan1::execute2_u). Type 1:
    /// [`Plan1::execute1`](crate::Plan1::execute1).
    ///
    /// Points and position uncertainties are in radians, with point period `2 pi`.
    /// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
    /// The mode order is `ModeOrder::Rising` or `ModeOrder::Fft`, as selected for the plan or batch.
    /// For f32, geometry and kernel coefficients are computed in f64 and rounded at conversion.
    /// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
    /// No published coefficient table is used.
    /// Validation errors leave output buffers unchanged.
    ///
    /// # Errors
    /// An error names `modes` or `out` for a wrong length or a value that is not finite.
    /// On error `out` is unchanged.
    ///
    /// # Examples
    /// ```
    /// use ricemath_nufft::{BatchSetup, Complex, ComplexVariance, InputStdDev, Memory, ModeOrder, Plan1, Sign, nufft_scratch_len, nufft1_batch_u, nufft2_batch_u};
    /// let eps = 1e-5_f32;
    /// let mut order = [0; 1];
    /// let mut scratch = vec![Complex::ZERO; nufft_scratch_len(7, eps)?];
    /// let mut plan = Plan1::new(3, eps, Sign::Plus, ModeOrder::Rising, &mut order, &mut scratch)?;
    /// plan.set_points(&[0.0])?;
    /// let mut out = [Complex::ZERO; 1];
    /// plan.execute2(&[Complex::new(1.0, 0.0); 3], &mut out)?;
    /// assert!((out[0].re - 3.0).abs() < eps);
    /// # Ok::<(), ricemath_nufft::Error>(())
    /// ```
    ///
    /// <!-- bibliography:begin -->
    ///
    /// # References
    ///
    /// - Barnett, A. H., Magland, J., af Klinteberg, L. (2019), A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel: constants, not read.
    /// - Dutt, A., Rokhlin, V. (1993), Fast Fourier Transforms for Nonequispaced Data: algorithm, not read.
    /// - Greengard, L., Lee, J. Y. (2004), Accelerating the Nonuniform Fast Fourier Transform: algorithm, not read.
    /// - Method: `docs/methods/plan.md#plan1execute2`.
    /// <!-- bibliography:end -->
    pub fn execute2(&mut self, modes: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error> {
        inputs(self.points, modes, self.n, "modes")?;
        output_len(out.len(), self.points.len(), "out")?;
        let (grid, width) = work(self.scratch, self.n, self.eps)?;
        let (n, mode_order) = (self.n, self.mode_order);
        mode_grid(
            n,
            |i| {
                modes
                    .get(target(mode_order, i, n))
                    .copied()
                    .unwrap_or(Complex::ZERO)
            },
            self.sign,
            grid,
            width,
        );
        for &j in self.order.iter().take(self.points.len()) {
            if let (Some(to), Some(&x)) = (out.get_mut(j), self.points.get(j)) {
                *to = interpolate(x, grid, width);
            }
        }
        Ok(())
    }

    /// [`Plan1::execute1`](crate::Plan1::execute1) plus the uncertainty of each mode.
    ///
    /// [`Plan1::execute1`] with uncertainties, see [`crate::nufft1_u`]. `out` has the same bits
    /// as [`Plan1::execute1`]. The scratch must fit `2 * n + 1` modes. `variance` is in the
    /// order of the plan.
    ///
    /// # How it fits
    ///
    /// The type 2 partner is [`Plan1::execute2_u`](crate::Plan1::execute2_u). The plain form is
    /// [`Plan1::execute1`](crate::Plan1::execute1).
    ///
    /// Points and position uncertainties are in radians, with point period `2 pi`.
    /// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
    /// The mode order is `ModeOrder::Rising` or `ModeOrder::Fft`, as selected for the plan or batch.
    /// For f32, geometry and kernel coefficients are computed in f64 and rounded at conversion.
    /// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
    /// No published coefficient table is used.
    /// Validation errors leave `out` unchanged.
    /// After arithmetic `Error::Overflow`, `out` is not defined.
    /// If the value transform overflows, `variance` has not yet been written.
    ///
    /// # Errors
    /// The errors of [`crate::nufft1_u`]. Validation errors leave `out` and `variance` unchanged.
    ///
    /// # Examples
    /// ```
    /// use ricemath_nufft::{BatchSetup, Complex, ComplexVariance, InputStdDev, Memory, ModeOrder, Plan1, Sign, nufft_scratch_len, nufft1_batch_u, nufft2_batch_u};
    /// let eps = 1e-5_f32;
    /// let mut order = [0; 1];
    /// let mut scratch = vec![Complex::ZERO; nufft_scratch_len(7, eps)?];
    /// let mut plan = Plan1::new(3, eps, Sign::Plus, ModeOrder::Rising, &mut order, &mut scratch)?;
    /// plan.set_points(&[0.0])?;
    /// let sd = InputStdDev { strengths: &[Complex::new(0.1, 0.1)], points: &[0.0] };
    /// let mut out = [Complex::ZERO; 3];
    /// let mut variance = [ComplexVariance::ZERO; 3];
    /// plan.execute1_u(&[Complex::new(1.0, 0.0)], sd, &mut out, &mut variance)?;
    /// assert!((variance[1].re - 0.01).abs() < eps);
    /// assert!((out[1].re - 1.0).abs() < eps);
    /// # Ok::<(), ricemath_nufft::Error>(())
    /// ```
    ///
    /// <!-- bibliography:begin -->
    ///
    /// # References
    ///
    /// Same method as [`Plan1::execute1`]; see its references.
    /// <!-- bibliography:end -->
    pub fn execute1_u(
        &mut self,
        strengths: &[Complex<T>],
        std_dev: InputStdDev<'_, T>,
        out: &mut [Complex<T>],
        variance: &mut [ComplexVariance<T>],
    ) -> Result<(), Error> {
        output_len(out.len(), self.n, "out")?;
        nufft1_u(
            self.points,
            strengths,
            std_dev,
            self.sign,
            self.eps,
            out,
            variance,
            self.scratch,
        )?;
        variance.rotate_left(match self.mode_order {
            ModeOrder::Rising => 0,
            ModeOrder::Fft => self.n / 2,
        });
        self.execute1(strengths, out)
    }

    /// [`Plan1::execute2`](crate::Plan1::execute2) plus the uncertainty of each output value. It works
    /// only with `Rising` order.
    ///
    /// [`Plan1::execute2`] with uncertainties, see [`crate::nufft2_u`]. Only `Rising` order.
    ///
    /// # How it fits
    ///
    /// The type 1 partner is [`Plan1::execute1_u`](crate::Plan1::execute1_u). The plain form is
    /// [`Plan1::execute2`](crate::Plan1::execute2).
    ///
    /// Points and position uncertainties are in radians, with point period `2 pi`.
    /// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
    /// The mode order is `ModeOrder::Rising` or `ModeOrder::Fft`, as selected for the plan or batch.
    /// For f32, geometry and kernel coefficients are computed in f64 and rounded at conversion.
    /// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
    /// No published coefficient table is used.
    /// Validation errors leave output buffers unchanged.
    ///
    /// # Errors
    /// The errors of [`crate::nufft2_u`]. An error names `mode_order` for `Fft` order.
    ///
    /// # Examples
    /// ```
    /// use ricemath_nufft::{BatchSetup, Complex, ComplexVariance, InputStdDev, Memory, ModeOrder, Plan1, Sign, nufft_scratch_len, nufft1_batch_u, nufft2_batch_u};
    /// let eps = 1e-5_f32;
    /// let mut order = [0; 1];
    /// let mut scratch = vec![Complex::ZERO; nufft_scratch_len(7, eps)?];
    /// let mut plan = Plan1::new(3, eps, Sign::Plus, ModeOrder::Rising, &mut order, &mut scratch)?;
    /// plan.set_points(&[0.0])?;
    /// let sd = InputStdDev { strengths: &[Complex::new(0.1, 0.1)], points: &[0.0] };
    /// let mut out = [Complex::ZERO; 1];
    /// let mut variance = [ComplexVariance::ZERO; 1];
    /// plan.execute2_u(&[Complex::new(1.0, 0.0); 3], sd, &mut out, &mut variance)?;
    /// assert!((variance[0].re - 0.03).abs() < eps);
    /// assert!((out[0].re - 3.0).abs() < eps);
    /// # Ok::<(), ricemath_nufft::Error>(())
    /// ```
    ///
    /// <!-- bibliography:begin -->
    ///
    /// # References
    ///
    /// Same method as [`Plan1::execute2`]; see its references.
    /// <!-- bibliography:end -->
    pub fn execute2_u(
        &mut self,
        modes: &[Complex<T>],
        std_dev: InputStdDev<'_, T>,
        out: &mut [Complex<T>],
        variance: &mut [ComplexVariance<T>],
    ) -> Result<(), Error> {
        if self.mode_order != ModeOrder::Rising {
            return Err(invalid("mode_order", "must be Rising for uncertainties"));
        }
        nufft2_u(
            self.points,
            modes,
            std_dev,
            self.sign,
            self.eps,
            out,
            variance,
            self.scratch,
        )?;
        self.execute2(modes, out)
    }
}

/// The shape of a batch: how many vectors, and how to transform each.
#[derive(Debug, Clone, Copy)]
pub struct BatchSetup<T> {
    /// The number of vectors. It must not be zero.
    pub count: usize,
    /// The sign of the exponent.
    pub sign: Sign,
    /// The tolerance, see [`crate::nufft_scratch_len`].
    pub eps: T,
    /// The order of the modes in the input or the output.
    pub mode_order: ModeOrder,
}

/// The memory of the caller for a batch.
#[derive(Debug)]
pub struct Memory<'a, T> {
    /// Point numbers; at least as long as the points.
    pub order: &'a mut [usize],
    /// The grid, see [`crate::nufft_scratch_len`].
    pub scratch: &'a mut [Complex<T>],
}

/// Split a batch of `count` vectors of `each` items.
fn vector_of<T>(all: &[T], k: usize, each: usize) -> &[T] {
    all.get(k * each..(k + 1) * each).unwrap_or(&[])
}

/// The lengths of a batch.
fn batch_len(count: usize, each: usize, found: usize, name: &'static str) -> Result<(), Error> {
    let expected = count
        .checked_mul(each)
        .ok_or(Error::Overflow { function: "batch" })?;
    output_len(found, expected, name)
}

/// Runs the type 1 transform on many strength vectors that share the same points. Use it to save
/// time when only the data changes.
///
/// Type 1 for `count` vectors of strengths, one after the other, with the same points.
/// Each result is as long as `out.len() / count` and has the order `mode_order`.
/// Each vector gives the same bits as [`Plan1::execute1`] for it alone.
///
/// # How it fits
///
/// The type 2 form is [`nufft2_batch`](crate::nufft2_batch). With uncertainties use
/// [`nufft1_batch_u`](crate::nufft1_batch_u). For one vector use [`nufft1`](crate::nufft1). It
/// builds a [`Plan1`](crate::Plan1) inside.
///
/// Points and position uncertainties are in radians, with point period `2 pi`.
/// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
/// The mode order is `ModeOrder::Rising` or `ModeOrder::Fft`, as selected for the plan or batch.
/// For f32, geometry and kernel coefficients are computed in f64 and rounded at conversion.
/// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
/// No published coefficient table is used.
/// Validation errors before execution leave output buffers unchanged.
/// An error in a later vector can leave earlier vectors in `out`.
/// After arithmetic overflow, `out` is not defined.
///
/// # Errors
/// An error names `strengths` or `out` for a length that does not fit `count`, `count` = 0,
/// and the errors of [`Plan1`].
///
/// # Examples
/// ```
/// use ricemath_nufft::{BatchSetup, Complex, Memory, ModeOrder, Sign, nufft1_batch};
/// let mut out = [Complex::ZERO; 6];
/// let setup = BatchSetup { count: 2, sign: Sign::Plus, eps: 1e-6_f64, mode_order: ModeOrder::Rising };
/// let memory = Memory { order: &mut [0], scratch: &mut [Complex::ZERO; 64] };
/// nufft1_batch(&[0.0], &[Complex::new(1.0, 0.0); 2], setup, &mut out, memory)?;
/// assert!((out[4].re - 1.0).abs() < 1e-5);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// - Barnett, A. H., Magland, J., af Klinteberg, L. (2019), A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel: constants, not read.
/// - Dutt, A., Rokhlin, V. (1993), Fast Fourier Transforms for Nonequispaced Data: algorithm, not read.
/// - Greengard, L., Lee, J. Y. (2004), Accelerating the Nonuniform Fast Fourier Transform: algorithm, not read.
/// - Method: `docs/methods/plan.md#nufft1_batch`.
/// <!-- bibliography:end -->
pub fn nufft1_batch<T: Float>(
    points: &[T],
    strengths: &[Complex<T>],
    setup: BatchSetup<T>,
    out: &mut [Complex<T>],
    memory: Memory<'_, T>,
) -> Result<(), Error> {
    let BatchSetup {
        count,
        sign,
        eps,
        mode_order,
    } = setup;
    let Memory { order, scratch } = memory;
    if count == 0 {
        return Err(invalid("count", "must not be zero"));
    }
    let n = out.len() / count;
    batch_len(count, n, out.len(), "out")?;
    batch_len(count, points.len(), strengths.len(), "strengths")?;
    let mut plan = Plan1::new(n, eps, sign, mode_order, order, scratch)?;
    plan.set_points(points)?;
    for k in 0..count {
        let to = out.get_mut(k * n..(k + 1) * n).unwrap_or(&mut []);
        plan.execute1(vector_of(strengths, k, points.len()), to)?;
    }
    Ok(())
}

/// Runs the type 2 transform on many mode vectors that share the same points.
///
/// Type 2 for `count` vectors of modes, one after the other, with the same points.
/// Each result has `points.len()` items. Each vector gives the same bits as
/// [`Plan1::execute2`] for it alone.
///
/// # How it fits
///
/// The type 1 form is [`nufft1_batch`](crate::nufft1_batch). With uncertainties use
/// [`nufft2_batch_u`](crate::nufft2_batch_u). For one vector use [`nufft2`](crate::nufft2). It
/// builds a [`Plan1`](crate::Plan1) inside.
///
/// Points and position uncertainties are in radians, with point period `2 pi`.
/// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
/// The mode order is `ModeOrder::Rising` or `ModeOrder::Fft`, as selected for the plan or batch.
/// For f32, geometry and kernel coefficients are computed in f64 and rounded at conversion.
/// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
/// No published coefficient table is used.
/// Validation errors before execution leave output buffers unchanged.
/// An error in a later vector can leave earlier vectors in `out`.
/// After arithmetic overflow, `out` is not defined.
///
/// # Errors
/// An error names `modes` or `out` for a length that does not fit `count`, `count` = 0,
/// and the errors of [`Plan1`].
///
/// # Examples
/// ```
/// use ricemath_nufft::{BatchSetup, Complex, Memory, ModeOrder, Sign, nufft2_batch};
/// let mut out = [Complex::ZERO; 2];
/// let setup = BatchSetup { count: 2, sign: Sign::Plus, eps: 1e-6_f64, mode_order: ModeOrder::Fft };
/// let memory = Memory { order: &mut [0], scratch: &mut [Complex::ZERO; 64] };
/// nufft2_batch(&[0.0], &[Complex::new(1.0, 0.0); 6], setup, &mut out, memory)?;
/// assert!((out[1].re - 3.0).abs() < 1e-5);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
/// <!-- bibliography:begin -->
///
/// # References
///
/// - Barnett, A. H., Magland, J., af Klinteberg, L. (2019), A parallel non-uniform fast Fourier transform library based on an exponential of semicircle kernel: constants, not read.
/// - Dutt, A., Rokhlin, V. (1993), Fast Fourier Transforms for Nonequispaced Data: algorithm, not read.
/// - Greengard, L., Lee, J. Y. (2004), Accelerating the Nonuniform Fast Fourier Transform: algorithm, not read.
/// - Method: `docs/methods/plan.md#nufft2_batch`.
/// <!-- bibliography:end -->
pub fn nufft2_batch<T: Float>(
    points: &[T],
    modes: &[Complex<T>],
    setup: BatchSetup<T>,
    out: &mut [Complex<T>],
    memory: Memory<'_, T>,
) -> Result<(), Error> {
    let BatchSetup {
        count,
        sign,
        eps,
        mode_order,
    } = setup;
    let Memory { order, scratch } = memory;
    if count == 0 {
        return Err(invalid("count", "must not be zero"));
    }
    let n = modes.len() / count;
    batch_len(count, n, modes.len(), "modes")?;
    batch_len(count, points.len(), out.len(), "out")?;
    let mut plan = Plan1::new(n, eps, sign, mode_order, order, scratch)?;
    plan.set_points(points)?;
    for k in 0..count {
        let to = out
            .get_mut(k * points.len()..(k + 1) * points.len())
            .unwrap_or(&mut []);
        plan.execute2(vector_of(modes, k, n), to)?;
    }
    Ok(())
}

/// Check that the batch uncertainties do not depend on the vector.
fn shared<T: Float>(std_dev: InputStdDev<'_, T>) -> Result<(), Error> {
    if std_dev.points.iter().any(|&p| p != T::ZERO) {
        return Err(invalid(
            "std_dev",
            "point uncertainties must be zero in a batch",
        ));
    }
    Ok(())
}

/// [`nufft1_batch`](crate::nufft1_batch) with the uncertainty of each mode. One uncertainty list
/// serves all vectors.
///
/// [`nufft1_batch`] with one `std_dev` for all vectors. Position uncertainties must be zero,
/// so the variances do not depend on the strengths: `variance` has one result of `n` items
/// that is computed one time. The scratch must fit `2 * n + 1` modes. Values have the same
/// bits as [`nufft1_batch`].
///
/// # How it fits
///
/// The type 2 form is [`nufft2_batch_u`](crate::nufft2_batch_u). The plain form is
/// [`nufft1_batch`](crate::nufft1_batch). The first vector uses
/// [`Plan1::execute1_u`](crate::Plan1::execute1_u).
///
/// Points and position uncertainties are in radians, with point period `2 pi`.
/// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
/// The mode order is `ModeOrder::Rising` or `ModeOrder::Fft`, as selected for the plan or batch.
/// For f32, geometry and kernel coefficients are computed in f64 and rounded at conversion.
/// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
/// No published coefficient table is used.
/// Validation errors before execution leave output buffers unchanged.
/// An error in a later vector can leave earlier vectors in `out`.
/// After arithmetic overflow, `out` is not defined.
///
/// # Errors
/// The errors of [`nufft1_batch`], and `std_dev` for a bad list or a point uncertainty that is
/// not zero.
///
/// # Examples
/// ```
/// use ricemath_nufft::{BatchSetup, Complex, ComplexVariance, InputStdDev, Memory, ModeOrder, Plan1, Sign, nufft_scratch_len, nufft1_batch_u, nufft2_batch_u};
/// let eps = 1e-5_f32;
/// let mut order = [0; 1];
/// let mut scratch = vec![Complex::ZERO; nufft_scratch_len(7, eps)?];
/// let setup = BatchSetup { count: 2, sign: Sign::Plus, eps, mode_order: ModeOrder::Rising };
/// let memory = Memory { order: &mut order, scratch: &mut scratch };
/// let sd = InputStdDev { strengths: &[Complex::new(0.1, 0.1)], points: &[0.0] };
/// let mut out = [Complex::ZERO; 6];
/// let mut variance = [ComplexVariance::ZERO; 3];
/// nufft1_batch_u(&[0.0], &[Complex::new(1.0, 0.0); 2], sd, setup, &mut out, &mut variance, memory)?;
/// assert!((out[1].re - 1.0).abs() < eps);
/// assert!((variance[1].re - 0.01).abs() < eps);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
///
/// <!-- bibliography:begin -->
///
/// # References
///
/// Same method as [`nufft1_batch`]; see its references.
/// <!-- bibliography:end -->
pub fn nufft1_batch_u<T: Float>(
    points: &[T],
    strengths: &[Complex<T>],
    std_dev: InputStdDev<'_, T>,
    setup: BatchSetup<T>,
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    memory: Memory<'_, T>,
) -> Result<(), Error> {
    shared(std_dev)?;
    deviations(std_dev, points.len(), points.len())?;
    let BatchSetup {
        count,
        sign,
        eps,
        mode_order,
    } = setup;
    let Memory { order, scratch } = memory;
    if count == 0 {
        return Err(invalid("count", "must not be zero"));
    }
    let n = out.len() / count;
    batch_len(count, n, out.len(), "out")?;
    batch_len(count, points.len(), strengths.len(), "strengths")?;
    output_len(variance.len(), n, "variance")?;
    let mut plan = Plan1::new(n, eps, sign, mode_order, order, scratch)?;
    plan.set_points(points)?;
    let first = out.get_mut(..n).unwrap_or(&mut []);
    plan.execute1_u(
        vector_of(strengths, 0, points.len()),
        std_dev,
        first,
        variance,
    )?;
    for k in 1..count {
        let to = out.get_mut(k * n..(k + 1) * n).unwrap_or(&mut []);
        plan.execute1(vector_of(strengths, k, points.len()), to)?;
    }
    Ok(())
}

/// [`nufft2_batch`](crate::nufft2_batch) with the uncertainty of each output. One uncertainty list
/// serves all vectors.
///
/// [`nufft2_batch`] with one `std_dev` for all vectors, `Rising` order only. Position
/// uncertainties must be zero: `variance` has one result of `points.len()` items, computed one
/// time. Values have the same bits as [`nufft2_batch`].
///
/// # How it fits
///
/// The type 1 form is [`nufft1_batch_u`](crate::nufft1_batch_u). The plain form is
/// [`nufft2_batch`](crate::nufft2_batch). The first vector uses
/// [`Plan1::execute2_u`](crate::Plan1::execute2_u).
///
/// Points and position uncertainties are in radians, with point period `2 pi`.
/// The sign convention: `Sign::Plus` uses `exp(+i k x)`; `Sign::Minus` uses `exp(-i k x)`.
/// The mode order is `ModeOrder::Rising` or `ModeOrder::Fft`, as selected for the plan or batch.
/// For f32, geometry and kernel coefficients are computed in f64 and rounded at conversion.
/// Transform sums and FFT arithmetic use the caller's type, f32 or f64.
/// No published coefficient table is used.
/// Validation errors before execution leave output buffers unchanged.
/// An error in a later vector can leave earlier vectors in `out`.
/// After arithmetic overflow, `out` is not defined.
///
/// # Errors
/// The errors of [`nufft2_batch`], and `std_dev` for a bad list or a point uncertainty that is
/// not zero.
///
/// # Examples
/// ```
/// use ricemath_nufft::{BatchSetup, Complex, ComplexVariance, InputStdDev, Memory, ModeOrder, Plan1, Sign, nufft_scratch_len, nufft1_batch_u, nufft2_batch_u};
/// let eps = 1e-5_f32;
/// let mut order = [0; 1];
/// let mut scratch = vec![Complex::ZERO; nufft_scratch_len(7, eps)?];
/// let setup = BatchSetup { count: 2, sign: Sign::Plus, eps, mode_order: ModeOrder::Rising };
/// let memory = Memory { order: &mut order, scratch: &mut scratch };
/// let sd = InputStdDev { strengths: &[Complex::new(0.1, 0.1)], points: &[0.0] };
/// let mut out = [Complex::ZERO; 2];
/// let mut variance = [ComplexVariance::ZERO; 1];
/// nufft2_batch_u(&[0.0], &[Complex::new(1.0, 0.0); 6], sd, setup, &mut out, &mut variance, memory)?;
/// assert!((out[0].re - 3.0).abs() < eps);
/// assert!((variance[0].re - 0.03).abs() < eps);
/// # Ok::<(), ricemath_nufft::Error>(())
/// ```
///
/// <!-- bibliography:begin -->
///
/// # References
///
/// Same method as [`nufft2_batch`]; see its references.
/// <!-- bibliography:end -->
pub fn nufft2_batch_u<T: Float>(
    points: &[T],
    modes: &[Complex<T>],
    std_dev: InputStdDev<'_, T>,
    setup: BatchSetup<T>,
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    memory: Memory<'_, T>,
) -> Result<(), Error> {
    shared(std_dev)?;
    let BatchSetup {
        count,
        sign,
        eps,
        mode_order,
    } = setup;
    let Memory { order, scratch } = memory;
    if count == 0 {
        return Err(invalid("count", "must not be zero"));
    }
    let n = modes.len() / count;
    batch_len(count, n, modes.len(), "modes")?;
    batch_len(count, points.len(), out.len(), "out")?;
    if mode_order != ModeOrder::Rising {
        return Err(invalid("mode_order", "must be Rising for uncertainties"));
    }
    let mut plan = Plan1::new(n, eps, sign, ModeOrder::Rising, order, scratch)?;
    plan.set_points(points)?;
    let m = points.len();
    let first = out.get_mut(..m).unwrap_or(&mut []);
    plan.execute2_u(vector_of(modes, 0, n), std_dev, first, variance)?;
    for k in 1..count {
        let to = out.get_mut(k * m..(k + 1) * m).unwrap_or(&mut []);
        plan.execute2(vector_of(modes, k, n), to)?;
    }
    Ok(())
}
