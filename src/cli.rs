#[derive(Debug, Default, PartialEq)]
pub struct Options {
    pub file: String,
    pub as_of: Option<i32>,
    pub disable: Vec<String>,
    pub strict: bool,
    pub styles: Option<String>,
    pub json: bool,
    pub explain: Option<String>,
}

pub const USAGE: &str = "usage: cellar-lint [options] <cellar.csv>

options:
  --format text|json  output style (default: text)
  --explain CODE    describe a rule, e.g. --explain W201, and exit
  --styles FILE     extra style ranges (`barolo = 8..40`), overrides built-ins
  --as-of YEAR      pretend it is this year (default: current year)
  --disable CODES   comma separated rule codes to skip, e.g. N101,W101
  --strict          exit with status 1 on warnings too
  -h, --help        show this text";

pub fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut opts = Options::default();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "--as-of" => {
                i += 1;
                let v = args.get(i).ok_or("--as-of needs a year")?;
                opts.as_of = Some(
                    v.parse::<i32>()
                        .map_err(|_| format!("--as-of: `{}` is not a year", v))?,
                );
            }
            "--disable" => {
                i += 1;
                let v = args.get(i).ok_or("--disable needs a list of codes")?;
                for code in v.split(',') {
                    let code = code.trim();
                    if !code.is_empty() {
                        opts.disable.push(code.to_ascii_uppercase());
                    }
                }
            }
            "--styles" => {
                i += 1;
                let v = args.get(i).ok_or("--styles needs a file")?;
                opts.styles = Some(v.clone());
            }
            "--format" => {
                i += 1;
                match args.get(i).map(|s| s.as_str()) {
                    Some("text") => opts.json = false,
                    Some("json") => opts.json = true,
                    Some(other) => return Err(format!("--format: unknown format `{}`", other)),
                    None => return Err("--format needs text or json".to_string()),
                }
            }
            "--explain" => {
                i += 1;
                let v = args.get(i).ok_or("--explain needs a rule code")?;
                opts.explain = Some(v.clone());
            }
            "--strict" => opts.strict = true,
            "-h" | "--help" => return Err(USAGE.to_string()),
            _ if a.starts_with('-') => return Err(format!("unknown option `{}`", a)),
            _ => {
                if !opts.file.is_empty() {
                    return Err("only one input file is supported".to_string());
                }
                opts.file = a.to_string();
            }
        }
        i += 1;
    }
    if opts.file.is_empty() && opts.explain.is_none() {
        return Err(USAGE.to_string());
    }
    Ok(opts)
}

/// current calendar year from the system clock (UTC)
pub fn current_year() -> i32 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs / 86400;
    // civil-from-days, Howard Hinnant's algorithm
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &[&str]) -> Vec<String> {
        s.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn basic() {
        let o = parse_args(&args(&["--as-of", "2030", "--strict", "c.csv"])).unwrap();
        assert_eq!(o.file, "c.csv");
        assert_eq!(o.as_of, Some(2030));
        assert!(o.strict);
    }

    #[test]
    fn disable_list() {
        let o = parse_args(&args(&["--disable", "n101, w101", "c.csv"])).unwrap();
        assert_eq!(o.disable, vec!["N101", "W101"]);
    }

    #[test]
    fn format_and_explain() {
        let o = parse_args(&args(&["--format", "json", "c.csv"])).unwrap();
        assert!(o.json);
        let o = parse_args(&args(&["--explain", "W201"])).unwrap();
        assert_eq!(o.explain.as_deref(), Some("W201"));
        assert!(parse_args(&args(&["--format", "xml", "c.csv"])).is_err());
    }

    #[test]
    fn errors() {
        assert!(parse_args(&args(&[])).is_err());
        assert!(parse_args(&args(&["--as-of", "soon", "c.csv"])).is_err());
        assert!(parse_args(&args(&["--wat", "c.csv"])).is_err());
        assert!(parse_args(&args(&["a.csv", "b.csv"])).is_err());
    }

    #[test]
    fn year_is_sane() {
        let y = current_year();
        assert!((2024..2200).contains(&y));
    }
}
