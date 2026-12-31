//! `require_tools` of `tools/require_tools.sh` fails and names each missing tool.

use std::fs;
use std::process::Command;

fn run(path: &str, tools: &str) -> (bool, String) {
    let script = format!(". tools/require_tools.sh; require_tools {tools}");
    let out = Command::new("/bin/bash")
        .args(["-c", &script])
        .env("PATH", path)
        .output()
        .expect("bash runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn missing_tools_are_named_together() {
    let dir = std::env::temp_dir().join(format!("nufft-req-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("dir");
    let have = dir.join("present-tool");
    fs::write(&have, "#!/bin/sh\n").expect("write");
    Command::new("chmod")
        .arg("+x")
        .arg(&have)
        .status()
        .expect("chmod");
    let path = dir.to_str().expect("utf8");
    let (ok, out) = run(path, "present-tool absent-one absent-two");
    assert!(!ok);
    assert!(out.contains("MISSING TOOL: absent-one"), "{out}");
    assert!(out.contains("MISSING TOOL: absent-two"), "{out}");
    assert!(!out.contains("present-tool"), "{out}");
    let (ok, out) = run(path, "present-tool");
    assert!(ok, "{out}");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn gate_has_no_skipped_line_for_a_tool() {
    let text = fs::read_to_string("tools/gate.sh").expect("gate");
    assert!(!text.contains("SKIPPED"));
    assert!(text.contains("require_tools"));
}
