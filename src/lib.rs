pub mod cli;
pub mod csv;
pub mod diag;
pub mod dupes;
pub mod explain;
pub mod model;
pub mod report;
pub mod rules;
pub mod styles;

use diag::{Diagnostic, Severity};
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

fn unused_ignore(comment: &csv::Row) -> Diagnostic {
    let start = comment.raw.len() - comment.raw.trim_start().len();
    Diagnostic::new(
        "N401",
        Severity::Note,
        comment,
        (start, comment.raw.trim_end().len()),
        "unused ignore comment",
    )
    .label("nothing suppressed")
    .help("remove this comment or check the rule codes")
}

pub fn lint(src: &str, cfg: &Config) -> Result<Vec<Diagnostic>, LintError> {
    let (table, comments) = csv::parse_with_ignores(src)?;
    let mut comments = comments.iter().peekable();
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
            while let Some(comment) = comments.next_if(|c| c.line_no < row.line_no) {
                let before = mine.len();
                mine.retain(|d| !comment.ignores.iter().any(|c| c == d.code));
                if mine.len() == before {
                    out.push(unused_ignore(comment));
                }
            }
            out.append(&mut mine);
        }
    }
    // Trailing directives have no data row to suppress anything on.
    out.extend(comments.map(unused_ignore));
    Ok(out)
}
