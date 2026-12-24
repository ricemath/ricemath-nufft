//! Contract checks of the C archive workflow and its user page. They read repository files only.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn c_release_workflow_contract() {
    let text = read(".github/workflows/c-release.yml");
    let capi = read("capi/Cargo.toml");
    assert!(read("Cargo.toml").contains("name = \"ricemath-nufft\""));
    assert!(capi.contains("name = \"ricemath-nufft-capi\""));
    assert!(capi.contains("name = \"ricemath_nufft_capi\""));
    assert!(text.contains("LIB_CAPI_PACKAGE: ricemath-nufft-capi"));
    assert!(text.contains("LIB_CAPI_FILE: ricemath_nufft_capi"));
    assert!(text.contains("LIB_HEADER: ricemath_nufft.h"));
    assert!(!text.contains("roots"));
    assert!(!text.contains("uses: ricemath/"));
    assert!(!text.contains("macos-13") && !text.contains("macos-14"));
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
    assert!(text.contains("tags: ['v*', 'c-v*']"));
    assert!(text.contains("workflow_dispatch:"));
    let release = text.split("\n  release:").nth(1).expect("release job");
    assert!(release.contains("github.event_name == 'push'"));
    assert!(release.contains("refs/tags/v") && release.contains("refs/tags/c-v"));
    assert_eq!(text.matches("gh release create").count(), 1);
    // Six targets: the build matrix and the publish job both list all of them.
    const TARGETS: [&str; 6] = [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "aarch64-pc-windows-msvc",
    ];
    let build = text.split("\n  build:").nth(1).expect("build job");
    let build = build.split("\n  release:").next().expect("build job body");
    assert_eq!(build.matches("- target: ").count(), 6);
    for target in TARGETS {
        assert!(build.contains(&format!("- target: {target}")), "{target}");
        assert!(release.contains(target), "{target}");
    }
    // Windows on ARM builds with the arm64 Visual Studio setting, the x64 target with x64.
    assert!(build.contains("os: windows-11-arm\n            shared: dll\n            static: lib\n            vsarch: arm64"));
    assert!(build.contains("os: windows-2025\n            shared: dll\n            static: lib\n            vsarch: x64"));
    assert!(build.contains("-arch=${{ matrix.vsarch }}"));
    assert_eq!(build.matches("vsarch: ").count(), 2);
    assert!(release.contains("test \"${#archives[@]}\" -eq 6"));
}

#[test]
fn c_api_doc_has_download_steps_and_platforms() {
    let doc = read("docs/c-api.md");
    assert!(doc.contains("## Download a prebuilt archive"));
    assert!(doc.contains("SHA256SUMS.txt"));
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "aarch64-pc-windows-msvc",
    ] {
        assert!(doc.contains(target), "{target}");
    }
    assert!(doc.contains("Windows aarch64"));
}
