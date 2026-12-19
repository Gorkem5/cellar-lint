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
fn barolo_opening_too_early() {
    let d = run("Vietti,Castiglione,2018,barolo,2020,2040\n");
    assert_eq!(codes(&d), vec!["W201"]);
    assert_eq!(&d[0].raw[d[0].start..d[0].end], "2020");
}

#[test]
fn rose_lasting_too_long() {
    let d = run("Tempier,Bandol,2023,rose,2024,2045\n");
    assert_eq!(codes(&d), vec!["W202"]);
}

#[test]
fn normal_window_is_fine() {
    assert!(run("Conterno,Cascina Francia,2016,barolo,2028,2050\n").is_empty());
}

#[test]
fn unknown_style_gets_a_suggestion() {
    let d = run("Conterno,Cascina Francia,2016,barollo,2028,2050\n");
    assert_eq!(codes(&d), vec!["W203"]);
    assert_eq!(d[0].help.as_deref(), Some("did you mean `barolo`?"));
}

#[test]
fn nv_is_not_checked() {
    assert!(run("Laurent-Perrier,Brut,NV,rose,2024,2060\n").is_empty());
}

#[test]
fn broken_window_only_reports_the_real_error() {
    let d = run("Donnhoff,Spatlese,2017,riesling,2040,2027\n");
    assert_eq!(codes(&d), vec!["E002"]);
}

#[test]
fn custom_table_overrides_builtin() {
    let mut cfg = Config::new(2026);
    cfg.styles.merge_from_str("barolo = 2..40").unwrap();
    let src = format!("{}Vietti,Castiglione,2018,barolo,2020,2040\n", HEADER);
    assert!(lint(&src, &cfg).unwrap().is_empty());
}
