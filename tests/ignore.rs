use cellar_lint::diag::{Diagnostic, Severity};
use cellar_lint::lint;
use cellar_lint::rules::Config;

const HEADER: &str = "producer,wine,vintage,style,drink_from,drink_to\n";

fn run(rows: &str) -> Vec<Diagnostic> {
    let src = format!("{}{}", HEADER, rows);
    lint(&src, &Config::new(2026)).unwrap()
}

fn codes(d: &[Diagnostic]) -> Vec<&'static str> {
    d.iter().map(|d| d.code).collect()
}

#[test]
fn ignore_silences_one_code() {
    let d = run("# cellar-lint: ignore W201\nVietti,Castiglione,2018,barolo,2020,2040\n");
    assert!(d.is_empty());
}

#[test]
fn ignore_only_affects_the_next_row() {
    let d = run(
        "# cellar-lint: ignore W201\nVietti,Castiglione,2018,barolo,2020,2040\nVietti,Villero,2018,barolo,2020,2040\n",
    );
    assert_eq!(codes(&d), vec!["W201"]);
    assert_eq!(d[0].line_no, 4);
}

#[test]
fn unused_ignore_is_a_note_and_keeps_unrelated_warnings() {
    let d = run("# cellar-lint: ignore W202\nVietti,Castiglione,2018,barolo,2020,2040\n");
    assert_eq!(codes(&d), vec!["N401", "W201"]);
    assert_eq!(d[0].severity, Severity::Note);
    assert_eq!(d[0].line_no, 2);
    assert_eq!(d[0].raw, "# cellar-lint: ignore W202");
}

#[test]
fn each_ignore_is_checked_against_the_next_data_row() {
    let d = run(
        "# cellar-lint: ignore w201\n  # cellar-lint: ignore W202\n# comment\n\nVietti,Castiglione,2018,barolo,2020,2040\n",
    );
    assert_eq!(codes(&d), vec!["N401"]);
    assert_eq!(d[0].line_no, 3);
    assert_eq!(
        &d[0].raw[d[0].start..d[0].end],
        "# cellar-lint: ignore W202"
    );
}

#[test]
fn ignore_without_a_following_row_is_unused() {
    let d = run("# ordinary comment\n# cellar-lint: ignore W201\n");
    assert_eq!(codes(&d), vec!["N401"]);
    assert_eq!(d[0].line_no, 3);
}

#[test]
fn several_codes_at_once() {
    let d = run(
        "# cellar-lint: ignore W201, W202\nTempier,Bandol,2023,rose,2024,2045\nVietti,Castiglione,2018,barolo,2020,2040\n",
    );
    // W202 was suppressed, so the comment is useful even though W201 did
    // not fire. The second row is not covered.
    assert_eq!(codes(&d), vec!["W201"]);
}
