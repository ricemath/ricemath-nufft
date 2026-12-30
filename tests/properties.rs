//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_nufft::*;

const CASES: u32 = 300;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    #[cfg(test)]
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
#[cfg(test)]
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

/// `n` points and strengths from the numbers of a case.
#[cfg(test)]
fn data(a: [f64; 4]) -> (Vec<f64>, Vec<Complex<f64>>) {
    let points = (0..5).map(|i| a[0] + a[1] * f64::from(i)).collect();
    let strengths = (0..5)
        .map(|i| Complex::new(a[2] * (1.0 + f64::from(i)), a[3] - f64::from(i)))
        .collect();
    (points, strengths)
}

/// The largest error against the largest value, relative.
#[cfg(test)]
fn worst(got: &[Complex<f64>], want: &[Complex<f64>]) -> f64 {
    let size = want
        .iter()
        .map(|c| c.re.abs() + c.im.abs())
        .fold(0.0, f64::max);
    let error = got
        .iter()
        .zip(want)
        .map(|(g, w)| (g.re - w.re).abs().max((g.im - w.im).abs()))
        .fold(0.0, f64::max);
    error / size
}

const LIMITS: [(f64, f64); 4] = [(-3.0, 3.0), (0.1, 1.5), (0.2, 2.0), (-1.5, 1.5)];

#[test]
fn the_fast_transform_agrees_with_the_direct_sum_within_eps() {
    law(13, LIMITS, |a| {
        let (points, strengths) = data(a);
        let (mut fast, mut slow) = (vec![Complex::ZERO; 9], vec![Complex::ZERO; 9]);
        let scratch = &mut vec![Complex::ZERO; nufft_scratch_len(9, 1e-9).unwrap()];
        nufft1(&points, &strengths, Sign::Plus, 1e-9, &mut fast, scratch).unwrap();
        nudft1_direct(&points, &strengths, Sign::Plus, &mut slow).unwrap();
        let error = worst(&fast, &slow);
        assert!(error < 1e-7, "type 1: {error:e} for {a:?}");
        let (mut fast, mut slow) = (vec![Complex::ZERO; 5], vec![Complex::ZERO; 5]);
        let modes = &slow_modes(a);
        nufft2(&points, modes, Sign::Minus, 1e-9, &mut fast, scratch).unwrap();
        nudft2_direct(&points, modes, Sign::Minus, &mut slow).unwrap();
        let error = worst(&fast, &slow);
        assert!(error < 1e-7, "type 2: {error:e} for {a:?}");
    });
}

#[cfg(test)]
fn slow_modes(a: [f64; 4]) -> Vec<Complex<f64>> {
    (0..7)
        .map(|i| Complex::new(a[2] - 0.1 * f64::from(i), a[3] * f64::from(i) - 0.3))
        .collect()
}

#[test]
fn the_two_signs_are_conjugates_for_real_strengths() {
    law(29, LIMITS, |a| {
        let (points, mut strengths) = data(a);
        for s in &mut strengths {
            s.im = 0.0;
        }
        let (mut plus, mut minus) = (vec![Complex::ZERO; 7], vec![Complex::ZERO; 7]);
        nudft1_direct(&points, &strengths, Sign::Plus, &mut plus).unwrap();
        nudft1_direct(&points, &strengths, Sign::Minus, &mut minus).unwrap();
        let conjugate: Vec<_> = minus.iter().map(|c| Complex::new(c.re, -c.im)).collect();
        assert!(worst(&plus, &conjugate) < 1e-12, "{a:?}");
    });
}

#[test]
fn a_shift_of_the_points_is_a_phase_of_each_mode() {
    law(41, LIMITS, |a| {
        let (points, strengths) = data(a);
        let shift = 0.75;
        let moved: Vec<f64> = points.iter().map(|x| x + shift).collect();
        let (mut base, mut after) = (vec![Complex::ZERO; 7], vec![Complex::ZERO; 7]);
        nudft1_direct(&points, &strengths, Sign::Plus, &mut base).unwrap();
        nudft1_direct(&moved, &strengths, Sign::Plus, &mut after).unwrap();
        let turned: Vec<_> = base
            .iter()
            .zip(-3_i32..)
            .map(|(c, k)| {
                let (s, q) = (f64::from(k) * shift).sin_cos();
                Complex::new(c.re * q - c.im * s, c.re * s + c.im * q)
            })
            .collect();
        assert!(worst(&after, &turned) < 1e-12, "{a:?}");
    });
}

#[test]
fn the_transform_is_linear_in_the_strengths() {
    law(53, LIMITS, |a| {
        let (points, strengths) = data(a);
        let doubled: Vec<_> = strengths
            .iter()
            .map(|c| Complex::new(2.0 * c.re, 2.0 * c.im))
            .collect();
        let (mut one, mut two) = (vec![Complex::ZERO; 8], vec![Complex::ZERO; 8]);
        let scratch = &mut vec![Complex::ZERO; nufft_scratch_len(8, 1e-6).unwrap()];
        nufft1(&points, &strengths, Sign::Plus, 1e-6, &mut one, scratch).unwrap();
        nufft1(&points, &doubled, Sign::Plus, 1e-6, &mut two, scratch).unwrap();
        let scaled: Vec<_> = one
            .iter()
            .map(|c| Complex::new(2.0 * c.re, 2.0 * c.im))
            .collect();
        assert_eq!(worst(&two, &scaled), 0.0, "{a:?}");
    });
}

