//! Checks the files of the Blood benchmark package. The test reads files only and starts no process.

use std::fs;
use std::path::Path;

fn read(rel: &str) -> Option<String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)).ok()
}

#[test]
fn benchmark_package_is_unpublished_and_native() {
    let Some(pkg) = read("blood/bench/package.blood") else {
        return;
    };
    assert!(pkg.contains(r#"name: "bench""#));
    assert!(pkg.contains(r#"deps: [Dep { name: "ricemath_nufft" }]"#));
    assert!(pkg.contains("caps: []"));
    assert!(!pkg.contains("ffi"));
    assert!(!pkg.contains("version"));
    let src = read("blood/bench/main.blood").unwrap_or_default();
    assert!(!src.contains("extern"));
}

#[test]
fn every_benchmark_keeps_its_result_alive() {
    let Some(src) = read("blood/bench/main.blood") else {
        return;
    };
    let count = src.matches("pub fn bench_").count();
    assert!(count > 0 && count <= 40);
    assert_eq!(
        src.matches("(mut b: std.perf.Bencher) -> u64").count(),
        count
    );
    assert_eq!(src.matches("while b.step()").count(), count);
    let perf = read("blood/PERFORMANCE.md").unwrap_or_default();
    assert!(perf.contains(&format!("{count} public functions")));
    assert!(perf.contains("perf_event_paranoid"));
    for part in src.split("pub fn bench_").skip(1) {
        let name: String = part
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        assert!(
            perf.contains(&format!("`bench_{name}`")),
            "{name} missing from the baseline table"
        );
    }
}
