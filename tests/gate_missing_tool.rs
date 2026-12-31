//! `require_tools` of `tools/require_tools.sh` fails and names each missing tool.

use std::fs;
use std::process::Command;

#[cfg(test)]
fn gate() -> Option<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh");
    if !path.is_file() {
        assert_ne!(std::env::var("RICEMATH_REPO_TESTS").as_deref(), Ok("1"));
        return None;
    }
    Some(fs::read_to_string(path).expect("gate"))
}

#[cfg(test)]
fn run(path: &str, tools: &str) -> (bool, String) {
    let script = format!(". tools/require_tools.sh; require_tools {tools}");
    let out = Command::new("/bin/bash")
        .args(["-c", &script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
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
    let Some(_) = gate() else { return };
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
    let Some(text) = gate() else { return };
    assert!(!text.contains("SKIPPED"));
    assert!(text.contains("require_tools"));
}

#[test]
#[cfg(unix)]
fn gate_preflight_finds_configured_javascript_tools() {
    let Some(gate) = gate() else { return };
    let (setup, _) = gate.split_once("step() {").expect("preflight boundary");
    let dir = std::env::temp_dir().join(format!("nufft-js-tools-{}", std::process::id()));
    let bin = dir.join("node_modules/.bin");
    fs::create_dir_all(&bin).expect("JavaScript bin directory");
    std::os::unix::fs::symlink("/bin/true", bin.join("prettier")).expect("prettier stub");
    // Only prettier uses the real PATH lookup; the other tool checks are isolated stubs.
    let script = format!(
        "command() {{ if [ \"$2\" = prettier ]; then builtin command \"$@\"; else return 0; fi; }}\n{setup}"
    );
    let check = || {
        Command::new("/bin/bash")
            .args([
                "-c",
                &script,
                concat!(env!("CARGO_MANIFEST_DIR"), "/tools/gate.sh"),
            ])
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &dir)
            .env("RICEMATH_JS_TOOLS", &dir)
            .env_remove("SKYBUILD_REVIEW_BASE")
            .output()
            .expect("gate preflight runs")
    };
    let installed = check();
    fs::remove_file(bin.join("prettier")).expect("remove stub");
    let missing = check();
    fs::remove_dir_all(&dir).expect("remove temporary tool directory");
    assert!(
        installed.status.success(),
        "{}",
        String::from_utf8_lossy(&installed.stdout)
    );
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stdout).contains("MISSING TOOL: prettier"));
}
