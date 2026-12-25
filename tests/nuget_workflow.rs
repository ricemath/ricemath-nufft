//! `NuGet` workflow contract check. It reads repository files only.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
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
