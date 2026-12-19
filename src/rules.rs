use crate::diag::{Diagnostic, Severity};
use crate::model::{Bottle, Cell, Vintage};

pub struct Config {
    pub as_of: i32,
}

pub const KNOWN_CODES: &[&str] = &["E001", "E002", "E003", "E004", "E005", "E006", "W101", "N101"];

/// how many years past the window before we stop calling it "a bit late"
pub const LONG_DEAD_YEARS: i32 = 2;

pub fn check_window(b: &Bottle, cfg: &Config, out: &mut Vec<Diagnostic>) {
    let (from, to) = match (&b.drink_from, &b.drink_to) {
        (Some(f), Some(t)) => (f, t),
        _ => return,
    };

    if from.value > to.value {
        out.push(
            Diagnostic::new(
                "E002",
                Severity::Error,
                b.row,
                (from.start.min(to.start), from.end.max(to.end)),
                format!(
                    "drinking window is backwards: {} to {}",
                    from.value, to.value
                ),
            )
            .label("drink_from is after drink_to")
            .help("did you swap the two columns?"),
        );
        // no point in checking the rest against a window that's nonsense
        return;
    }

    if let Some(v) = &b.vintage {
        if let Vintage::Year(y) = v.value {
            if from.value < y {
                out.push(
                    Diagnostic::new(
                        "E003",
                        Severity::Error,
                        b.row,
                        (from.start, from.end),
                        format!("window opens in {} but the wine is from {}", from.value, y),
                    )
                    .label("before the vintage")
                    .help("the earliest possible drinking year is the vintage itself"),
                );
            }
            if y > cfg.as_of {
                out.push(
                    Diagnostic::new(
                        "E004",
                        Severity::Error,
                        b.row,
                        (v.start, v.end),
                        format!("vintage {} is in the future (as of {})", y, cfg.as_of),
                    )
                    .label("not harvested yet")
                    .help("check for a typo in the year, or pass --as-of"),
                );
            }
        }
    }

    check_expiry(b, to, cfg, out);
}

fn check_expiry(b: &Bottle, to: &Cell<i32>, cfg: &Config, out: &mut Vec<Diagnostic>) {
    let gone = cfg.as_of - to.value;
    let name = b.display_name();
    if gone > LONG_DEAD_YEARS {
        out.push(
            Diagnostic::new(
                "E006",
                Severity::Error,
                b.row,
                (to.start, to.end),
                format!("{} is {} years past its window", name, gone),
            )
            .label(format!("window closed in {}", to.value))
            .help("open it or pour it out; if the window is wrong, fix the window"),
        );
    } else if gone > 0 {
        out.push(
            Diagnostic::new(
                "W101",
                Severity::Warning,
                b.row,
                (to.start, to.end),
                format!("{} is past its window", name),
            )
            .label(format!("closed in {}", to.value))
            .help("drink it soon, it may already be fading"),
        );
    } else if gone == 0 {
        out.push(
            Diagnostic::new(
                "N101",
                Severity::Note,
                b.row,
                (to.start, to.end),
                format!("{} is in the last year of its window", name),
            )
            .label("closes this year"),
        );
    }
}
