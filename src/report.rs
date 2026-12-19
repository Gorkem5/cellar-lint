use crate::diag::{Diagnostic, Severity};

pub fn render_text(path: &str, d: &Diagnostic) -> String {
    let mut out = String::new();
    let num = d.line_no.to_string();
    let gutter = " ".repeat(num.len());

    out.push_str(&format!("{}[{}]: {}\n", d.severity.label(), d.code, d.message));
    out.push_str(&format!("{}--> {}:{}\n", gutter, path, d.line_no));
    out.push_str(&format!("{} |\n", gutter));
    out.push_str(&format!("{} | {}\n", num, d.raw));

    let pad = " ".repeat(d.start);
    let width = if d.end > d.start { d.end - d.start } else { 1 };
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
