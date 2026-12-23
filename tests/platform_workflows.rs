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
