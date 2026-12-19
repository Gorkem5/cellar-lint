use std::collections::BTreeMap;

/// Years after the vintage that a sensible window can start / end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AgeRange {
    pub earliest: i32,
    pub latest: i32,
}

#[derive(Debug, Clone)]
pub struct StyleTable {
    map: BTreeMap<String, AgeRange>,
}

const DEFAULTS: &[(&str, i32, i32)] = &[
    ("barolo", 8, 40),
    ("bordeaux", 8, 40),
    ("burgundy-red", 5, 25),
    ("burgundy-white", 3, 15),
    ("chianti", 2, 12),
    ("beaujolais", 0, 4),
    ("rioja-reserva", 5, 25),
    ("syrah-rhone", 5, 25),
    ("loire-cabernet-franc", 3, 25),
    ("white-crisp", 0, 4),
    ("chardonnay-oaked", 1, 10),
    ("riesling", 2, 30),
    ("sauternes", 5, 50),
    ("rose", 0, 3),
    ("champagne-vintage", 5, 25),
    ("port-vintage", 15, 60),
];

impl StyleTable {
    pub fn builtin() -> StyleTable {
        let mut map = BTreeMap::new();
        for (name, lo, hi) in DEFAULTS {
            map.insert(
                name.to_string(),
                AgeRange {
                    earliest: *lo,
                    latest: *hi,
                },
            );
        }
        StyleTable { map }
    }

    /// Lines look like `barolo = 8..40`. `#` starts a comment. Entries override
    /// (or add to) whatever is already in the table.
    pub fn merge_from_str(&mut self, src: &str) -> Result<(), String> {
        for (i, line) in src.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let (name, range) = line
                .split_once('=')
                .ok_or(format!("line {}: expected `style = from..to`", i + 1))?;
            let (lo, hi) = range
                .trim()
                .split_once("..")
                .ok_or(format!("line {}: range should look like 8..40", i + 1))?;
            let lo: i32 = lo
                .trim()
                .parse()
                .map_err(|_| format!("line {}: bad number `{}`", i + 1, lo.trim()))?;
            let hi: i32 = hi
                .trim()
                .parse()
                .map_err(|_| format!("line {}: bad number `{}`", i + 1, hi.trim()))?;
            if lo > hi {
                return Err(format!("line {}: {} is bigger than {}", i + 1, lo, hi));
            }
            self.map.insert(
                name.trim().to_ascii_lowercase(),
                AgeRange {
                    earliest: lo,
                    latest: hi,
                },
            );
        }
        Ok(())
    }

    pub fn get(&self, style: &str) -> Option<AgeRange> {
        self.map.get(&style.to_ascii_lowercase()).copied()
    }

    /// closest known style name, if it's reasonably close
    pub fn suggest(&self, style: &str) -> Option<&str> {
        let style = style.to_ascii_lowercase();
        let mut best: Option<(&str, usize)> = None;
        for name in self.map.keys() {
            let d = edit_distance(&style, name);
            if best.is_none_or(|(_, bd)| d < bd) {
                best = Some((name.as_str(), d));
            }
        }
        // allow roughly one typo per three letters
        let limit = (style.chars().count() / 3).clamp(1, 3);
        match best {
            Some((n, d)) if d <= limit => Some(n),
            _ => None,
        }
    }

    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.map.keys()
    }
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        prev = cur;
    }
    prev[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_has_barolo() {
        let t = StyleTable::builtin();
        assert_eq!(
            t.get("Barolo"),
            Some(AgeRange {
                earliest: 8,
                latest: 40
            })
        );
        assert_eq!(t.get("nope"), None);
    }

    #[test]
    fn merge_overrides() {
        let mut t = StyleTable::builtin();
        t.merge_from_str("# mine\nbarolo = 5..30\nmy-pet-nat = 0..2\n")
            .unwrap();
        assert_eq!(t.get("barolo").unwrap().earliest, 5);
        assert!(t.get("my-pet-nat").is_some());
    }

    #[test]
    fn merge_rejects_garbage() {
        let mut t = StyleTable::builtin();
        assert!(t.merge_from_str("barolo 5..30").is_err());
        assert!(t.merge_from_str("barolo = 5-30").is_err());
        assert!(t.merge_from_str("barolo = 30..5").is_err());
        assert!(t.merge_from_str("barolo = a..5").is_err());
    }

    #[test]
    fn suggestions() {
        let t = StyleTable::builtin();
        assert_eq!(t.suggest("barollo"), Some("barolo"));
        assert_eq!(t.suggest("riesing"), Some("riesling"));
        assert_eq!(t.suggest("zzzzzzzzzzzz"), None);
        // too short to guess from
        assert_eq!(t.suggest("red"), None);
    }
}
