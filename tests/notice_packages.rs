//! Checks that the npm package, the Go module and the C archive carry the same NOTICE as the root.

use std::fs;

fn read(relative: &str) -> String {
    let path = format!("{}/{}", env!("CARGO_MANIFEST_DIR"), relative);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{relative} is readable: {e}"))
}

#[test]
fn npm_package_notice_equals_root() {
    assert_eq!(read("NOTICE"), read("wasm/js/NOTICE"));
}

#[test]
fn go_module_notice_equals_root() {
    assert_eq!(read("NOTICE"), read("go/NOTICE"));
}

#[test]
fn npm_package_lists_notice_in_files() {
    let package = read("wasm/js/package.json");
    assert!(package.contains("\"NOTICE\""), "wasm/js/package.json must list NOTICE in files");
}

#[test]
fn npm_build_copies_notice() {
    let script = read("wasm/build-npm.sh");
    assert!(script.contains("cp NOTICE wasm/js/NOTICE"));
}

#[test]
fn c_archive_release_copies_notice() {
    let workflow = read(".github/workflows/c-release.yml");
    assert!(workflow.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE"));
}
