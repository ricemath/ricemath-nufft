//! On Linux the shared library names itself with its SONAME, so a program keeps the short name, not the build folder.
#![cfg(all(test, target_os = "linux"))]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

const SHORT: &str = "libricemath_nufft_capi.so";

fn built_library() -> PathBuf {
    // The gate builds this crate with --release into the workspace target folder.
    let target = env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../target"));
    let lib = target.join("release").join(SHORT);
    if !lib.is_file() {
        panic!("{} is missing: build capi first", lib.display());
    }
    lib
}

fn readelf_d(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .unwrap_or_else(|e| panic!("readelf: {e}"));
    assert!(out.status.success(), "readelf failed on {}", path.display());
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn bracketed(line: &str) -> Option<&str> {
    let start = line.find('[')?;
    let end = line.rfind(']')?;
    Some(&line[start + 1..end])
}

#[test]
fn the_soname_is_the_short_name() {
    let text = readelf_d(&built_library());
    let names: Vec<&str> = text
        .lines()
        .filter(|l| l.contains("(SONAME)"))
        .filter_map(bracketed)
        .collect();
    assert_eq!(names, [SHORT]);
}

#[test]
fn a_program_needs_only_the_short_name() {
    let lib = built_library();
    let dir = env::temp_dir().join(format!("nufft-soname-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("temporary directory: {e}"));
    let src = dir.join("main.c");
    fs::write(&src, "int main(void) { return 0; }\n")
        .unwrap_or_else(|e| panic!("write source: {e}"));
    let exe = dir.join("prog");
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-lm")
        .arg("-o")
        .arg(&exe)
        .status()
        .unwrap_or_else(|e| panic!("cc: {e}"));
    assert!(status.success(), "linking with the full path failed");
    let text = readelf_d(&exe);
    let needed: Vec<&str> = text
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(bracketed)
        .collect();
    assert!(needed.contains(&SHORT), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}
