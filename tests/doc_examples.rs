//! Run guide examples when the documentation tools are present.

use std::io::Write as _;
use std::path::Path;
use std::process::Command;

#[test]
fn guides_run_and_reject_wrong_results() -> Result<(), Box<dyn core::error::Error>> {
    // Given complete guides, when examples run, then results match and wrong numbers fail.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/guide").is_dir() {
        writeln!(
            std::io::stderr(),
            "Guide files are absent from the packaged crate; skip page checks."
        )?;
        return Ok(());
    }
    let output = Command::new("python3")
        .args(["-I", "tools/document_examples.py", "--rust-only"])
        .current_dir(root)
        .output()?;
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}
