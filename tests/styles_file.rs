use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_cellar-lint"))
}

fn example() -> String {
    format!("{}/examples/cellar.csv", env!("CARGO_MANIFEST_DIR"))
}

fn tmp(name: &str, body: &str) -> String {
    let dir = std::env::temp_dir().join(format!("cellar-lint-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(name);
    std::fs::write(&p, body).unwrap();
    p.to_string_lossy().to_string()
}

#[test]
fn styles_file_silences_w201() {
    let without = bin()
        .args(["--as-of", "2026", &example()])
        .output()
        .unwrap();
    assert!(String::from_utf8(without.stdout).unwrap().contains("W201"));

    let styles = tmp("ok.styles", "barolo = 2..50\n");
    let with = bin()
        .args(["--as-of", "2026", "--styles", &styles, &example()])
        .output()
        .unwrap();
    assert!(!String::from_utf8(with.stdout).unwrap().contains("W201"));
}

#[test]
fn bad_styles_file_is_exit_2() {
    let styles = tmp("bad.styles", "barolo = lots\n");
    let out = bin()
        .args(["--styles", &styles, &example()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("line 1"));
}

#[test]
fn missing_styles_file_is_exit_2() {
    let out = bin()
        .args(["--styles", "/no/such/file.styles", &example()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}
