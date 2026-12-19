use std::collections::HashMap;

use crate::diag::{Diagnostic, Severity};
use crate::model::{Bottle, Vintage};

/// Remembers what we've seen so far, so later rows can be compared with it.
#[derive(Default)]
pub struct Seen {
    by_identity: HashMap<String, usize>,
    by_bin: HashMap<String, (usize, String)>,
}

fn identity(b: &Bottle) -> Option<String> {
    let p = b.producer.as_ref()?.value.to_lowercase();
    let w = b.wine.as_ref()?.value.to_lowercase();
    let v = match b.vintage.as_ref()?.value {
        Vintage::Year(y) => y.to_string(),
        Vintage::NonVintage => "nv".to_string(),
    };
    let bin = b
        .bin
        .as_ref()
        .map(|c| c.value.to_lowercase())
        .unwrap_or_default();
    Some(format!("{}|{}|{}|{}", p, w, v, bin))
}

impl Seen {
    pub fn check(&mut self, b: &Bottle, out: &mut Vec<Diagnostic>) {
        if let Some(key) = identity(b) {
            match self.by_identity.get(&key) {
                Some(first) => {
                    out.push(
                        Diagnostic::new(
                            "W302",
                            Severity::Warning,
                            b.row,
                            (0, b.row.raw.trim_end().len()),
                            format!("{} is listed twice", b.display_name()),
                        )
                        .label(format!("same bottle as line {}", first))
                        .help("merge the rows and add up the qty"),
                    );
                }
                None => {
                    self.by_identity.insert(key, b.row.line_no);
                }
            }
        }

        // two different wines claiming the same bin
        if let Some(bin) = &b.bin {
            let key = bin.value.to_lowercase();
            let name = b.display_name();
            match self.by_bin.get(&key) {
                Some((line, other)) if other.to_lowercase() != name.to_lowercase() => {
                    out.push(
                        Diagnostic::new(
                            "W303",
                            Severity::Warning,
                            b.row,
                            (bin.start, bin.end),
                            format!("bin {} already holds {}", bin.value, other),
                        )
                        .label(format!("first used on line {}", line))
                        .help("one bin per wine keeps the lookups sane, or ignore this if you stack them on purpose"),
                    );
                }
                Some(_) => {}
                None => {
                    self.by_bin.insert(key, (b.row.line_no, name));
                }
            }
        }
    }
}
