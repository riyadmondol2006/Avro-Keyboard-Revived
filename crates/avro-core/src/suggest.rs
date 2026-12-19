//! Builds the suggestion list for a phonetic word. Port of
//! `TE2BCharBased.ParseAndSend` (dictionary search, suffixes,
//! abbreviations, similarity sort, remembered choices).

use std::collections::HashMap;

use crate::autocorrect::AutoCorrect;
use crate::chars::*;
use crate::phonetic::{self, ParserOptions};
use crate::settings::EngineSettings;
use crate::{abbreviation, dictionary, levenshtein, regex_builder};

/// Longest English word that gets dictionary suggestions.
pub const MAX_ENGLISH_LEN: usize = 50;

/// A suggestion list and the item selected by default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Suggestions {
    pub items: Vec<String>,
    pub selected: usize,
}

/// Characters ignored when matching a remembered choice against the list.
const ESCAPED: &[char] = &[
    '\\', '|', '(', ')', '[', ']', '{', '}', '^', '$', '*', '+', '?', '.', '~', '!', '@', '#', '%',
    '&', '-', '_', '=', '\'', '"', ';', '<', '>', '/', ',', ':', '`', '\u{9F3}', '\u{964}',
];

pub fn escape_special(s: &str) -> String {
    s.chars().filter(|c| !ESCAPED.contains(c)).collect()
}

/// Split leading/trailing punctuation off the typed word
/// (`TE2BCharBased.CutText`, slightly different from the parser's version).
pub fn cut_text(input: &str) -> (String, String, String) {
    let s: Vec<char> = input.chars().collect();
    let len = s.len();
    let mut p = 0;
    for (i, c) in s.iter().enumerate() {
        match c {
            '~' | '!' | '@' | '#' | '%' | '&' | '*' | '(' | ')' | '-' | '_' | '=' | '+' | '['
            | ']' | '{' | '}' | '\'' | '"' | ';' | '<' | '>' | '/' | '?' | '|' | '\\' | '.'
            | ',' | '`' => p = i + 1,
            _ => break,
        }
    }
    let mut q = 0;
    for (i, c) in s.iter().rev().take(len - p).enumerate() {
        match c {
            '~' | '!' | '@' | '#' | '%' | '&' | '*' | '(' | ')' | '-' | '_' | '=' | '+' | '['
            | ']' | '{' | '}' | '\'' | '"' | ';' | '<' | '>' | '/' | '.' | '?' | '|' | '\\'
            | ',' | '`' | ':' => q = i + 1,
            _ => break,
        }
    }
    (
        s[..p].iter().collect(),
        s[p..len - q].iter().collect(),
        s[len - q..].iter().collect(),
    )
}

/// Remembers which suggestion the user picked for an English word.
#[derive(Debug, Clone, Default)]
pub struct ChoiceMemory {
    map: HashMap<String, String>,
    /// Words changed since the last save (only these are written back, so a
    /// list cleared by the settings app is not brought back).
    dirty: std::collections::BTreeSet<String>,
}

impl ChoiceMemory {
    /// Load from the `CandidateOptions.dat` text format (first line is a
    /// header, then `english bangla` per line).
    pub fn parse(text: &str) -> Self {
        let mut map = HashMap::new();
        // The original saved this file as UTF-8 *with* a byte order mark.
        let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with("//") {
                continue;
            }
            if let Some((k, v)) = line.split_once(' ') {
                map.insert(k.to_string(), v.trim().to_string());
            }
        }
        Self {
            map,
            dirty: Default::default(),
        }
    }

    pub fn serialize(&self) -> String {
        let mut keys: Vec<_> = self.map.keys().collect();
        keys.sort();
        let mut s = String::from(
            "// Avro Phonetic Candidate Selection Options (Do not remove this line)\n",
        );
        for k in keys {
            s.push_str(k);
            s.push(' ');
            s.push_str(&self.map[k]);
            s.push('\n');
        }
        s
    }

    pub fn get(&self, english: &str) -> Option<&str> {
        self.map.get(english).map(String::as_str)
    }

    pub fn set(&mut self, english: &str, bangla: &str) {
        if english.trim().is_empty() {
            return;
        }
        if self.map.get(english).map(String::as_str) != Some(bangla) {
            self.map.insert(english.to_string(), bangla.to_string());
            self.dirty.insert(english.to_string());
        }
    }

    /// All remembered `(english, bangla)` pairs.
    pub fn entries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.map.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    pub fn clear(&mut self) {
        self.map.clear();
        self.dirty.clear();
    }

    /// `(english, bangla)` pairs changed since the last save.
    pub fn dirty_entries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.dirty
            .iter()
            .filter_map(|k| self.map.get(k).map(|v| (k.as_str(), v.as_str())))
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// True when changed since the last [`ChoiceMemory::mark_saved`].
    pub fn is_dirty(&self) -> bool {
        !self.dirty.is_empty()
    }

    pub fn mark_saved(&mut self) {
        self.dirty.clear();
    }
}

