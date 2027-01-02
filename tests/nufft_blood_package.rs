//! Checks the files of the native Blood package of `ricemath-nufft`. The test reads files
//! only and starts no process. Blood unit tests are in `blood/nufft/*_tests.blood`.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> Option<String> {
    fs::read_to_string(root().join(rel)).ok()
}

fn blood_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            blood_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "blood") {
            out.push(path);
        }
    }
}

#[test]
fn pinned_native_workspace() {
    let Some(ws) = read("blood/workspace.blood") else {
        return;
    };
    assert!(ws.contains(r#"members: ["nufft", "check", "example", "bench"]"#));
    assert!(ws.contains(r#"toolchain: "0.0.25""#));
    let pkg = read("blood/nufft/package.blood").unwrap_or_default();
    assert!(pkg.contains(r#"name: "ricemath_nufft""#));
    assert!(pkg.contains(r#"version: "0.1.0""#));
    assert!(pkg.contains("caps: []"));
    assert!(!pkg.contains("deps"));
    let chk = read("blood/check/package.blood").unwrap_or_default();
    assert!(chk.contains(r#"entry: "check.main""#));
    assert!(chk.contains(r#"Dep { name: "ricemath_nufft" }"#));
    assert!(chk.contains("caps: [.Env, .Fs, .Stdio]"));
    assert!(!chk.contains("ffi"));
}

#[test]
fn native_package_restrictions() {
    let mut files = Vec::new();
    blood_files(&root().join("blood"), &mut files);
    let banned = [
        "extern", "ffi", "exp(", "exp2(", "expm1(", "ln(", "log1p(", "log2(", "log10(", "pow(",
        "sin(", "cos(", "sin_cos(", "tan(", "asin(", "acos(", "atan(", "atan2(", "sinh(", "cosh(",
        "tanh(", "cbrt(", "hypot(", "erf(", "erfc(",
    ];
    for file in files {
        let name = file.to_string_lossy().into_owned();
        let text = fs::read_to_string(&file).unwrap_or_default();
        assert!(
            text.starts_with("namespace ")
                || file
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("blood")),
            "{name}"
        );
        for word in banned {
            assert!(!text.contains(word), "{name} has {word}");
        }
        if file.starts_with(root().join("blood/nufft")) && !name.ends_with("_tests.blood") {
            assert!(!text.contains("std.sys.Fs"), "{name}");
        }
    }
    let ignore = read(".gitignore").unwrap_or_default();
    assert!(ignore.contains("blood/.blood/"));
    assert!(ignore.contains("blood/*/.blood/"));
}

#[test]
fn compiler_bugs_template() {
    let Some(text) = read("blood/COMPILER-BUGS.md") else {
        return;
    };
    assert!(text.starts_with("# "));
    assert!(!text.contains("<!-- user-page -->"));
}
