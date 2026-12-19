use cellar_lint::diag::Diagnostic;
use cellar_lint::lint;
use cellar_lint::rules::Config;

const HEADER: &str = "producer,wine,vintage,qty,drink_from,drink_to,bin,storage\n";

fn run(rows: &str) -> Vec<Diagnostic> {
    let src = format!("{}{}", HEADER, rows);
    lint(&src, &Config::new(2026)).unwrap()
}

fn codes(d: &[Diagnostic]) -> Vec<&'static str> {
    d.iter().map(|d| d.code).collect()
}

#[test]
fn kitchen_is_fine_for_a_short_keep() {
    assert!(run("Laurent-Perrier,Brut,NV,4,2024,2027,B3-01,kitchen\n").is_empty());
}

#[test]
fn kitchen_is_bad_for_a_long_keep() {
    let d = run("Taylor's,Vargellas,2000,3,2020,2060,C1-01,garage\n");
    assert_eq!(codes(&d), vec!["W301"]);
    assert_eq!(&d[0].raw[d[0].start..d[0].end], "garage");
}

#[test]
fn zero_qty_is_a_note() {
    let d = run("Ridge,Monte Bello,2012,0,2022,2040,A1-05,cellar\n");
    assert_eq!(codes(&d), vec!["N301"]);
}

#[test]
fn zero_qty_does_not_also_complain_about_storage() {
    let d = run("Ridge,Monte Bello,2012,0,2022,2040,A1-05,garage\n");
    assert_eq!(codes(&d), vec!["N301"]);
}

#[test]
fn duplicate_rows() {
    let d = run(
        "Ridge,Monte Bello,2012,2,2022,2040,A1-05,cellar\nridge,monte bello,2012,1,2022,2040,A1-05,cellar\n",
    );
    assert_eq!(codes(&d), vec!["W302"]);
    assert_eq!(d[0].line_no, 3);
    assert!(d[0].label.contains("line 2"));
}

#[test]
fn same_wine_in_different_bins_is_ok() {
    let d = run(
        "Ridge,Monte Bello,2012,2,2022,2040,A1-05,cellar\nRidge,Monte Bello,2012,1,2022,2040,A1-06,cellar\n",
    );
    assert!(d.is_empty());
}

#[test]
fn quoted_storage_with_spaces_still_counts() {
    let d = run("Taylor's,Vargellas,2000,3,2020,2060,C1-01,\" Garage \"\n");
    assert_eq!(codes(&d), vec!["W301"]);
}

#[test]
fn different_vintages_sharing_a_bin_are_flagged() {
    let d = run(
        "Ridge,Monte Bello,2012,2,2022,2040,A1-05,cellar\nRidge,Monte Bello,2013,1,2023,2040,A1-05,cellar\n",
    );
    assert_eq!(codes(&d), vec!["W303"]);
}

#[test]
fn shared_bin() {
    let d = run(
        "Ridge,Monte Bello,2012,2,2022,2040,A1-05,cellar\nVietti,Barolo,2016,1,2028,2050,A1-05,cellar\n",
    );
    assert_eq!(codes(&d), vec!["W303"]);
}
