//! Autocorrect dictionary: maps what people commonly type to the spelling
//! Avro Phonetic needs (e.g. `amr` -> `amar`). The built-in list comes from
//! the original `autodict.dct`; users can add their own entries, which are
//! kept in a separate file so upgrades never lose them.

use std::collections::HashMap;
use std::sync::OnceLock;

/// The built-in autocorrect list shipped with the program.
pub const BUILTIN: &str = include_str!("../data/autocorrect.txt");

/// Parse the `autodict.dct` text format: one `from to` pair per line,
/// lines starting with `/` are comments.
pub fn parse(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('/') {
            continue;
        }
        if let Some((from, to)) = line.split_once(' ') {
            let to = to.trim();
            if !from.is_empty() && !to.is_empty() {
                out.push((from.to_string(), to.to_string()));
            }
        }
    }
    out
}

/// Serialize entries back to the `autodict.dct` format.
pub fn serialize(entries: &[(String, String)]) -> String {
    let mut s = String::from(
        "// Avro Keyboard Revived - my autocorrect words (one \"typed replacement\" pair per line)\n",
    );
    for (from, to) in entries {
        s.push_str(from);
        s.push(' ');
        s.push_str(to);
        s.push('\n');
    }
    s
}

/// The built-in list, parsed once per process on first use and shared by
/// every engine (the input method may run one engine per application
/// thread).
fn builtin_map() -> &'static HashMap<&'static str, &'static str> {
    static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    MAP.get_or_init(|| {
        BUILTIN
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('/'))
            .filter_map(|l| l.split_once(' '))
            .map(|(k, v)| (k, v.trim()))
            .filter(|(k, v)| !k.is_empty() && !v.is_empty())
            .collect()
    })
}

/// Built-in entries plus the user's own (user entries win). Creating one is
/// free: the built-in list is shared and only parsed when first needed.
#[derive(Debug, Clone, Default)]
pub struct AutoCorrect {
    user: HashMap<String, String>,
}

impl AutoCorrect {
    pub fn builtin() -> Self {
        Self::default()
    }

    pub fn with_user_entries(mut self, user: &[(String, String)]) -> Self {
        for (k, v) in user {
            self.user.insert(k.clone(), v.clone());
        }
        self
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.user
            .get(key)
            .map(String::as_str)
            .or_else(|| builtin_map().get(key).copied())
    }

    pub fn len(&self) -> usize {
        builtin_map().len()
            + self
                .user
                .keys()
                .filter(|k| !builtin_map().contains_key(k.as_str()))
                .count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_loads() {
        let ac = AutoCorrect::builtin();
        assert!(ac.len() > 2000, "loaded {}", ac.len());
        assert_eq!(ac.get("#-o"), Some("#-o"));
    }

    #[test]
    fn user_entries_override() {
        let ac = AutoCorrect::builtin().with_user_entries(&[("amr".into(), "amar".into())]);
        assert_eq!(ac.get("amr"), Some("amar"));
    }
}
