//! `NuGet` workflow contract check. It reads repository files only.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn nuget_workflow_uploads_the_artifact_and_publishes_nothing() {
    let text = read(".github/workflows/nuget.yml");
    assert!(text.contains("workflow_dispatch:"));
    assert!(text.contains("name: nuget-package"));
    assert!(text.contains("target/csharp/pkg/*.nupkg"));
    assert!(text.contains("bash csharp/pack.sh target/csharp/native"));
    assert!(!text.contains("nuget push"));
    assert!(!text.contains("publish:"));
    assert!(!text.contains("secrets."));
    assert!(!text.contains("environment:"));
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
