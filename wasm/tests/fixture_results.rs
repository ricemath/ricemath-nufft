//! The fixture results program: the count, the format, the exceptions and the repeat.

#[cfg(test)]
#[path = "../examples/fixture_results.rs"]
mod program;

#[cfg(test)]
fn fixture_rows() -> usize {
    let text = include_str!("../../tests/fixtures/values.tsv");
    text.lines().skip(2).filter(|l| !l.is_empty()).count()
}

#[test]
fn every_fixture_row_has_one_line_or_a_listed_exception() {
    let _: fn() -> std::process::ExitCode = program::main;
    let text = program::render().unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let results = lines.iter().filter(|l| l.starts_with("R\t")).count();
    assert_eq!(program::EXCEPTIONS.len(), 0);
    assert_eq!(results + program::EXCEPTIONS.len(), fixture_rows());
    assert_eq!(
        lines.last().copied(),
        Some(format!("END {results}").as_str())
    );
}

#[test]
fn each_line_has_eight_fields() {
    let text = program::render().unwrap();
    for line in text.lines().filter(|l| l.starts_with("R\t")) {
        assert_eq!(line.split('\t').count(), 8, "{line}");
    }
}

#[test]
fn two_runs_give_equal_text() {
    assert_eq!(program::render().unwrap(), program::render().unwrap());
}
