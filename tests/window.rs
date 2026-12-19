use cellar_lint::diag::{Diagnostic, Severity};
use cellar_lint::rules::Config;
use cellar_lint::{lint, LintError};

const HEADER: &str = "producer,wine,vintage,drink_from,drink_to\n";

fn run(rows: &str) -> Vec<Diagnostic> {
    let src = format!("{}{}", HEADER, rows);
    lint(&src, &Config { as_of: 2026 }).unwrap()
}

fn codes(d: &[Diagnostic]) -> Vec<&'static str> {
    d.iter().map(|d| d.code).collect()
}

#[test]
fn clean_row_has_no_diagnostics() {
    assert!(run("Faiveley,Gevrey,2015,2022,2032\n").is_empty());
}

#[test]
fn inverted_window() {
    let d = run("Donnhoff,Spatlese,2017,2040,2027\n");
    assert_eq!(codes(&d), vec!["E002"]);
    assert_eq!(d[0].severity, Severity::Error);
    assert_eq!(&d[0].raw[d[0].start..d[0].end], "2040,2027");
}

#[test]
fn window_before_vintage() {
    let d = run("Someone,Wine,2020,2018,2030\n");
    assert_eq!(codes(&d), vec!["E003"]);
}

#[test]
fn future_vintage() {
    let d = run("Someone,Wine,2031,2032,2045\n");
    assert_eq!(codes(&d), vec!["E004"]);
}

#[test]
fn past_window_is_a_warning_then_an_error() {
    let d = run("A,B,2015,2018,2025\n");
    assert_eq!(codes(&d), vec!["W101"]);
    let d = run("A,B,2005,2015,2021\n");
    assert_eq!(codes(&d), vec!["E006"]);
}

#[test]
fn last_year_is_a_note() {
    let d = run("A,B,2020,2022,2026\n");
    assert_eq!(codes(&d), vec!["N101"]);
    assert_eq!(d[0].severity, Severity::Note);
}

#[test]
fn nv_skips_vintage_checks() {
    assert!(run("Laurent-Perrier,Brut,NV,2024,2030\n").is_empty());
}

#[test]
fn bad_number_is_reported_once() {
    let d = run("Opus One,Overture,20l8,2023,2040\n");
    assert_eq!(codes(&d), vec!["E001"]);
}

#[test]
fn missing_value() {
    let d = run(",Sancerre,2022,2023,2030\n");
    assert_eq!(codes(&d), vec!["E005"]);
}

#[test]
fn short_row_is_reported() {
    let d = run("Faiveley,Gevrey,2015\n");
    assert_eq!(codes(&d), vec!["E005", "E005"]);
    assert_eq!(d[0].start, d[0].raw.len());
}

#[test]
fn missing_column_is_an_error() {
    let r = lint("producer,wine\nA,B\n", &Config { as_of: 2026 });
    assert!(matches!(r, Err(LintError::MissingColumn("vintage"))));
}
