//! Timing of the type 1 transform. Run by hand with
//! `cargo test --release --test nufft_bench -- --ignored --nocapture`.
//! It asserts nothing about time.
use ricemath_nufft::{Complex, Sign, nufft_scratch_len, nufft1};
use std::time::Instant;

// The random generator maps 53 bits to [0, 1); the cast is exact there.
#[allow(clippy::cast_precision_loss)]
#[test]
#[ignore = "timing by hand only"]
fn nufft1_time() {
    for &(points_n, modes) in &[(100_000_usize, 1024_usize), (1_000_000, 4096)] {
        let mut seed = 12345_u64;
        let mut next = || {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (seed >> 11) as f64 / (1_u64 << 53) as f64
        };
        let points: Vec<f64> = (0..points_n).map(|_| 6.0 * next() - 3.0).collect();
        let strengths: Vec<Complex<f64>> = (0..points_n)
            .map(|_| Complex::new(next(), next()))
            .collect();
        let mut out = vec![Complex::ZERO; modes];
        let len = nufft_scratch_len::<f64>(modes, 1e-6).expect("scratch");
        let mut scratch = vec![Complex::ZERO; len];
        let runs = 5;
        let start = Instant::now();
        for _ in 0..runs {
            nufft1(
                &points,
                &strengths,
                Sign::Plus,
                1e-6,
                &mut out,
                &mut scratch,
            )
            .expect("nufft1");
        }
        let per_call = start.elapsed().as_secs_f64() / f64::from(runs);
        println!("nufft1 points={points_n} modes={modes} seconds_per_call={per_call:.6}");
    }
}
