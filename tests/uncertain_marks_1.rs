//! The functions of the task NUFFT-UNCERTAIN-REST-1 have no `uncertain: to do` mark.
#![cfg(test)]

use std::path::PathBuf;

/// Functions of this task, as module and name.
const FUNCTIONS: [(&str, &str); 1] = [("line", "nudft2_direct")];

#[test]
fn no_function_of_this_task_says_to_do() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs").join("number-forms");
    if !folder.is_dir() {
        eprintln!("docs/number-forms/ is absent: nothing to check");
        return;
    }
    for (module, name) in FUNCTIONS {
        let text = std::fs::read_to_string(folder.join(format!("{module}.tsv")))
            .unwrap_or_else(|e| panic!("{module}.tsv: {e}"));
        let row = text
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name} has no line"));
        let reason = row.split('\t').next_back().unwrap_or("");
        assert!(!reason.contains("to do"), "{module}::{name} says `to do`");
    }
}
