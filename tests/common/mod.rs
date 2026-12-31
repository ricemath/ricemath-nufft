//! The reader of the fixtures.

use core::str::FromStr;

/// One row of `tests/fixtures/values.tsv`.
#[derive(Debug)]
pub(crate) struct Row {
    /// The arguments.
    pub(crate) args: Vec<&'static str>,
    /// Empty, or the kind of the error.
    pub(crate) error: &'static str,
    /// The expected value.
    pub(crate) value: &'static str,
    /// The size for an error limit, or empty.
    pub(crate) scale: &'static str,
}

/// The rows of one function.
pub(crate) fn rows(function: &str) -> Vec<Row> {
    let text = include_str!("../fixtures/values.tsv");
    let found: Vec<Row> = text
        .lines()
        .skip(2)
        .filter_map(|line| {
            let c: Vec<&'static str> = line.split('\t').collect();
            let [name, args, error, value, scale, ..] = c.as_slice() else {
                return None;
            };
            (*name == function).then(|| Row {
                args: args.split(';').collect(),
                error,
                value,
                scale,
            })
        })
        .collect();
    assert!(!found.is_empty(), "no fixture rows for {function}");
    let whole = |r: &Row| !r.args.is_empty() && (r.error.is_empty() || r.value.is_empty());
    assert!(found.iter().all(|r| whole(r) && !r.scale.contains(';')));
    found
}

/// The items of a list with commas, or `None` when one item does not parse.
pub(crate) fn try_list<T: FromStr>(text: &str) -> Option<Vec<T>> {
    let items = text.split(',').filter(|t| !t.is_empty());
    items.map(|t| t.parse().ok()).collect()
}

/// The items of a list with commas; a bad item gives an empty list, and the
/// length check of each caller then fails.
pub(crate) fn list<T: FromStr>(text: &str) -> Vec<T> {
    try_list(text).unwrap_or_default()
}

/// Keeps `list` in use in a test file that has no lists.
const _: fn(&str) -> Vec<u8> = list::<u8>;
