pub struct Rule {
    pub code: &'static str,
    pub title: &'static str,
    pub text: &'static str,
}

// FIXME: the year counts in E006 and W301 below are copies of LONG_DEAD_YEARS
// and LONG_KEEP_YEARS in rules.rs, keep them in sync by hand for now.
pub const RULES: &[Rule] = &[
    Rule {
        code: "E001",
        title: "not a number",
        text: "A vintage, drink_from, drink_to or qty cell could not be read as a whole number. Vintage may also be NV. Typical causes are a typo like 20l8 or a decimal such as 2015.5.",
    },
    Rule {
        code: "E002",
        title: "backwards window",
        text: "drink_from is later than drink_to. Usually the two columns got swapped while typing.",
    },
    Rule {
        code: "E003",
        title: "window opens before the vintage",
        text: "The wine cannot be drunk before it was harvested. Either the vintage or drink_from is wrong.",
    },
    Rule {
        code: "E004",
        title: "vintage in the future",
        text: "The vintage is later than the --as-of year (the current year by default). Check for a typo, or pass --as-of if you are planning ahead.",
    },
    Rule {
        code: "E005",
        title: "missing value",
        text: "A required column (producer, wine, vintage, drink_from, drink_to) is empty, or the row ends before it.",
    },
    Rule {
        code: "E006",
        title: "long past its window",
        text: "The window closed more than 2 years before the --as-of year. After that long the bottle is most likely undrinkable, or the window is wrong. Closer misses are W101.",
    },
    Rule {
        code: "W101",
        title: "past its window",
        text: "drink_to is in the past, by up to 2 years. Drink it soon.",
    },
    Rule {
        code: "W201",
        title: "window opens too early for the style",
        text: "drink_from is fewer years after the vintage than the style table says the style needs. See the built-in table in src/styles.rs, or override it with --styles.",
    },
    Rule {
        code: "W202",
        title: "window closes too late for the style",
        text: "drink_to is more years after the vintage than the style normally manages. Often a typo (2050 instead of 2030).",
    },
    Rule {
        code: "W203",
        title: "unknown style",
        text: "The style is not in the style table, so no plausibility check happens. A close name is suggested when there is one. Add your own with --styles.",
    },
    Rule {
        code: "W301",
        title: "long keeper in a warm place",
        text: "A bottle meant to last 3 or more years sits in the kitchen, garage, attic, loft or conservatory. Heat speeds up ageing and spoils wine.",
    },
    Rule {
        code: "W302",
        title: "duplicate row",
        text: "Same producer, wine, vintage and bin as an earlier row. Merge them and add up the qty.",
    },
    Rule {
        code: "W303",
        title: "bin shared by different wines",
        text: "Two different wines claim the same bin.",
    },
    Rule {
        code: "N101",
        title: "last year of the window",
        text: "drink_to is the current (--as-of) year. Not an error, but this is the year to open it.",
    },
    Rule {
        code: "N301",
        title: "empty bin",
        text: "qty is 0. Remove the row or keep it as a record.",
    },
    Rule {
        code: "N401",
        title: "unused ignore comment",
        text: "An ignore comment suppressed nothing on the next data row, or there was no next row. Remove the comment or check its rule codes.",
    },
];

pub fn explain(code: &str) -> Option<String> {
    let code = code.to_ascii_uppercase();
    RULES
        .iter()
        .find(|r| r.code == code)
        .map(|r| format!("{}: {}\n\n{}\n", r.code, r.title, r.text))
}
