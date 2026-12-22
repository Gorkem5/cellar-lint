//! Tiny CSV reader. One record per line (no multi-line quoted fields), `#` starts
//! a comment line, and every field remembers where it sat in the raw line.

#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub text: String,
    /// byte offsets into `Row::raw`, end exclusive. For quoted fields this
    /// covers the quotes too.
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone)]
pub struct Row {
    pub line_no: usize,
    pub raw: String,
    pub fields: Vec<Field>,
    pub ignores: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Table {
    pub header: Vec<String>,
    pub rows: Vec<Row>,
}

#[derive(Debug, PartialEq)]
pub enum CsvError {
    Empty,
    UnterminatedQuote { line_no: usize },
}

impl std::fmt::Display for CsvError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CsvError::Empty => write!(f, "no header row found"),
            CsvError::UnterminatedQuote { line_no } => {
                write!(f, "unterminated quote on line {}", line_no)
            }
        }
    }
}

impl std::error::Error for CsvError {}

pub fn split_line(line: &str, line_no: usize) -> Result<Vec<Field>, CsvError> {
    let bytes = line.as_bytes();
    let mut fields = Vec::new();
    let mut i = 0;
    loop {
        // skip leading spaces
        while i < bytes.len() && bytes[i] == b' ' {
            i += 1;
        }
        let start = i;
        let mut text = String::new();
        if i < bytes.len() && bytes[i] == b'"' {
            i += 1;
            let mut closed = false;
            while i < bytes.len() {
                if bytes[i] == b'"' {
                    if i + 1 < bytes.len() && bytes[i + 1] == b'"' {
                        text.push('"');
                        i += 2;
                        continue;
                    }
                    closed = true;
                    i += 1;
                    break;
                }
                // push whole char, not just a byte
                let ch = line[i..].chars().next().unwrap();
                text.push(ch);
                i += ch.len_utf8();
            }
            if !closed {
                return Err(CsvError::UnterminatedQuote { line_no });
            }
            let end = i;
            // eat anything up to the next comma
            while i < bytes.len() && bytes[i] != b',' {
                i += 1;
            }
            fields.push(Field { text, start, end });
        } else {
            while i < bytes.len() && bytes[i] != b',' {
                i += 1;
            }
            let raw = &line[start..i];
            let trimmed = raw.trim_end();
            fields.push(Field {
                text: trimmed.to_string(),
                start,
                end: start + trimmed.len(),
            });
        }
        if i >= bytes.len() {
            break;
        }
        i += 1; // the comma
        if i >= bytes.len() {
            // trailing comma means one more empty field
            fields.push(Field {
                text: String::new(),
                start: i,
                end: i,
            });
            break;
        }
    }
    Ok(fields)
}

/// `# cellar-lint: ignore W201, W101` -> ["W201", "W101"]
fn parse_ignore(comment: &str) -> Vec<String> {
    let body = comment.trim_start_matches('#').trim();
    let rest = match body.strip_prefix("cellar-lint:") {
        Some(r) => r.trim(),
        None => return Vec::new(),
    };
    let codes = match rest.strip_prefix("ignore") {
        Some(c) => c,
        None => return Vec::new(),
    };
    codes
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_uppercase())
        .collect()
}

pub fn parse(src: &str) -> Result<Table, CsvError> {
    parse_with_ignores(src).map(|(table, _)| table)
}

