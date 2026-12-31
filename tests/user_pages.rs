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
fn check_pages_names_a_page_with_registry_absence_wording() {
    let dir = std::env::temp_dir().join(format!("user-pages-registry-{}", std::process::id()));
    fs::create_dir_all(dir.join("docs/pages")).unwrap();
    fs::create_dir_all(dir.join("tools")).unwrap();
    fs::copy("tools/check_pages.py", dir.join("tools/check_pages.py")).unwrap();
    fs::copy("docs/pages/functions.md", dir.join("docs/pages/functions.md")).unwrap();
    fs::write(
        dir.join("README.md"),
        "# test\n\n<!-- user-page -->\n\nThe package is not on NuGet yet.\n",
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
        text.contains("README.md: registry absence claim: not on NuGet"),
        "{text}"
    );
}

#[test]
fn check_pages_names_a_page_with_registry_absence_wording() {
    let dir = std::env::temp_dir().join(format!("user-pages-registry-{}", std::process::id()));
    fs::create_dir_all(dir.join("docs/pages")).unwrap();
    fs::create_dir_all(dir.join("tools")).unwrap();
    fs::copy("tools/check_pages.py", dir.join("tools/check_pages.py")).unwrap();
    fs::copy("docs/pages/functions.md", dir.join("docs/pages/functions.md")).unwrap();
    fs::write(
        dir.join("README.md"),
        "# test\n\n<!-- user-page -->\n\nThe package is not on NuGet yet.\n",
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
    assert!(text.contains("README.md: registry absence claim: not on NuGet"), "{text}");
}

#[test]
fn check_pages_passes_for_the_repository() {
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

#[test]
fn language_pages_keep_build_notes_before_the_footer() {
    // Given the language pages, when read as Markdown, then build notes stay in their section.
    for path in [
        "docs/c-api.md",
        "docs/excel-xll.md",
        "docs/excel.md",
        "docs/matlab.md",
        "python/README.md",
        "wasm/js/README.md",
    ] {
        let text = fs::read_to_string(path).unwrap();
        let mut fenced = false;
        let mut technical = false;
        let mut notes_count = 0;
        let mut footer = false;
        for line in text.lines() {
            if line.starts_with("```") {
                fenced = !fenced;
                continue;
            }
            if fenced {
                continue;
            }
            if line == "---" {
                assert!(technical, "{path}: footer must follow Technical notes");
                footer = true;
            }
            if line.starts_with("## ") {
                assert!(!footer, "{path}: section after footer: {line}");
                assert!(!technical, "{path}: section after Technical notes: {line}");
                technical = line == "## Technical notes";
                notes_count += usize::from(technical);
                assert!(
                    ![
                        "## Status",
                        "## Lint and tests",
                        "## Lint",
                        "## Tests",
                        "## Test"
                    ]
                    .contains(&line),
                    "{path}: build section in user text: {line}"
                );
            }
            let lower = line.to_lowercase();
            if line.starts_with('#') {
                assert!(!lower.contains("(owner steps)"), "{path}: {line}");
            }
            if !technical {
                for phrase in [
                    "the gate",
                    "gate.sh",
                    "gate green",
                    "owner step",
                    "owner check",
                    "the owner",
                    "owner decision",
                    "later task",
                    "later row",
                    "(d54)",
                    "(d55)",
                ] {
                    assert!(!lower.contains(phrase), "{path}: {line}");
                }
            }
        }
        assert_eq!(
            notes_count, 1,
            "{path}: one Technical notes section required"
        );
        let (_, tail) = text.split_once("\nCopyright (c)").unwrap();
        let (_, after_copyright) = tail.split_once('\n').unwrap();
        assert_eq!(after_copyright.trim(), "<!-- user-page -->", "{path}");
    }
}
