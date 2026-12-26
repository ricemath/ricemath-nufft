//! The platform workflow tests the unpacked crate package in each of its three jobs.
#![cfg(test)]

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let start = text.find(&format!("\n  {name}:\n")).expect("job");
    let rest = &text[start + 1..];
    let end = rest[1..]
        .find("\n  ")
        .and_then(|_| {
            rest.match_indices("\n  ")
                .find(|(i, _)| !rest[i + 3..].starts_with(' '))
        })
        .map_or(rest.len(), |(i, _)| i);
    // The job ends at the next line that has two spaces and a name.
    &rest[..end.max(1)]
}

#[test]
fn release_ci_calls_the_platform_workflow() {
    let ci = read("../.github/workflows/release-ci.yml");
    assert!(ci.contains("uses: ./.github/workflows/platform-tests.yml\n"));
    assert!(ci.contains("crate-name: ricemath-nufft"));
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
