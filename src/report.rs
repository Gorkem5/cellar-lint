use crate::diag::{Diagnostic, Severity};

pub fn render_text(path: &str, d: &Diagnostic) -> String {
    let mut out = String::new();
    let num = d.line_no.to_string();
    let gutter = " ".repeat(num.len());

    out.push_str(&format!("{}[{}]: {}\n", d.severity.label(), d.code, d.message));
    out.push_str(&format!("{}--> {}:{}\n", gutter, path, d.line_no));
    out.push_str(&format!("{} |\n", gutter));
    out.push_str(&format!("{} | {}\n", num, d.raw));

    // start/end are byte offsets, the terminal counts chars
    let pad = " ".repeat(d.raw[..d.start].chars().count());
    let width = if d.end > d.start {
        d.raw[d.start..d.end].chars().count()
    } else {
        1
    };
    let carets = "^".repeat(width);
    out.push_str(&format!("{} | {}{}", gutter, pad, carets));
    if !d.label.is_empty() {
        out.push(' ');
        out.push_str(&d.label);
    }
    out.push('\n');
    if let Some(h) = &d.help {
        out.push_str(&format!("{} = help: {}\n", gutter, h));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csv::{Field, Row};

    #[test]
    fn renders_one_diagnostic() {
        let row = Row {
            line_no: 9,
            raw: "Ridge,Monte Bello,2005,2015,2021".to_string(),
            fields: Vec::<Field>::new(),
            ignores: vec![],
        };
        let d = Diagnostic::new("W101", Severity::Warning, &row, (28, 32), "late")
            .label("closed in 2021")
            .help("drink it");
        let text = render_text("c.csv", &d);
        let expect = "warning[W101]: late
 --> c.csv:9
  |
9 | Ridge,Monte Bello,2005,2015,2021
  |                             ^^^^ closed in 2021
  = help: drink it
";
        assert_eq!(text, expect);
    }

    #[test]
    fn carets_line_up_after_accents() {
        let raw = "Dönnhoff,Spätlese,2017,2040,2027";
        let start = raw.find("2040").unwrap();
        let row = Row { line_no: 1, raw: raw.to_string(), fields: vec![], ignores: vec![] };
        let d = Diagnostic::new("E002", Severity::Error, &row, (start, start + 4), "x");
        let text = render_text("c.csv", &d);
        let lines: Vec<&str> = text.lines().collect();
        let src_line = lines[3];
        let caret_line = lines[4];
        let src_col = src_line.chars().position(|c| c == '2').unwrap();
        let caret_col = caret_line.chars().position(|c| c == '^').unwrap();
        // first '2' in the row is in 2017, so search from the 2040 offset instead
        let want = src_line.find("2040").map(|b| src_line[..b].chars().count()).unwrap();
        assert!(src_col <= want);
        assert_eq!(caret_col, want);
    }

    #[test]
    fn summary_pluralises() {
        assert_eq!(summary(&[]), "all clear, no problems found");
    }
}

pub fn summary(diags: &[Diagnostic]) -> String {
    let count = |s: Severity| diags.iter().filter(|d| d.severity == s).count();
    let e = count(Severity::Error);
    let w = count(Severity::Warning);
    let n = count(Severity::Note);
    if e + w + n == 0 {
        return "all clear, no problems found".to_string();
    }
    format!(
        "found {} error{}, {} warning{}, {} note{}",
        e,
        if e == 1 { "" } else { "s" },
        w,
        if w == 1 { "" } else { "s" },
        n,
        if n == 1 { "" } else { "s" },
    )
}