/// Keep each directive's source location for linting, without changing the
/// flattened list of ignored codes exposed by Row.
pub(crate) fn parse_with_ignores(src: &str) -> Result<(Table, Vec<Row>), CsvError> {
    let mut header: Option<Vec<String>> = None;
    let mut rows = Vec::new();
    let mut comments = Vec::new();
    let mut pending: Vec<String> = Vec::new();
    let src = src.strip_prefix('\u{feff}').unwrap_or(src);
    for (idx, line) in src.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            let codes = parse_ignore(trimmed);
            if !codes.is_empty() {
                pending.extend_from_slice(&codes);
                comments.push(Row {
                    line_no,
                    raw: line.to_string(),
                    fields: Vec::new(),
                    ignores: codes,
                });
            }
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }
        let fields = split_line(line, line_no)?;
        if header.is_none() {
            header = Some(fields.iter().map(|f| f.text.to_ascii_lowercase()).collect());
            continue;
        }
        rows.push(Row {
            line_no,
            raw: line.to_string(),
            fields,
            ignores: std::mem::take(&mut pending),
        });
    }
    match header {
        Some(header) => Ok((Table { header, rows }, comments)),
        None => Err(CsvError::Empty),
    }
}

impl Table {
    pub fn col(&self, name: &str) -> Option<usize> {
        self.header.iter().position(|h| h == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_plain_fields() {
        let f = split_line("a,b,c", 1).unwrap();
        assert_eq!(f.len(), 3);
        assert_eq!(f[1].text, "b");
        assert_eq!((f[1].start, f[1].end), (2, 3));
    }

    #[test]
    fn quoted_field_with_comma() {
        let f = split_line("\"Ridge, Monte Bello\",2005", 1).unwrap();
        assert_eq!(f.len(), 2);
        assert_eq!(f[0].text, "Ridge, Monte Bello");
        assert_eq!((f[0].start, f[0].end), (0, 20));
        assert_eq!(f[1].text, "2005");
    }

    #[test]
    fn escaped_quote() {
        let f = split_line("\"the \"\"big\"\" one\",x", 1).unwrap();
        assert_eq!(f[0].text, "the \"big\" one");
    }

    #[test]
    fn unterminated_quote() {
        assert_eq!(
            split_line("\"oops,1", 7),
            Err(CsvError::UnterminatedQuote { line_no: 7 })
        );
    }

    #[test]
    fn trailing_comma_gives_empty_field() {
        let f = split_line("a,b,", 1).unwrap();
        assert_eq!(f.len(), 3);
        assert_eq!(f[2].text, "");
    }

    #[test]
    fn header_and_comments() {
        let t = parse("# my cellar\nProducer,Vintage\n\nRidge,2005\n").unwrap();
        assert_eq!(t.header, vec!["producer", "vintage"]);
        assert_eq!(t.rows.len(), 1);
        assert_eq!(t.rows[0].line_no, 4);
        assert_eq!(t.col("vintage"), Some(1));
    }

    #[test]
    fn junk_after_closing_quote_is_dropped() {
        let f = split_line("\"Ridge\"junk,2005", 1).unwrap();
        assert_eq!(f[0].text, "Ridge");
        assert_eq!(f[1].text, "2005");
    }

    #[test]
    fn utf8_in_quoted_field() {
        let f = split_line("\"Château Margaux\",1990", 1).unwrap();
        assert_eq!(f[0].text, "Château Margaux");
        assert_eq!(f[1].text, "1990");
    }

    #[test]
    fn bom_is_stripped() {
        let t = parse("\u{feff}producer,vintage\nRidge,2005\n").unwrap();
        assert_eq!(t.col("producer"), Some(0));
    }

    #[test]
    fn ignore_comment_attaches_to_next_row_only() {
        let t =
            parse("producer,vintage\n# cellar-lint: ignore W201, w101\nRidge,2005\nOther,2006\n")
                .unwrap();
        assert_eq!(t.rows[0].ignores, vec!["W201", "W101"]);
        assert!(t.rows[1].ignores.is_empty());
    }

    #[test]
    fn ordinary_comments_are_not_directives() {
        assert!(parse_ignore("# ignore W201 please").is_empty());
        assert!(parse_ignore("# cellar-lint: something else").is_empty());
    }

    #[test]
    fn empty_input() {
        assert!(matches!(parse("# nothing\n"), Err(CsvError::Empty)));
    }
}