/// Per-word cache of dictionary results, indexed by English prefix length.
/// Suffix suggestions reuse the results of the word's prefixes.
#[derive(Debug, Default)]
pub struct Suggester {
    cache: HashMap<usize, (String, Vec<String>)>,
}

impl Suggester {
    pub fn new() -> Self {
        Self::default()
    }

    /// Forget cached prefix results (call when a word is finished).
    pub fn reset(&mut self) {
        self.cache.clear();
    }

    fn parser_opts(s: &EngineSettings) -> ParserOptions {
        ParserOptions {
            jo_nukta: s.jo_nukta,
            colon_is_bisharga: s.colon_is_bisharga,
        }
    }

    /// Build the suggestion list for the English text typed so far.
    pub fn suggest(
        &mut self,
        english: &str,
        settings: &EngineSettings,
        autocorrect: &AutoCorrect,
        memory: &ChoiceMemory,
    ) -> Suggestions {
        let opts = Self::parser_opts(settings);
        let with_ac = phonetic::convert(english, Some(autocorrect), opts);
        let plain = phonetic::convert(english, None, opts);

        let mut items = vec![with_ac.clone()];
        if with_ac != plain {
            items.push(plain.clone());
        }

        let select_auto = |items: &Vec<String>| -> usize {
            if with_ac != plain {
                let want = if settings.autocorrect {
                    &with_ac
                } else {
                    &plain
                };
                find_item(items, want).unwrap_or(0)
            } else {
                0
            }
        };

        if !settings.suggestions {
            let selected = select_auto(&items);
            return Suggestions { items, selected };
        }

        let (start, mid, end) = cut_text(english);
        let mid_len = mid.chars().count();
        if mid_len == 0 || mid_len > MAX_ENGLISH_LEN {
            // Item 0 is the autocorrected word: picking it here would
            // autocorrect even with autocorrect turned off.
            let selected = select_auto(&items);
            return Suggestions { items, selected };
        }

        let mut words = match self.cache.get(&mid_len) {
            Some((cached_for, results)) if *cached_for == mid => results.clone(),
            _ => {
                let mut found = regex_builder::build(&mid)
                    .map(|p| dictionary::search(&mid, &p))
                    .unwrap_or_default();
                fix_zwnj_zwj(&mut found);
                self.cache.insert(mid_len, (mid.clone(), found.clone()));
                found
            }
        };
        self.add_suffixes(&mid, &mut words);
        // Stable sort by similarity to the plain phonetic conversion.
        words.sort_by_cached_key(|w| levenshtein::distance(&plain, w));
        if let Some(abbr) = abbreviation::convert(&mid) {
            words.push(abbr);
        }
        if !start.is_empty() || !end.is_empty() {
            let pre = phonetic::convert(&start, None, opts);
            let post = phonetic::convert(&end, None, opts);
            for w in &mut words {
                *w = format!("{pre}{w}{post}");
            }
        }
        let dictionary_first = words.first().cloned();
        for w in &words {
            if *w != with_ac && *w != plain && !items.contains(w) {
                items.push(w.clone());
            }
        }
        if settings.offer_english_word && !items.iter().any(|i| i == english) {
            items.push(english.to_string());
        }

        let remembered = memory
            .get(&mid)
            .filter(|_| settings.remember_choices)
            .and_then(|r| find_item(&items, r));
        let selected = if let Some(i) = remembered {
            i
        } else if words.is_empty() || mid_len == 1 {
            // The original selects the first item here, which is the
            // autocorrected word; honour the autocorrect switch instead.
            select_auto(&items)
        } else if with_ac != plain && settings.autocorrect {
            find_item(&items, &with_ac).unwrap_or(0)
        } else if settings.prefer_dictionary_word {
            dictionary_first
                .and_then(|d| find_item(&items, &d))
                .unwrap_or(0)
        } else {
            find_item(&items, &plain).unwrap_or(0)
        };
        Suggestions { items, selected }
    }

