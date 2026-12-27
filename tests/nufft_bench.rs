//! Timing of the type 1 transform. The gate runs this in release mode. Run alone with
//! `cargo test --release --test nufft_bench -- --ignored --nocapture`.
//! It asserts nothing about time.
use ricemath_nufft::{Complex, Sign, nufft_scratch_len, nufft1};
use std::time::Instant;

#[test]
#[ignore = "run explicitly in release mode by tools/gate.sh"]
fn nufft1_time() {
    for &(points_n, modes) in &[(1_000_usize, 4096_usize), (100_000, 1024)] {
        let mut seed = 12345_u64;
        let mut next = || {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            // The high 32 bits of the state, as an exact f64 in [0, 1).
            f64::from(u32::try_from(seed >> 32).unwrap_or(u32::MAX)) / 4_294_967_296.0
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
