//! Contract of the first-release files. They read repository files only.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn workflows_publish_only_for_their_tag() {
    let release = read(".github/workflows/release.yml");
    let npm = read(".github/workflows/npm.yml");
    let cpan = read(".github/workflows/cpan.yml");
    assert!(release.contains("tags: [\"v*\"]"));
    assert!(npm.contains("tags: ['npm-v*']"));
    assert!(cpan.contains("tags: [\"perl-v*\"]"));
    for text in [&release, &npm, &cpan] {
        assert!(text.contains("workflow_dispatch:"));
    }
    assert!(npm.contains("startsWith(github.ref_name, 'npm-v')"));
    assert!(cpan.contains("startsWith(github.ref, 'refs/tags/perl-v')"));
}

#[test]
fn workflows_hold_no_registry_token_and_pin_actions() {
    for path in [
        ".github/workflows/release.yml",
        ".github/workflows/npm.yml",
        ".github/workflows/cpan.yml",
    ] {
        let text = read(path);
        assert!(
            !text.contains("secrets.NPM") && !text.contains("secrets.CARGO"),
            "{path}"
        );
        assert!(!text.contains("secrets.CRATES"), "{path}");
        for line in text.lines().filter(|l| {
            l.trim_start().starts_with("- uses:") || l.trim_start().starts_with("uses:")
        }) {
            let at = line.find('@').unwrap_or_else(|| panic!("{path}: {line}"));
            let id: String = line[at + 1..]
                .chars()
                .take_while(char::is_ascii_hexdigit)
                .collect();
            assert_eq!(id.len(), 40, "{path}: {line}");
        }
    }
    assert!(!read(".github/workflows/release.yml").contains("secrets."));
    assert!(!read(".github/workflows/npm.yml").contains("secrets."));
}

#[test]
fn scripts_named_by_workflows_exist() {
    assert!(fs::metadata("wasm/build-npm.sh").is_ok());
    assert!(fs::metadata("wasm/tests/package.mjs").is_ok());
    assert!(fs::metadata("perl/Makefile.PL").is_ok());
}

#[test]
fn release_document_names_each_registry_tag_and_check() {
    let doc = read("docs/release-first.md");
    for word in [
        "crates.io",
        "npm",
        "CPAN",
        "Go",
        "`v<version>`",
        "`npm-v<version>`",
        "`perl-v<version>`",
        "`go/v<version>`",
        "cargo search",
        "npm view",
        "metacpan.org",
        "go list -m",
    ] {
        assert!(doc.contains(word), "{word}");
    }
}
