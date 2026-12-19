use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_cellar-lint"))
}

fn example() -> String {
    format!("{}/examples/cellar.csv", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn example_file_fails_with_errors() {
    let out = bin()
        .args(["--as-of", "2026", &example()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("error[E002]"));
    assert!(stdout.contains("warning[W101]"));
    assert!(stdout.contains("found "));
}

#[test]
fn disabling_codes() {
    let out = bin()
        .args([
            "--as-of",
            "2026",
            "--disable",
            "E001,E002,E003,E004,E005,E006",
            &example(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn strict_makes_warnings_fail() {
    let out = bin()
        .args([
            "--as-of",
            "2026",
            "--strict",
            "--disable",
            "E001,E002,E003,E004,E005,E006",
            &example(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn missing_file_is_exit_2() {
    let out = bin().arg("/no/such/cellar.csv").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}
