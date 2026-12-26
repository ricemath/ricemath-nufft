//! Checks the Alpine package step and the emulator step of the platform workflow.
//! They read repository files only, and `include` in Cargo.toml leaves this file out of the crate.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const WORKFLOW: &str = ".github/workflows/platform-tests.yml";

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The lines of the Alpine script that find the .crate file, with the `set -f` split of
/// `EXTRA_ARGS`. The `cargo package` line is left out: it needs cargo, not the shell test.
fn alpine_find_lines(text: &str) -> String {
    let start = text
        .find("set -f\n")
        .expect("set -f line in the Alpine job");
    let rest = &text[start..];
    let reason = rest
        .find("expected exactly one .crate file")
        .expect("reason line in the Alpine job");
    let end = reason + rest[reason..].find('\n').expect("end of the reason line");
    rest[..end]
        .lines()
        .filter(|line| !line.trim_start().starts_with("cargo package"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn scratch(name: &str, crates: usize) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("platform-emulator-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let package = dir.join("target/package");
    fs::create_dir_all(&package).expect("scratch package folder");
    for i in 0..crates {
        let file = package.join(format!("ricemath-nufft-0.1.0-{i}.crate"));
        fs::write(file, b"").expect("scratch crate file");
    }
    dir
}

fn run_sh(dir: &Path, script: &str, extra_args: &str) -> Output {
    Command::new("sh")
        .arg("-eu")
        .arg("-c")
        .arg(script)
        .current_dir(dir)
        .env("CRATE_NAME", "ricemath-nufft")
        .env("EXTRA_ARGS", extra_args)
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .expect("sh runs")
}

#[cfg(unix)]
#[test]
fn alpine_finds_the_one_crate_file_with_exit_codes_0_1_1() {
    let script = alpine_find_lines(&read(WORKFLOW));
    // (number of .crate files, expected exit code): one, none, two.
    for (crates, code) in [(1usize, 0), (0, 1), (2, 1)] {
        let dir = scratch(&format!("count{crates}"), crates);
        let out = run_sh(&dir, &script, "");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(code), "{crates} files: {stdout}");
        if code != 0 {
            assert!(
                stdout.contains("expected exactly one .crate file"),
                "{stdout}"
            );
        }
        fs::remove_dir_all(&dir).expect("remove scratch folder");
    }
}

#[cfg(unix)]
#[test]
fn extra_args_star_is_not_expanded_when_a_crate_file_exists() {
    let script = format!(
        "{}\necho \"args=$#:$1\"",
        alpine_find_lines(&read(WORKFLOW))
    );
    let dir = scratch("star", 1);
    // The folder holds target/, so an expanded star would print target and not *.
    let out = run_sh(&dir, &script, "*");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{stdout}");
    assert!(stdout.contains("args=1:*"), "{stdout}");
    fs::remove_dir_all(&dir).expect("remove scratch folder");
}

#[test]
fn emulator_step_comes_before_the_test_step() {
    let text = read(WORKFLOW);
    let emulated = text.split("\n  emulated:").nth(1).expect("emulated job");
    let register = emulated
        .find("docker run --privileged --rm tonistiigi/binfmt --install all")
        .expect("emulator install step");
    let check = emulated
        .find("docker run --rm --privileged tonistiigi/binfmt --version")
        .expect("emulator version step");
    let tests = emulated
        .find("name: Test the unpacked package under cross and QEMU")
        .expect("emulated test step");
    assert!(
        register < check,
        "install must come before the version check"
    );
    assert!(
        check < tests,
        "the version check must come before the tests"
    );
    assert!(
        emulated.contains("-lt 8"),
        "the version check must reject majors below 8"
    );
}
