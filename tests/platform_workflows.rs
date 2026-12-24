//! Workflow and wheel contract checks. They read repository files only.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn workflows_call_the_pinned_shared_workflows() {
    let pin = "@cf8d8115f098bbce09c3b430c688cb653932723a";
    let ci = read(".github/workflows/release-ci.yml");
    assert!(ci.contains(&format!("platform-tests.yml{pin}")));
    assert!(ci.contains("wasm-package: ricemath-nufft-wasm"));
    let wheels = read(".github/workflows/wheels.yml");
    assert!(wheels.contains(&format!("platform-wheels.yml{pin}")));
    assert!(wheels.contains("package-kind: ctypes"));
    assert!(!wheels.contains("environment:"), "no publish job is added");
    for text in [&ci, &wheels] {
        assert!(!text.contains("macos-13") && !text.contains("macos-14"));
    }
}

#[test]
fn gitattributes_sets_lf() {
    assert!(read(".gitattributes").contains("* text=auto eol=lf"));
}

#[test]
fn wheel_contract_package_data_and_loader() {
    let toml = read("python/pyproject.toml");
    for pattern in [
        "\"_lib/*\"",
        "\"py.typed\"",
        "\"*.so\"",
        "\"*.dylib\"",
        "\"*.dll\"",
    ] {
        assert!(toml.contains(pattern), "{pattern}");
    }
    let lib = read("python/pyrmathnufft/_lib.py");
    let in_lib = lib.find("\"_lib\"").expect("_lib folder");
    assert!(in_lib < lib.find("\"target\"").expect("build folder"));
    assert!(in_lib < lib.find("RICEMATH_NUFFT_LIB\")").expect("env"));
    assert!(fs::metadata("python/README.md").is_ok());
}

#[test]
fn nuget_workflow_publishes_only_for_a_tag_and_pins_actions() {
    let text = read(".github/workflows/nuget.yml");
    assert!(text.contains("workflow_dispatch:"));
    assert!(text.contains("environment: nuget"));
    let (before, publish) = text.split_once("\n  publish:").expect("publish job");
    assert!(publish.contains("startsWith(github.ref, 'refs/tags/v')"));
    assert!(publish.contains("is not set"));
    assert!(publish.contains("already on NuGet"));
    assert_eq!(text.matches("nuget push").count(), 1, "one push");
    assert!(!before.contains("nuget push"));
    for line in text
        .lines()
        .filter(|l| l.trim_start().starts_with("- uses:") || l.trim_start().starts_with("uses:"))
    {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let (name, rest) = spec.split_once('@').unwrap_or((spec, ""));
        let id = rest.split_whitespace().next().unwrap_or("");
        assert!(
            id.len() == 40 && id.chars().all(|c| c.is_ascii_hexdigit()),
            "{line}"
        );
        assert!(
            !name.starts_with("ricemath/") && !name.starts_with("./"),
            "{line}"
        );
    }
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(text.contains(rid), "{rid}");
    }
}

#[test]
fn maven_workflow_publishes_only_for_a_tag_and_pins_actions() {
    let text = read(".github/workflows/maven.yml");
    assert!(text.contains("workflow_dispatch:"));
    assert!(text.contains("environment: maven-central"));
    let publish = text.split("\n  publish:").nth(1).expect("publish job");
    assert!(publish.contains("startsWith(github.ref, 'refs/tags/v')"));
    assert!(
        !text
            .split("\n  publish:")
            .next()
            .unwrap_or("")
            .contains("deploy")
    );
    assert_eq!(text.matches("mvn ").count(), 2, "one build, one deploy");
    for line in text
        .lines()
        .filter(|l| l.trim_start().starts_with("- uses:") || l.trim_start().starts_with("uses:"))
    {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let (name, rest) = spec.split_once('@').unwrap_or((spec, ""));
        let id = rest.split_whitespace().next().unwrap_or("");
        assert!(
            id.len() == 40 && id.chars().all(|c| c.is_ascii_hexdigit()),
            "{line}"
        );
        assert!(
            !name.starts_with("ricemath/") && !name.starts_with("./"),
            "{line}"
        );
    }
    for platform in [
        "linux-x86_64",
        "linux-aarch64",
        "macos-x86_64",
        "macos-aarch64",
        "windows-x86_64",
    ] {
        assert!(text.contains(platform), "{platform}");
    }
}
