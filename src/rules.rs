use crate::diag::{Diagnostic, Severity};
use crate::model::{Bottle, Cell, Vintage};
use crate::styles::StyleTable;

pub struct Config {
    pub as_of: i32,
    pub styles: StyleTable,
}

impl Config {
    pub fn new(as_of: i32) -> Config {
        Config {
            as_of,
            styles: StyleTable::builtin(),
        }
    }
}

pub const KNOWN_CODES: &[&str] = &[
    "E001", "E002", "E003", "E004", "E005", "E006", "W101", "W201", "W202", "W203", "W301", "W302",
    "W303", "N101", "N301", "N401",
];

const WARM_PLACES: &[&str] = &["kitchen", "garage", "attic", "loft", "conservatory"];

/// bottles that need to last this long shouldn't live somewhere warm
const LONG_KEEP_YEARS: i32 = 3;

pub fn check_storage(b: &Bottle, cfg: &Config, out: &mut Vec<Diagnostic>) {
    if let Some(q) = &b.qty {
        if q.value == 0 {
            out.push(
                Diagnostic::new(
                    "N301",
                    Severity::Note,
                    b.row,
                    (q.start, q.end),
                    format!("{} has qty 0", b.display_name()),
                )
                .label("nothing left")
                .help("remove the row, or keep it as a tasting record"),
            );
        }
    }

    let (place, to) = match (&b.storage, &b.drink_to) {
        (Some(p), Some(t)) => (p, t),
        _ => return,
    };
    let empty = b.qty.as_ref().is_some_and(|q| q.value == 0);
    if empty {
        return;
    }
    if WARM_PLACES.contains(&place.value.trim().to_lowercase().as_str())
        && to.value - cfg.as_of >= LONG_KEEP_YEARS
    {
        out.push(
            Diagnostic::new(
                "W301",
                Severity::Warning,
                b.row,
                (place.start, place.end),
                format!(
                    "{} is meant to keep until {} but is stored in the {}",
                    b.display_name(),
                    to.value,
                    place.value
                ),
            )
            .label("too warm for long keeping")
            .help(
                "move it somewhere cool and steady, or shorten the window if you'll drink it soon",
            ),
        );
    }
}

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

/// Compares the window with what the style normally does. Only for vintage
/// wines, NV bottles have no harvest year to count from.
pub fn check_style(b: &Bottle, cfg: &Config, out: &mut Vec<Diagnostic>) {
    let style = match &b.style {
        Some(s) => s,
        None => return,
    };
    let year = match b.vintage.as_ref().map(|v| v.value) {
        Some(Vintage::Year(y)) => y,
        _ => return,
    };
    let (from, to) = match (&b.drink_from, &b.drink_to) {
        (Some(f), Some(t)) => (f, t),
        _ => return,
    };

    let range = match cfg.styles.get(&style.value) {
        Some(r) => r,
        None => {
            let mut d = Diagnostic::new(
                "W203",
                Severity::Warning,
                b.row,
                (style.start, style.end),
                format!("unknown style `{}`", style.value),
            )
            .label("not in the style table");
            d = match cfg.styles.suggest(&style.value) {
                Some(s) => d.help(format!("did you mean `{}`?", s)),
                None => d.help("add it with --styles <file> to get window checks"),
            };
            out.push(d);
            return;
        }
    };

    // the window is already broken, E002/E003 say that better
    if from.value > to.value || from.value < year {
        return;
    }

    let opens = from.value - year;
    let closes = to.value - year;
    if opens < range.earliest {
        out.push(
            Diagnostic::new(
                "W201",
                Severity::Warning,
                b.row,
                (from.start, from.end),
                format!(
                    "{} opens {} years after harvest, {} usually needs at least {}",
                    b.display_name(),
                    opens,
                    style.value,
                    range.earliest
                ),
            )
            .label("probably too early")
            .help(format!(
                "for {} the window normally starts around {}",
                style.value,
                year + range.earliest
            )),
        );
    }
    if closes > range.latest {
        out.push(
            Diagnostic::new(
                "W202",
                Severity::Warning,
                b.row,
                (to.start, to.end),
                format!(
                    "{} is meant to last {} years, {} rarely goes past {}",
                    b.display_name(),
                    closes,
                    style.value,
                    range.latest
                ),
            )
            .label("probably too late")
            .help(format!(
                "for {} the window normally ends by {}",
                style.value,
                year + range.latest
            )),
        );
    }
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
