//! On Linux the shared library names itself with its SONAME, so a program keeps the short name, not the build folder.
#![cfg(all(test, target_os = "linux"))]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

const SHORT: &str = "libricemath_nufft_capi.so";

fn built_library() -> PathBuf {
    let exe = env::current_exe().expect("test binary");
    let dir = exe
        .parent()
        .and_then(Path::parent)
        .expect("target directory");
    let lib = dir.join(SHORT);
    assert!(
        lib.is_file(),
        "{} is missing: build capi first",
        lib.display()
    );
    lib
}

fn readelf_d(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf");
    assert!(out.status.success(), "readelf failed on {}", path.display());
    String::from_utf8(out.stdout).expect("readelf output is UTF-8")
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
    fs::create_dir_all(&dir).expect("temporary directory");
    let src = dir.join("main.c");
    fs::write(&src, "int main(void) { return 0; }\n").expect("write source");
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
        .expect("cc");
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
