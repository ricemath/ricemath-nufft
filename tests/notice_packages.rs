//! Checks that the npm package, the Go module and the C archive carry the same NOTICE as the root.

use std::fs;

// The packaged crate has no npm, Go or workflow folders, so each check returns early there.
// Those checks run in the repository (tools/gate.sh runs cargo test on the whole workspace).
fn read(relative: &str) -> Option<String> {
    let path = format!("{}/{}", env!("CARGO_MANIFEST_DIR"), relative);
    if !std::path::Path::new(&path).exists() {
        return None;
    }
    Some(fs::read_to_string(&path).unwrap_or_else(|e| panic!("{relative} is readable: {e}")))
}

#[test]
fn npm_package_notice_equals_root() {
    let (Some(root), Some(npm)) = (read("NOTICE"), read("wasm/js/NOTICE")) else {
        return;
    };
    assert_eq!(root, npm);
}

#[test]
fn go_module_notice_equals_root() {
    let (Some(root), Some(go)) = (read("NOTICE"), read("go/NOTICE")) else {
        return;
    };
    assert_eq!(root, go);
}

#[test]
fn npm_package_lists_notice_in_files() {
    let Some(package) = read("wasm/js/package.json") else {
        return;
    };
    assert!(
        package.contains("\"NOTICE\""),
        "wasm/js/package.json must list NOTICE in files"
    );
}

#[test]
fn npm_build_copies_notice() {
    let Some(script) = read("wasm/build-npm.sh") else {
        return;
    };
    assert!(script.contains("cp NOTICE wasm/js/NOTICE"));
}

#[test]
fn c_archive_release_copies_notice() {
    let Some(workflow) = read(".github/workflows/c-release.yml") else {
        return;
    };
    assert!(workflow.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE"));
}
