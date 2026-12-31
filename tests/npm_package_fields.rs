//! Check of the npm package file wasm/js/package.json: the repository field (rule LIB-PKG-04).
//! It reads a repository file only, at run time, from the root given by `CARGO_MANIFEST_DIR`.

#![cfg(test)]

use std::fs;
use std::path::Path;

const URL: &str = "git+https://github.com/ricemath/ricemath-nufft.git";
const DIRECTORY: &str = "wasm/js";

/// Return the string value of the first `"key":` after `from`, with its position, or None.
fn string_value(text: &str, from: usize, key: &str) -> Option<(String, usize)> {
    let pattern = format!("\"{key}\"");
    let at = from + text.get(from..)?.find(&pattern)? + pattern.len();
    let rest = text.get(at..)?.trim_start().strip_prefix(':')?.trim_start();
    let body = rest.strip_prefix('"')?;
    let end = body.find('"')?;
    let consumed = text.len() - body.len() + end + 1;
    Some((body[..end].to_string(), consumed))
}

/// Return the repository url and directory of a manifest text, or a message that names the missing field.
fn repository_fields(text: &str) -> Result<(String, String), String> {
    let start = text
        .find("\"repository\"")
        .ok_or_else(|| "field repository is missing".to_string())?;
    let (url, after_url) = string_value(text, start, "url")
        .ok_or_else(|| "field repository.url is missing".to_string())?;
    let (directory, _) = string_value(text, after_url, "directory")
        .ok_or_else(|| "field repository.directory is missing".to_string())?;
    Ok((url, directory))
}

/// Check the repository field of one manifest text against the expected values.
fn check(text: &str) -> Result<(), String> {
    let (url, directory) = repository_fields(text)?;
    if url != URL {
        return Err(format!(
            "field repository.url has the value {url:?}, expected {URL:?}"
        ));
    }
    if directory != DIRECTORY {
        return Err(format!(
            "field repository.directory has the value {directory:?}, expected {DIRECTORY:?}"
        ));
    }
    Ok(())
}

#[test]
fn repository_field_names_the_repository() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Ok(text) = fs::read_to_string(root.join("wasm/js/package.json")) else {
        eprintln!("wasm/js/package.json is absent in this package: check skipped");
        return;
    };
    if let Err(message) = check(&text) {
        panic!("wasm/js/package.json: {message}");
    }
}

#[test]
fn manifest_without_repository_fails_and_names_the_field() {
    let text = r#"{"name": "@ricemath/nufft", "version": "0.1.0", "private": true}"#;
    let message = check(text).expect_err("a manifest without repository must fail");
    assert!(message.contains("repository"), "message: {message}");
}

#[test]
fn wrong_directory_fails_and_names_the_field() {
    let text = r#"{"repository": {"type": "git", "url": "git+https://github.com/ricemath/ricemath-nufft.git", "directory": "wasm"}}"#;
    let message = check(text).expect_err("a wrong directory must fail");
    assert!(
        message.contains("repository.directory"),
        "message: {message}"
    );
}

#[test]
fn manifest_with_repository_passes() {
    let text = r#"{"repository": {"type": "git", "url": "git+https://github.com/ricemath/ricemath-nufft.git", "directory": "wasm/js"}}"#;
    assert_eq!(check(text), Ok(()));
}
