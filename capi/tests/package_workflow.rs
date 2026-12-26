//! The platform workflow tests the unpacked crate package in each of its three jobs.
#![cfg(test)]

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let start = text.find(&format!("\n  {name}:\n")).expect("job") + 1;
    let rest = &text[start..];
    let end = rest
        .lines()
        .skip(1)
        .scan(0_usize, |at, line| {
            *at += line.len() + 1;
            Some((*at, line))
        })
        .find(|(_, line)| line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':'))
        .map_or(rest.len(), |(at, line)| {
            at - line.len() - 1 + rest.lines().next().map_or(0, str::len) + 1
        });
    &rest[..end.min(rest.len())]
}

#[test]
fn release_ci_calls_the_platform_workflow() {
    let ci = read("../.github/workflows/release-ci.yml");
    assert!(ci.contains("uses: ./.github/workflows/platform-tests.yml\n"));
    assert!(ci.contains("crate-name: ricemath-nufft"));
}

#[test]
fn the_jobs_are_cut_apart() {
    let text = read("../.github/workflows/platform-tests.yml");
    assert!(!job(&text, "native").contains("rust:1.100.1-alpine"));
    assert!(job(&text, "musl").contains("rust:1.100.1-alpine"));
    assert!(!job(&text, "musl").contains("cross test"));
    assert!(job(&text, "emulated").contains("cross test"));
}

#[test]
fn each_of_the_three_jobs_tests_the_unpacked_package() {
    let text = read("../.github/workflows/platform-tests.yml");
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(body.contains("tar -xzf"), "{name}");
        assert!(body.contains("package-test"), "{name}");
        assert!(body.contains("unpacked"), "{name}");
    }
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let text = read("../.github/workflows/platform-tests.yml");
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn the_windows_path_goes_through_cygpath() {
    let text = read("../.github/workflows/platform-tests.yml");
    let native = job(&text, "native");
    assert!(native.contains(
        "if [ \"$RUNNER_OS\" = Windows ]; then pkg_dir=\"$(cygpath -u \"$pkg_dir\")\"; fi"
    ));
}

#[test]
fn the_emulated_job_uses_the_cross_config() {
    let text = read("../.github/workflows/platform-tests.yml");
    assert!(
        job(&text, "emulated").contains("CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\"")
    );
    let cross = read("../.github/cross.toml");
    for target in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ] {
        assert!(cross.contains(&format!("[target.{target}]")), "{target}");
    }
}
