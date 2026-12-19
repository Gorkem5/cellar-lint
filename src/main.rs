use std::process::ExitCode;

use cellar_lint::cli::{current_year, parse_args};
use cellar_lint::diag::Severity;
use cellar_lint::explain::explain;
use cellar_lint::lint;
use cellar_lint::report::{render_json, render_text, summary};
use cellar_lint::rules::Config;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opts = match parse_args(&args) {
        Ok(o) => o,
        Err(msg) => {
            eprintln!("{}", msg);
            return ExitCode::from(2);
        }
    };

    if let Some(code) = &opts.explain {
        return match explain(code) {
            Some(text) => {
                print!("{}", text);
                ExitCode::SUCCESS
            }
            None => {
                eprintln!("no such rule `{}`", code);
                ExitCode::from(2)
            }
        };
    }

    let src = match std::fs::read_to_string(&opts.file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cannot read {}: {}", opts.file, e);
            return ExitCode::from(2);
        }
    };

    let mut cfg = Config::new(opts.as_of.unwrap_or_else(current_year));
    if let Some(path) = &opts.styles {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("cannot read {}: {}", path, e);
                return ExitCode::from(2);
            }
        };
        if let Err(e) = cfg.styles.merge_from_str(&text) {
            eprintln!("{}: {}", path, e);
            return ExitCode::from(2);
        }
    }
    let mut diags = match lint(&src, &cfg) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{}: {}", opts.file, e);
            return ExitCode::from(2);
        }
    };

    for c in &opts.disable {
        if !cellar_lint::rules::KNOWN_CODES.contains(&c.as_str()) {
            eprintln!("warning: --disable: unknown rule code `{}`", c);
        }
    }

    diags.retain(|d| !opts.disable.iter().any(|c| c == d.code));
    diags.sort_by_key(|d| d.line_no);

    if opts.json {
        println!("{}", render_json(&opts.file, &diags));
    } else {
        for d in &diags {
            println!("{}", render_text(&opts.file, d));
        }
        println!("{}", summary(&diags));
    }

    let errors = diags.iter().any(|d| d.severity == Severity::Error);
    let warnings = diags.iter().any(|d| d.severity == Severity::Warning);
    if errors || (opts.strict && warnings) {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
