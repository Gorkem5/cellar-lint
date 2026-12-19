use cellar_lint::diag::Diagnostic;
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
fn ignoring_a_different_code_does_nothing() {
    let d = run("# cellar-lint: ignore W202\nVietti,Castiglione,2018,barolo,2020,2040\n");
    assert_eq!(codes(&d), vec!["W201"]);
}

#[test]
fn several_codes_at_once() {
    let d = run(
        "# cellar-lint: ignore W201, W202\nTempier,Bandol,2023,rose,2024,2045\nVietti,Castiglione,2018,barolo,2020,2040\n",
    );
    // the second row is not covered
    assert_eq!(codes(&d), vec!["W201"]);
}
