//! Run guide examples when the documentation tools are present.

use std::path::Path;
use std::process::Command;

#[test]
fn guides_run_and_reject_wrong_results() {
    // Given complete guides, when examples run, then results match and wrong numbers fail.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/guide").is_dir() {
        eprintln!("Guide files are absent from the packaged crate; skip page checks.");
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/document_examples.py", "--rust-only"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