#[test]
fn the_plan_and_the_batch_give_the_same_bits_and_the_plain_call_the_same_value() {
    law(61, LIMITS, |a| {
        let (points, strengths) = data(a);
        let scratch_len = nufft_scratch_len(6, 1e-6).unwrap();
        let mut plain = vec![Complex::ZERO; 6];
        nufft1(
            &points,
            &strengths,
            Sign::Plus,
            1e-6,
            &mut plain,
            &mut vec![Complex::ZERO; scratch_len],
        )
        .unwrap();
        let (mut order, mut scratch) = (vec![0_usize; 5], vec![Complex::ZERO; scratch_len]);
        let mut planned_with = Plan1::new(
            6,
            1e-6,
            Sign::Plus,
            ModeOrder::Rising,
            &mut order,
            &mut scratch,
        )
        .unwrap();
        planned_with.set_points(&points).unwrap();
        let mut planned = vec![Complex::ZERO; 6];
        planned_with.execute1(&strengths, &mut planned).unwrap();
        let setup = BatchSetup {
            count: 1,
            sign: Sign::Plus,
            eps: 1e-6,
            mode_order: ModeOrder::Rising,
        };
        let memory = Memory {
            order: &mut [0; 5],
            scratch: &mut vec![Complex::ZERO; scratch_len],
        };
        let mut batched = vec![Complex::ZERO; 6];
        nufft1_batch(&points, &strengths, setup, &mut batched, memory).unwrap();
        assert_eq!(batched, planned, "{a:?}");
        assert!(worst(&plain, &planned) < 1e-12, "{a:?}");
    });
}

#[test]
fn the_polar_form_gives_back_the_value_and_a_phase_in_range() {
    law(
        71,
        [(1.0, 5.0), (-5.0, 5.0), (0.01, 0.04), (0.01, 0.04)],
        |[re, im, vr, vi]| {
            let variance = ComplexVariance {
                re: vr,
                im: vi,
                covariance: 0.0,
            };
            let p = polar(Complex::new(re, im), variance).unwrap();
            let tolerance = 1e-12 * p.amplitude;
            assert!(
                (p.amplitude * p.phase.cos() - re).abs() <= tolerance,
                "re of {re} {im}"
            );
            assert!(
                (p.amplitude * p.phase.sin() - im).abs() <= tolerance,
                "im of {re} {im}"
            );
            assert!(p.phase.abs() <= core::f64::consts::PI);
            assert!(p.amplitude_std_dev >= 0.0 && p.amplitude_std_dev <= (vr + vi).sqrt() + 1e-12);
        },
    );
}

#[test]
fn the_grid_transform_in_2d_agrees_with_the_line_transform_for_one_axis() {
    law(83, LIMITS, |a| {
        let (points, strengths) = data(a);
        let grid_points: Vec<[f64; 2]> = points.iter().map(|&x| [x, 0.0]).collect();
        let scratch_len = nufft_grid_scratch_len([5, 1], 1e-9).unwrap();
        let mut two = vec![Complex::ZERO; 5];
        nufft1_2d(
            &grid_points,
            &strengths,
            [5, 1],
            Sign::Plus,
            1e-9,
            &mut two,
            &mut vec![Complex::ZERO; scratch_len],
        )
        .unwrap();
        let mut slow = vec![Complex::ZERO; 5];
        nudft1_direct(&points, &strengths, Sign::Plus, &mut slow).unwrap();
        let error = worst(&two, &slow);
        assert!(error < 1e-7, "{error:e} for {a:?}");
    });
}

#[test]
fn type_3_with_targets_on_the_modes_agrees_with_type_1() {
    law(
        97,
        [(-3.0, 3.0), (0.1, 0.9), (0.2, 2.0), (-1.5, 1.5)],
        |a| {
            let (points, strengths) = data(a);
            let targets = [[-2.0], [-1.0], [0.0], [1.0], [2.0]];
            let mut direct = vec![Complex::ZERO; 5];
            nudft1_direct(&points, &strengths, Sign::Plus, &mut direct).unwrap();
            let mut out = vec![Complex::ZERO; 5];
            let p1: Vec<[f64; 1]> = points.iter().map(|&x| [x]).collect();
            let len = nufft3_scratch_len(&p1, &targets, 1e-9).unwrap();
            nufft3(
                &p1,
                &strengths,
                &targets,
                Sign::Plus,
                1e-9,
                &mut out,
                &mut vec![Complex::ZERO; len],
            )
            .unwrap();
            let error = worst(&out, &direct);
            assert!(error < 1e-7, "{error:e} for {a:?}");
        },
    );
}
