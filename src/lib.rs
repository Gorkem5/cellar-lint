pub mod cli;
pub mod csv;
pub mod diag;
pub mod dupes;
pub mod explain;
pub mod model;
pub mod report;
pub mod rules;
pub mod styles;

use diag::Diagnostic;
use model::{Bottle, REQUIRED};
use rules::Config;

#[derive(Debug)]
pub enum LintError {
    Csv(csv::CsvError),
    MissingColumn(&'static str),
}

impl std::fmt::Display for LintError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LintError::Csv(e) => write!(f, "{}", e),
            LintError::MissingColumn(c) => write!(f, "required column `{}` not found in header", c),
        }
    }
}

impl std::error::Error for LintError {}

impl From<csv::CsvError> for LintError {
    fn from(e: csv::CsvError) -> Self {
        LintError::Csv(e)
    }
}

pub fn lint(src: &str, cfg: &Config) -> Result<Vec<Diagnostic>, LintError> {
    let table = csv::parse(src)?;
    for name in REQUIRED {
        if table.col(name).is_none() {
            return Err(LintError::MissingColumn(name));
        }
    }
    let mut out = Vec::new();
    let mut seen = dupes::Seen::default();
    for row in &table.rows {
        let start = out.len();
        let bottle = Bottle::from_row(&table, row, &mut out);
        rules::check_window(&bottle, cfg, &mut out);
        rules::check_style(&bottle, cfg, &mut out);
        rules::check_storage(&bottle, cfg, &mut out);
        seen.check(&bottle, &mut out);

        if !row.ignores.is_empty() {
            let mut mine = out.split_off(start);
            mine.retain(|d| !row.ignores.iter().any(|c| c == d.code));
            out.append(&mut mine);
        }
    }
    Ok(out)
}
