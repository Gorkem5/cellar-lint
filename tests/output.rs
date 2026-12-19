use std::process::Command;

use cellar_lint::explain::RULES;
use cellar_lint::rules::KNOWN_CODES;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_cellar-lint"))
}

fn example() -> String {
    format!("{}/examples/cellar.csv", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn json_output_is_an_array() {
    let out = bin()
        .args(["--as-of", "2026", "--format", "json", &example()])
        .output()
        .unwrap();
    let s = String::from_utf8(out.stdout).unwrap();
    assert!(s.trim_start().starts_with('['));
    assert!(s.trim_end().ends_with(']'));
    assert!(s.contains("\"code\": \"E002\""));
    assert!(
        !s.contains("found "),
        "summary line should not be in json output"
    );
}

#[test]
fn explain_prints_text() {
    let out = bin().args(["--explain", "w201"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let s = String::from_utf8(out.stdout).unwrap();
    assert!(s.starts_with("W201:"));
}

#[test]
fn explain_unknown_code() {
    let out = bin().args(["--explain", "X999"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn every_known_code_has_an_explanation() {
    for code in KNOWN_CODES {
        assert!(
            RULES.iter().any(|r| r.code == *code),
            "no explanation for {}",
            code
        );
    }
    assert_eq!(RULES.len(), KNOWN_CODES.len());
}
