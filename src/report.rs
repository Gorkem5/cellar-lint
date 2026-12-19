use crate::diag::{Diagnostic, Severity};

pub fn render_text(path: &str, d: &Diagnostic) -> String {
    let mut out = String::new();
    let num = d.line_no.to_string();
    let gutter = " ".repeat(num.len());

    out.push_str(&format!(
        "{}[{}]: {}\n",
        d.severity.label(),
        d.code,
        d.message
    ));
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

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// One JSON array, one object per diagnostic. Columns are 1-based, in chars.
pub fn render_json(path: &str, diags: &[Diagnostic]) -> String {
    let mut out = String::from("[");
    for (i, d) in diags.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let col = d.raw[..d.start].chars().count() + 1;
        let end_col = d.raw[..d.end].chars().count() + 1;
        out.push_str(&format!(
            "\n  {{\"file\": {}, \"line\": {}, \"column\": {}, \"end_column\": {}, \"code\": {}, \"severity\": {}, \"message\": {}, \"label\": {}, \"help\": {}}}",
            json_str(path),
            d.line_no,
            col,
            end_col,
            json_str(d.code),
            json_str(d.severity.label()),
            json_str(&d.message),
            json_str(&d.label),
            match &d.help {
                Some(h) => json_str(h),
                None => "null".to_string(),
            },
        ));
    }
    if !diags.is_empty() {
        out.push('\n');
    }
    out.push(']');
    out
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
        let row = Row {
            line_no: 1,
            raw: raw.to_string(),
            fields: vec![],
            ignores: vec![],
        };
        let d = Diagnostic::new("E002", Severity::Error, &row, (start, start + 4), "x");
        let text = render_text("c.csv", &d);
        let lines: Vec<&str> = text.lines().collect();
        let src_line = lines[3];
        let caret_line = lines[4];
        let src_col = src_line.chars().position(|c| c == '2').unwrap();
        let caret_col = caret_line.chars().position(|c| c == '^').unwrap();
        // first '2' in the row is in 2017, so search from the 2040 offset instead
        let want = src_line
            .find("2040")
            .map(|b| src_line[..b].chars().count())
            .unwrap();
        assert!(src_col <= want);
        assert_eq!(caret_col, want);
    }

    #[test]
    fn json_escapes_and_columns() {
        let row = Row {
            line_no: 3,
            raw: "Dönnhoff,\"x\",2040".to_string(),
            fields: vec![],
            ignores: vec![],
        };
        let start = row.raw.find("2040").unwrap();
        let d = Diagnostic::new(
            "E002",
            Severity::Error,
            &row,
            (start, start + 4),
            "say \"hi\"",
        );
        let j = render_json("a\\b.csv", &[d]);
        assert!(j.contains("\"file\": \"a\\\\b.csv\""));
        assert!(j.contains("\"message\": \"say \\\"hi\\\"\""));
        assert!(j.contains("\"column\": 14"));
        assert!(j.contains("\"help\": null"));
    }

    #[test]
    fn json_empty() {
        assert_eq!(render_json("x.csv", &[]), "[]");
    }

    #[test]
    fn summary_pluralises() {
        assert_eq!(summary(&[]), "all clear, no problems found");
    }
}
