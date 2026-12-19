//! The Avro Phonetic word list and suffix table.
//!
//! The word list is compiled into the binary as plain text
//! (`data/dictionary.txt`, ~160k words) and searched in place, so it costs
//! no extra memory per process and loads instantly. Words are grouped in
//! tables by their first Bangla letter, exactly like the original
//! `Database.db3`, and the same rules decide which tables to search for a
//! given English input (`uRegExPhoneticSearch.pas`).

use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

use regex::RegexBuilder;

const DICTIONARY: &str = include_str!("../data/dictionary.txt");
const SUFFIX: &str = include_str!("../data/suffix.txt");

/// One table of the word list: all its words, newline separated.
#[derive(Debug, Clone, Copy)]
struct Table {
    name: &'static str,
    words: &'static str,
}

fn tables() -> &'static HashMap<&'static str, Table> {
    static T: OnceLock<HashMap<&'static str, Table>> = OnceLock::new();
    T.get_or_init(|| {
        let mut map = HashMap::new();
        let mut current: Option<(&'static str, usize)> = None;
        let mut offset = 0usize;
        for line in DICTIONARY.split_inclusive('\n') {
            if let Some(name) = line.strip_prefix('@') {
                if let Some((n, start)) = current.take() {
                    map.insert(
                        n,
                        Table {
                            name: n,
                            words: &DICTIONARY[start..offset],
                        },
                    );
                }
                current = Some((name.trim_end(), offset + line.len()));
            }
            offset += line.len();
        }
        if let Some((n, start)) = current {
            map.insert(
                n,
                Table {
                    name: n,
                    words: &DICTIONARY[start..],
                },
            );
        }
        map
    })
}

/// English suffix -> Bangla suffix (e.g. `der` -> দের).
pub fn suffixes() -> &'static HashMap<&'static str, &'static str> {
    static S: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    S.get_or_init(|| {
        SUFFIX
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .filter_map(|l| l.split_once(' '))
            .map(|(e, b)| (e, b.trim()))
            .collect()
    })
}

/// Which tables to search for input starting with `first` (lowercase).
/// Mirrors the fast-search rules of the original program.
fn tables_for(first: char) -> &'static [&'static str] {
    match first {
        'a' => &["A", "AA", "E", "OI", "O", "NYA", "Y"],
        'b' => &["B", "BH"],
        'c' => &["C", "CH", "K"],
        'd' => &["D", "Dh", "Dd", "Ddh"],
        'e' => &["I", "II", "E", "Y"],
        'f' => &["PH"],
        'g' => &["G", "Gh", "J"],
        'h' => &["H"],
        'i' => &["AA", "I", "II", "Y"],
        'j' => &["J", "JH", "Z"],
        'k' => &["K", "KH"],
        'l' => &["L"],
        'm' => &["H", "M"],
        'n' => &["N", "NYA", "NGA", "NN"],
        'o' => &["A", "U", "UU", "OI", "O", "OU", "Y"],
        'p' => &["P", "PH"],
        'q' => &["K"],
        'r' => &["RRI", "H", "R", "RR", "RRH"],
        's' => &["S", "SH", "SS"],
        't' => &["T", "TH", "TT", "TTH", "Khandatta"],
        'u' => &["U", "UU", "Y"],
        'v' => &["BH"],
        'w' => &["O"],
        'x' => &["E", "K"],
        'y' => &["I", "Y"],
        'z' => &["H", "J", "JH", "Z"],
        _ => &[],
    }
}

/// Find all dictionary words matching the phonetic `pattern` (built by
/// [`crate::regex_builder::build`]) for the English input `english`.
/// Results are sorted and de-duplicated.
pub fn search(english: &str, pattern: &str) -> Vec<String> {
    let Some(first) = english.chars().next().map(|c| c.to_ascii_lowercase()) else {
        return Vec::new();
    };
    let names = tables_for(first);
    if names.is_empty() {
        return Vec::new();
    }
    // Small regex cache limits keep the memory used per key press low.
    let Ok(re) = RegexBuilder::new(&format!("^(?:{pattern})$"))
        .size_limit(32 << 20)
        .dfa_size_limit(4 << 20)
        .build()
    else {
        return Vec::new();
    };
    let all = tables();
    let mut out = BTreeSet::new();
    for name in names {
        if let Some(t) = all.get(name) {
            debug_assert_eq!(t.name, *name);
            for w in t.words.lines() {
                if re.is_match(w) {
                    out.insert(w.to_string());
                }
            }
        }
    }
    out.into_iter().collect()
}

/// Is `word` in the dictionary (any table)?
pub fn contains(word: &str) -> bool {
    tables()
        .values()
        .any(|t| t.words.lines().any(|w| w == word))
}
/// Total number of words in the built-in dictionary.
pub fn word_count() -> usize {
    tables().values().map(|t| t.words.lines().count()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_all_tables() {
        assert_eq!(tables().len(), 47);
        assert!(word_count() > 150_000);
        assert!(suffixes().len() > 700);
        assert_eq!(suffixes().get("der"), Some(&"দের"));
    }

    #[test]
    fn finds_words() {
        let p = crate::regex_builder::build("bangla").unwrap();
        let r = search("bangla", &p);
        assert!(r.iter().any(|w| w == "বাংলা"), "{r:?}");
        let p = crate::regex_builder::build("ami").unwrap();
        let r = search("ami", &p);
        assert!(r.iter().any(|w| w == "আমি"), "{r:?}");
    }
}
