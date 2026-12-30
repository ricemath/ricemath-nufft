//! Runs the self-test of `tools/gate_scope.py`, which checks the rules of the review gate.
//! The crate package has no tools/ folder, so the test passes with a message when the
//! program or python3 is not there.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        println!("gate_scope: tools/gate_scope.py is not in this package; skipped");
        return;
    }
    let run = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output();
    match run {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout);
            assert!(out.status.success(), "gate_scope self-test failed:\n{text}");
            assert!(
                text.contains("gate_scope self-test: ok"),
                "unexpected output:\n{text}"
            );
        }
        Err(_) => println!("gate_scope: python3 is not installed; skipped"),
    }
}