    fn add_suffixes(&self, mid: &str, words: &mut Vec<String>) {
        let chars: Vec<char> = mid.chars().collect();
        let len = chars.len();
        if len < 2 {
            return;
        }
        let suffixes = dictionary::suffixes();
        let mut extra = Vec::new();
        for j in 1..len {
            let suffix_en: String = chars[j..].iter().collect::<String>().to_lowercase();
            let Some(suffix_bn) = suffixes.get(suffix_en.as_str()) else {
                continue;
            };
            let prefix: String = chars[..j].iter().collect();
            let Some((cached_for, results)) = self.cache.get(&j) else {
                continue;
            };
            if *cached_for != prefix {
                continue;
            }
            for r in results {
                let last = r.chars().last();
                let mut base = r.clone();
                let word = if last.is_some_and(is_vowel) && starts_with_kar(suffix_bn) {
                    format!("{base}{B_Y}{suffix_bn}")
                } else if last == Some('\u{9CE}') {
                    base.pop();
                    format!("{base}{B_T}{suffix_bn}")
                } else if last == Some('\u{982}') {
                    base.pop();
                    format!("{base}{B_NGA}{suffix_bn}")
                } else {
                    format!("{base}{suffix_bn}")
                };
                extra.push(word);
            }
        }
        for w in extra {
            if !words.contains(&w) {
                words.push(w);
            }
        }
        words.sort();
    }
}

fn find_escaped(items: &[String], wanted: &str) -> Option<usize> {
    items.iter().position(|i| escape_special(i) == wanted)
}

/// `want` itself, else an item that differs only in punctuation. Exact
/// first: emoticons like `>.<` are all punctuation and would otherwise
/// match the first item.
fn find_item(items: &[String], want: &str) -> Option<usize> {
    items
        .iter()
        .position(|i| i == want)
        .or_else(|| find_escaped(items, &escape_special(want)))
}

