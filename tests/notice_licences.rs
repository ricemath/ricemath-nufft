//! Checks that NOTICE carries the licence text of libm and that libm is MIT only.

use std::fs;

// NOTICE is not part of the packaged crate, so the checks return early there.
fn notice() -> Option<String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/NOTICE");
    if !std::path::Path::new(path).exists() {
        return None;
    }
    Some(fs::read_to_string(path).expect("NOTICE is readable"))
}

#[test]
fn notice_has_the_licence_section_with_libm_text() {
    let Some(text) = notice() else { return };
    assert!(text.contains("==== Licence texts of the code that compiled packages contain ===="));
    assert!(text.contains("---- libm 0.2.16 (MIT) ----"));
}

#[test]
fn notice_states_libm_is_mit_only() {
    let Some(text) = notice() else { return };
    assert!(text.contains("libm"));
    assert!(!text.contains("libm 0.2.16 (MIT OR Apache-2.0)"));
    assert!(!text.contains("libm (MIT OR Apache-2.0)"));
}

#[test]
fn notice_first_part_points_to_the_section() {
    let Some(text) = notice() else { return };
    let mark = "==== Licence texts of the code that compiled packages contain ====";
    let (head, _) = text.split_once(mark).expect("the section mark is present");
    assert!(head.contains("libm"));
    assert!(head.contains("MIT"));
}
