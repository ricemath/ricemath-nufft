//! The user pages: the check of their form, and the quick start of README.md.

use core::fmt::Write as _;
use ricemath_nufft::{Complex, Sign, nudft1_direct};
use std::fs;
use std::process::Command;

/// The program of the quick start, run here; it returns what the program prints.
fn quick_start() -> String {
    let points = [0.0, 0.5];
    let values = [Complex::new(1.0, 0.0); 2];
    let mut out = [Complex::ZERO; 3];
    nudft1_direct(&points, &values, Sign::Plus, &mut out).unwrap();
    let mut text = String::new();
    for (k, c) in out.iter().enumerate() {
        writeln!(text, "mode {k}: {} {}", c.re, c.im).unwrap();
    }
    text
}

#[test]
fn quick_start_output_is_in_readme() {
    let readme = fs::read_to_string("README.md").unwrap();
    let want = format!("```text\n{}```", quick_start());
    assert!(
        readme.contains(&want),
        "README.md lacks the printed output:\n{want}"
    );
}

#[test]
fn readme_has_the_user_sections() {
    let readme = fs::read_to_string("README.md").unwrap();
    assert!(readme.starts_with("# ricemath-nufft\n"));
    for part in [
        "\n## Install",
        "\n## Quick start",
        "\n## Functions",
        "\n## Release notes",
    ] {
        assert!(readme.contains(part), "README.md lacks {part}");
    }
    assert!(!readme.contains("PLAN.md"));
}

#[test]
fn check_pages_fails_for_a_page_without_the_footer() {
    if !std::path::Path::new("tools/check_pages.py").is_file() {
        return; // the packaged crate has no tools folder
    }
    let dir = std::env::temp_dir().join(format!("user-pages-{}", std::process::id()));
    fs::create_dir_all(dir.join("tools")).unwrap();
    fs::copy("tools/check_pages.py", dir.join("tools/check_pages.py")).unwrap();
    fs::write(
        dir.join("README.md"),
        "# ricemath-nufft\n\n<!-- user-page -->\n",
    )
    .unwrap();
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py", "--user-pages"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    drop(fs::remove_dir_all(&dir));
    assert!(!out.status.success());
    assert!(
        text.contains("README.md: missing: justanyone.com"),
        "{text}"
    );
}

#[test]
fn check_pages_passes_for_the_repository() {
    if !std::path::Path::new("tools/check_pages.py").is_file() {
        return; // the packaged crate has no tools folder
    }
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py", "--user-pages"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("user pages: ok"));
}
