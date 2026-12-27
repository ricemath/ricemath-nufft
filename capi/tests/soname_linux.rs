//! On Linux the shared library names itself with its SONAME, so a program keeps the short name, not the build folder.
#![cfg(all(test, target_os = "linux"))]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

const SHORT: &str = "libricemath_nufft_capi.so";

#[cfg(test)]
fn built_library() -> PathBuf {
    // The gate builds this crate with --release into the workspace target folder.
    let target = env::var_os("CARGO_TARGET_DIR").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../target"),
        PathBuf::from,
    );
    let lib = target.join("release").join(SHORT);
    assert!(
        lib.is_file(),
        "{} is missing: build capi first",
        lib.display()
    );
    lib
}

#[cfg(test)]
fn readelf_d(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf");
    assert!(out.status.success(), "readelf failed on {}", path.display());
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[cfg(test)]
fn bracketed(line: &str) -> Option<&str> {
    let start = line.find('[')?;
    let end = line.rfind(']')?;
    Some(&line[start + 1..end])
}

#[test]
#[cfg(test)]
fn the_soname_is_the_short_name() {
    let text = readelf_d(&built_library());
    let names: Vec<&str> = text
        .lines()
        .filter(|l| l.contains("(SONAME)"))
        .filter_map(bracketed)
        .collect();
    assert_eq!(names, [SHORT]);
}

#[cfg(test)]
fn link_with_full_path(lib: &Path) -> PathBuf {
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
        .arg(lib)
        .arg("-lm")
        .arg("-o")
        .arg(&exe)
        .status()
        .unwrap_or_else(|e| panic!("cc: {e}"));
    assert!(status.success(), "linking with the full path failed");
    exe
}

#[test]
fn a_program_needs_only_the_short_name() {
    let exe = link_with_full_path(&built_library());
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
    let _ = fs::remove_dir_all(exe.parent().unwrap_or(Path::new(".")));
}
