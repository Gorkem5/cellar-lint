use crate::csv::{Row, Table};
use crate::diag::{Diagnostic, Severity};

#[derive(Debug, Clone)]
pub struct Cell<T> {
    pub value: T,
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Vintage {
    Year(i32),
    NonVintage,
}

#[derive(Debug)]
pub struct Bottle<'a> {
    pub row: &'a Row,
    pub producer: Option<Cell<String>>,
    pub wine: Option<Cell<String>>,
    pub vintage: Option<Cell<Vintage>>,
    pub style: Option<Cell<String>>,
    pub qty: Option<Cell<u32>>,
    pub drink_from: Option<Cell<i32>>,
    pub drink_to: Option<Cell<i32>>,
    pub bin: Option<Cell<String>>,
    pub storage: Option<Cell<String>>,
}

pub const REQUIRED: [&str; 5] = ["producer", "wine", "vintage", "drink_from", "drink_to"];

fn text_cell(table: &Table, row: &Row, name: &str) -> Option<Cell<String>> {
    let idx = table.col(name)?;
    let f = row.fields.get(idx)?;
    if f.text.is_empty() {
        return None;
    }
    Some(Cell {
        value: f.text.clone(),
        start: f.start,
        end: f.end,
    })
}

fn num_cell<T: std::str::FromStr>(
    table: &Table,
    row: &Row,
    name: &str,
    diags: &mut Vec<Diagnostic>,
) -> Option<Cell<T>> {
    let idx = table.col(name)?;
    let f = row.fields.get(idx)?;
    if f.text.is_empty() {
        return None;
    }
    match f.text.parse::<T>() {
        Ok(v) => Some(Cell {
            value: v,
            start: f.start,
            end: f.end,
        }),
        Err(_) => {
            diags.push(
                Diagnostic::new(
                    "E001",
                    Severity::Error,
                    row,
                    (f.start, f.end),
                    format!("`{}` is not a valid number for {}", f.text, name),
                )
                .label("expected a whole number")
                .help(format!(
                    "{} should look like 2015 (no decimals, no text)",
                    name
                )),
            );
            None
        }
    }
}

impl<'a> Bottle<'a> {
    pub fn from_row(table: &Table, row: &'a Row, diags: &mut Vec<Diagnostic>) -> Bottle<'a> {
        let producer = text_cell(table, row, "producer");
        let wine = text_cell(table, row, "wine");

        let vintage = match text_cell(table, row, "vintage") {
            Some(c) if c.value.eq_ignore_ascii_case("nv") => Some(Cell {
                value: Vintage::NonVintage,
                start: c.start,
                end: c.end,
            }),
            Some(c) => match c.value.parse::<i32>() {
                Ok(y) => Some(Cell {
                    value: Vintage::Year(y),
                    start: c.start,
                    end: c.end,
                }),
                Err(_) => {
                    diags.push(
                        Diagnostic::new(
                            "E001",
                            Severity::Error,
                            row,
                            (c.start, c.end),
                            format!("`{}` is not a valid vintage", c.value),
                        )
                        .label("expected a year or NV")
                        .help("use a four digit year, or NV for non-vintage wines"),
                    );
                    None
                }
            },
            None => None,
        };

        let drink_from = num_cell(table, row, "drink_from", diags);
        let drink_to = num_cell(table, row, "drink_to", diags);
        let qty = num_cell(table, row, "qty", diags);

        let bottle = Bottle {
            row,
            producer,
            wine,
            vintage,
            style: text_cell(table, row, "style"),
            qty,
            drink_from,
            drink_to,
            bin: text_cell(table, row, "bin"),
            storage: text_cell(table, row, "storage"),
        };

        // required values that are just empty (bad ones were reported above)
        for name in REQUIRED {
            let idx = match table.col(name) {
                Some(i) => i,
                None => continue,
            };
            let f = match row.fields.get(idx) {
                Some(f) => f,
                None => {
                    let end = row.raw.trim_end().len();
                    diags.push(
                        Diagnostic::new(
                            "E005",
                            Severity::Error,
                            row,
                            (end, end),
                            format!("row ends before the {} column", name),
                        )
                        .label("missing")
                        .help(format!(
                            "expected {} columns, found {}",
                            table.header.len(),
                            row.fields.len()
                        )),
                    );
                    continue;
                }
            };
            if f.text.is_empty() {
                diags.push(
                    Diagnostic::new(
                        "E005",
                        Severity::Error,
                        row,
                        (f.start, f.end.max(f.start)),
                        format!("missing value for {}", name),
                    )
                    .label("empty")
                    .help(format!("every bottle needs a {}", name)),
                );
            }
        }
        bottle
    }

    pub fn display_name(&self) -> String {
        let p = self
            .producer
            .as_ref()
            .map(|c| c.value.as_str())
            .unwrap_or("?");
        let w = self.wine.as_ref().map(|c| c.value.as_str()).unwrap_or("?");
        match self.vintage.as_ref().map(|c| c.value) {
            Some(Vintage::Year(y)) => format!("{} {} {}", p, w, y),
            Some(Vintage::NonVintage) => format!("{} {} NV", p, w),
            None => format!("{} {}", p, w),
        }
    }
}
