//! Tests of `tools/lint.sh` in a temporary git repository with two language folders and a small
//! PATH that holds false linters, so that no real tool is needed.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?} failed");
}

fn tool(bin: &Path, name: &str, body: &str) {
    let path = bin.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("write tool");
    Command::new("chmod")
        .arg("+x")
        .arg(&path)
        .status()
        .expect("chmod");
}

/// Makes a clone of a one-commit repository that has the script and the folders `go` and `wasm`.
fn setup(name: &str) -> Option<(PathBuf, PathBuf)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("no tools/ folder (unpacked crate file): test skipped");
        return None;
    }
    let base = std::env::temp_dir().join(format!("lint-script-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let origin = base.join("origin");
    fs::create_dir_all(origin.join("tools")).expect("tools");
    fs::create_dir_all(origin.join("go")).expect("go");
    fs::create_dir_all(origin.join("wasm")).expect("wasm");
    fs::copy(root.join("tools/lint.sh"), origin.join("tools/lint.sh")).expect("copy script");
    fs::write(origin.join("go/main.go"), "package main\n").expect("go file");
    fs::write(origin.join("wasm/a.js"), "\n").expect("js file");
    git(&origin, &["init", "-q"]);
    git(&origin, &["add", "-A"]);
    git(&origin, &["commit", "-q", "-m", "start"]);
    let work = base.join("work");
    git(&base, &["clone", "-q", "origin", "work"]);
    let bin = base.join("bin");
    fs::create_dir_all(&bin).expect("bin");
    tool(&bin, "gofmt", "exit 0");
    tool(&bin, "go", "exit 0");
    tool(
        &bin,
        "golangci-lint",
        "[ ! -e bad ] || { echo 'bad: finding'; exit 1; }",
    );
    tool(&bin, "node", "exit 0");
    tool(&bin, "tsc", "exit 0");
    Some((work, bin))
}

fn run(work: &Path, bin: &Path, args: &[&str]) -> (Output, String) {
    let out = Command::new("sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(work)
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("HOME", work)
        .output()
        .expect("script runs");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out, text)
}

#[test]
fn clean_branch_names_no_language() {
    let Some((work, bin)) = setup("clean") else {
        return;
    };
    let (out, text) = run(&work, &bin, &[]);
    assert!(out.status.success(), "{text}");
    assert!(!text.contains("lint:"), "{text}");
}

#[test]
fn new_file_lints_only_its_language() {
    let Some((work, bin)) = setup("new") else {
        return;
    };
    fs::write(work.join("wasm/b.js"), "\n").expect("new file");
    let (out, text) = run(&work, &bin, &[]);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("lint: wasm is done"), "{text}");
    assert!(!text.contains("go"), "{text}");
}

#[test]
fn finding_exits_one_and_names_the_language() {
    let Some((work, bin)) = setup("finding") else {
        return;
    };
    fs::write(work.join("go/bad"), "").expect("marker");
    let (out, text) = run(&work, &bin, &["go"]);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("lint: go has findings"), "{text}");
}

#[test]
fn missing_tool_fails() {
    let Some((work, bin)) = setup("missing") else {
        return;
    };
    fs::remove_file(bin.join("golangci-lint")).expect("remove tool");
    let (out, text) = run(&work, &bin, &["go"]);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("lint: go has findings"), "{text}");
}
