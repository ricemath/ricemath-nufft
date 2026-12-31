//! Check of the npm package file wasm/js/package.json: the repository field (rule LIB-PKG-04).
//! It reads a repository file only, at run time, from the root given by CARGO_MANIFEST_DIR.

#![cfg(test)]

use std::fs;
use std::path::Path;

const URL: &str = "git+https://github.com/ricemath/ricemath-nufft.git";
const DIRECTORY: &str = "wasm/js";

/// Return the text of wasm/js/package.json under the given root, or None when absent.
fn manifest_text(root: &Path) -> Option<String> {
    fs::read_to_string(root.join("wasm/js/package.json")).ok()
}

/// Return the value of the repository field as a (url, directory) pair, or a message that names the missing field.
fn repository_fields(text: &str) -> Result<(String, String), String> {
    let value: serde_like::Value = serde_like::parse(text)?;
    let repo = value.get("repository").ok_or("field repository is missing")?;
    let url = repo.get("url").ok_or("field repository.url is missing")?;
    let directory = repo.get("directory").ok_or("field repository.directory is missing")?;
    Ok((url.clone(), directory.clone()))
}

/// Check the repository field of one manifest text against the expected values.
fn check(text: &str) -> Result<(), String> {
    let (url, directory) = repository_fields(text)?;
    if url != URL {
        return Err(format!("field repository.url has the value {url:?}, expected {URL:?}"));
    }
    if directory != DIRECTORY {
        return Err(format!("field repository.directory has the value {directory:?}, expected {DIRECTORY:?}"));
    }
    Ok(())
}

#[test]
fn repository_field_names_the_repository() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some(text) = manifest_text(root) else {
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
    assert!(message.contains("repository.directory"), "message: {message}");
}
