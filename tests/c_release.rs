//! Contract checks of the C archive workflow and its user page. They read repository files only.

use std::fs;

// Six targets: the build matrix and the publish job both list all of them.
const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

#[cfg(test)]
fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[cfg(test)]
fn check_names_and_env(text: &str, capi: &str) {
    assert!(read("Cargo.toml").contains("name = \"ricemath-nufft\""));
    assert!(capi.contains("name = \"ricemath-nufft-capi\""));
    assert!(capi.contains("name = \"ricemath_nufft_capi\""));
    assert!(text.contains("LIB_CAPI_PACKAGE: ricemath-nufft-capi"));
    assert!(text.contains("LIB_CAPI_FILE: ricemath_nufft_capi"));
    assert!(text.contains("LIB_HEADER: ricemath_nufft.h"));
    assert!(!text.contains("roots"));
    assert!(!text.contains("uses: ricemath/"));
    assert!(!text.contains("macos-13") && !text.contains("macos-14"));
}

#[cfg(test)]
fn check_pinned_actions(text: &str) {
    let mut actions = 0;
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix("- uses: ") else {
            continue;
        };
        let (_, id) = rest.split_once('@').expect("action has a ref");
        let id = id.split_whitespace().next().expect("ref");
        assert!(
            id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "{line}"
        );
        actions += 1;
    }
    assert!(actions >= 4);
}

#[cfg(test)]
fn check_triggers_and_publish(text: &str, release: &str) {
    assert!(text.contains("tags: ['v*', 'c-v*']"));
    assert!(text.contains("workflow_dispatch:"));
    assert!(release.contains("github.event_name == 'push'"));
    assert!(release.contains("refs/tags/v") && release.contains("refs/tags/c-v"));
    assert_eq!(text.matches("gh release create").count(), 1);
    assert!(release.contains("test \"${#archives[@]}\" -eq 10"));
}

#[cfg(test)]
fn check_targets(build: &str, release: &str) {
    // Six baseline entries and four level entries.
    assert_eq!(build.matches("- target: ").count(), 10);
    assert_eq!(build.matches("level: baseline").count(), 6);
    for target in TARGETS {
        assert!(build.contains(&format!("- target: {target}")), "{target}");
        assert!(release.contains(target), "{target}");
    }
    assert!(build.contains("os: windows-11-arm\n            shared: dll\n            static: lib\n            level: baseline"));
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["x86-64-v3", "x86-64-v4"] {
            let flags = format!("rustflags: \"-C target-cpu={level} -C target-feature=-fma\"");
            assert!(build.contains(&flags), "{flags}");
            assert!(build.contains(&format!("level: {level}\n")), "{level}");
            assert!(release.contains("-${target}-${level}"), "{target} {level}");
        }
    }
    assert_eq!(build.matches("level: x86-64-v").count(), 4);
    assert!(!build.contains("native"));
    assert!(build.contains("package=\"${package}-${LEVEL}\""));
    assert!(build.contains("tools/c_level_replay.py"));
}

#[cfg(test)]
fn check_vs_arch(build: &str) {
    // The Visual Studio architecture comes from the target: arm64 for aarch64, else x64.
    assert!(
        build.contains("$vsarch = if ($env:TARGET -like 'aarch64*') { 'arm64' } else { 'x64' }")
    );
    assert!(build.contains("-arch=$vsarch"));
    assert!(!build.contains("vsarch: "));
}

#[test]
fn c_release_workflow_contract() {
    let text = read(".github/workflows/c-release.yml");
    let capi = read("capi/Cargo.toml");
    check_names_and_env(&text, &capi);
    check_pinned_actions(&text);
    let release = text.split("\n  release:").nth(1).expect("release job");
    check_triggers_and_publish(&text, release);
    let build = text.split("\n  build:").nth(1).expect("build job");
    let build = build.split("\n  release:").next().expect("build job body");
    check_targets(build, release);
    check_vs_arch(build);
}

#[test]
fn c_api_doc_has_download_steps_and_platforms() {
    let doc = read("docs/c-api.md");
    assert!(doc.contains("## Download a prebuilt archive"));
    assert!(doc.contains("SHA256SUMS.txt"));
    for target in TARGETS {
        assert!(doc.contains(target), "{target}");
    }
    assert!(doc.contains("Windows aarch64"));
    assert!(doc.contains("x86-64-v3") && doc.contains("x86-64-v4"));
    assert!(doc.contains("## Archives and processor levels"));
}