/// র + ZWNJ + ্ + য  ->  র + ZWJ + ্ + য  (র‍্য renders correctly).
fn fix_zwnj_zwj(words: &mut [String]) {
    let from = format!("{B_R}{ZWNJ}{B_HASANTA}{B_Z}");
    let to = format!("{B_R}{ZWJ}{B_HASANTA}{B_Z}");
    for w in words {
        if w.contains(&from) {
            *w = w.replace(&from, &to);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(words: &[&str]) -> Suggestions {
        let mut s = Suggester::new();
        let settings = EngineSettings::default();
        let ac = AutoCorrect::builtin();
        let mem = ChoiceMemory::default();
        let mut last = Suggestions::default();
        for w in words {
            last = s.suggest(w, &settings, &ac, &mem);
        }
        last
    }

    #[test]
    fn suggests_dictionary_words() {
        let r = run(&["b", "ba", "ban", "bang", "bangl", "bangla"]);
        assert_eq!(r.items[r.selected], "বাংলা");
        assert!(r.items.len() > 1);
        assert_eq!(r.items.last().unwrap(), "bangla");
    }

    #[test]
    fn suffix_words_use_prefix_cache() {
        let r = run(&["a", "am", "ama", "amad", "amade", "amader"]);
        assert!(r.items.iter().any(|w| w == "আমাদের"), "{:?}", r.items);
    }

    #[test]
    fn punctuation_is_kept() {
        let r = run(&["\"", "\"a", "\"am", "\"ami", "\"ami,"]);
        assert_eq!(r.items[r.selected], "\"আমি,");
    }

    #[test]
    fn remembered_choice_wins() {
        let mut s = Suggester::new();
        let settings = EngineSettings::default();
        let ac = AutoCorrect::builtin();
        let mut mem = ChoiceMemory::default();
        let first = s.suggest("kemon", &settings, &ac, &mem);
        let other = first
            .items
            .iter()
            .find(|i| **i != first.items[first.selected] && i.as_str() != "kemon")
            .unwrap()
            .clone();
        mem.set("kemon", &other);
        s.reset();
        let again = s.suggest("kemon", &settings, &ac, &mem);
        assert_eq!(again.items[again.selected], other);
    }

    #[test]
    fn autocorrect_off_is_off() {
        // `abhishek` has no dictionary match, which used to fall back to
        // item 0: the autocorrected অভিষেক.
        let settings = EngineSettings {
            autocorrect: false,
            ..Default::default()
        };
        let ac = AutoCorrect::builtin();
        let mem = ChoiceMemory::default();
        let mut s = Suggester::new();
        let plain = phonetic::convert("abhishek", None, Default::default());
        let r = s.suggest("abhishek", &settings, &ac, &mem);
        assert_ne!(plain, "অভিষেক");
        assert_eq!(r.items[r.selected], plain);
        // Too long for the dictionary search.
        let long = "abhishek".repeat(7);
        s.reset();
        let r = s.suggest(&long, &settings, &ac, &mem);
        assert_eq!(
            r.items[r.selected],
            phonetic::convert(&long, None, Default::default())
        );
        // With autocorrect on, the autocorrected word is still the default.
        let on = EngineSettings::default();
        s.reset();
        let r = s.suggest("abhishek", &on, &ac, &mem);
        assert_eq!(r.items[r.selected], "অভিষেক");
    }

    #[test]
    fn autocorrect_off_never_autocorrects() {
        // Built-in entries: with autocorrect off the default must never be
        // the autocorrected form.
        let settings = EngineSettings {
            autocorrect: false,
            ..Default::default()
        };
        let ac = AutoCorrect::builtin();
        let mem = ChoiceMemory::default();
        let mut s = Suggester::new();
        let mut bad = Vec::new();
        // Every 8th entry keeps debug test runs fast; all of them pass.
        for (from, _) in crate::autocorrect::parse(crate::autocorrect::BUILTIN)
            .into_iter()
            .step_by(8)
        {
            let with_ac = phonetic::convert(&from, Some(&ac), Default::default());
            let plain = phonetic::convert(&from, None, Default::default());
            if with_ac == plain {
                continue;
            }
            s.reset();
            let r = s.suggest(&from, &settings, &ac, &mem);
            if r.items[r.selected] == with_ac {
                bad.push(from);
            }
        }
        assert!(
            bad.is_empty(),
            "{} still autocorrect: {:?}",
            bad.len(),
            &bad[..bad.len().min(10)]
        );
    }

    #[test]
    fn memory_parses_original_file_with_bom() {
        let m = ChoiceMemory::parse(
            "\u{FEFF}// Avro Phonetic Candidate Selection Options (Do not remove this line)\r\nkemon কেমোন\r\n",
        );
        assert_eq!(m.len(), 1);
        assert_eq!(m.get("kemon"), Some("কেমোন"));
    }

    #[test]
    fn cut_text_variant() {
        assert_eq!(cut_text("(ami)"), ("(".into(), "ami".into(), ")".into()));
        assert_eq!(cut_text("ami:"), ("".into(), "ami".into(), ":".into()));
    }

    #[test]
    fn memory_roundtrip() {
        let mut m = ChoiceMemory::default();
        m.set("ami", "আমি");
        let m2 = ChoiceMemory::parse(&m.serialize());
        assert_eq!(m2.get("ami"), Some("আমি"));
    }
}
