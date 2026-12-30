//! Workflow tool check: each program that a job calls is installed in that job.
//! It reads repository files only.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The crate file has no .github folder: then the tests print a message and pass.
fn workflows() -> Vec<(String, String)> {
    let mut out = Vec::new();
    let dir = root().join(".github/workflows");
    if !dir.is_dir() {
        eprintln!("no .github/workflows folder here: workflow checks skipped");
        return out;
    }
    for entry in fs::read_dir(dir).expect("workflow folder") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path.display().to_string();
            out.push((name.clone(), read(&name)));
        }
    }
    out.sort();
    out
}

/// Split a workflow into (job name, job text) pieces.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn is_comment(line: &str) -> bool {
    line.trim_start().starts_with('#')
}

fn calls(job: &str, word: &str) -> Option<usize> {
    job.lines().position(|l| {
        !is_comment(l)
            && !l.trim_start().starts_with("- name:")
            && l.split_whitespace().any(|w| w == word)
    })
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("LIB_") {
        let tail = &rest[i..];
        let end = tail
            .find(|c: char| !(c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit()))
            .unwrap_or(tail.len());
        let name = &tail[..end];
        let defined = text
            .lines()
            .any(|l| l.trim_start().starts_with(&format!("{name}:")));
        if !defined && !bad.contains(&name.to_string()) {
            bad.push(name.to_string());
        }
        rest = &tail[end..];
    }
    bad
}

#[test]
fn each_lib_name_that_is_used_is_defined() {
    for (file, text) in workflows() {
        let bad = undefined_lib_names(&text);
        assert!(bad.is_empty(), "{file}: undefined {bad:?}");
    }
}

#[test]
fn lib_check_names_an_undefined_name() {
    let bad = undefined_lib_names("env:\n  LIB_A: 1\njobs:\n  x:\n    run: echo $LIB_A $LIB_B\n");
    assert_eq!(bad, vec!["LIB_B".to_string()]);
}

#[test]
fn cpanm_and_pytest_are_installed_before_use() {
    for (file, text) in workflows() {
        for (name, job) in jobs(&text) {
            if let Some(first) = calls(&job, "cpanm") {
                let lines: Vec<&str> = job.lines().collect();
                let before = lines[..first].join("\n");
                assert!(
                    before.contains("install -y cpanminus"),
                    "{file}:{name}: no cpanm install"
                );
                assert!(
                    before.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
                    "{file}:{name}: no PERL5LIB"
                );
                assert!(
                    before.contains("$HOME/perl5/bin\" >> \"$GITHUB_PATH\""),
                    "{file}:{name}: no PATH"
                );
            }
            let first_call = job.lines().position(|l| {
                !is_comment(l)
                    && l.contains("pytest")
                    && !l.contains("install")
                    && !l.trim_start().starts_with("- name:")
            });
            if let Some(first) = first_call {
                let lines: Vec<&str> = job.lines().collect();
                let before = lines[..first].join("\n");
                assert!(
                    before.contains("pip install"),
                    "{file}:{name}: no pytest install"
                );
            }
        }
    }
}

#[test]
fn java_jobs_have_the_setup_java_step() {
    for (file, text) in workflows() {
        for (name, job) in jobs(&text) {
            let uses_java = ["javac", "java", "mvn"]
                .iter()
                .filter_map(|w| calls(&job, w))
                .min();
            if let Some(first) = uses_java {
                let lines: Vec<&str> = job.lines().collect();
                let before = lines[..first].join("\n");
                assert!(
                    before.contains("actions/setup-java@"),
                    "{file}:{name}: no setup-java"
                );
            }
        }
    }
    let path = root().join(".github/workflows/maven.yml");
    if !root().join(".github/workflows").is_dir() {
        return;
    }
    let maven = read(&path.display().to_string());
    assert!(!maven.contains("JAVA_HOME_"), "search over JAVA_HOME names");
}
