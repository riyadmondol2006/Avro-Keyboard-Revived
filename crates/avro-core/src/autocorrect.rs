//! Autocorrect dictionary: maps what people commonly type to the spelling
//! Avro Phonetic needs (e.g. `amr` -> `amar`). The built-in list comes from
//! the original `autodict.dct`; users can add their own entries, which are
//! kept in a separate file so upgrades never lose them.

use std::collections::HashMap;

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

/// Built-in entries merged with the user's own (user entries win).
#[derive(Debug, Clone, Default)]
pub struct AutoCorrect {
    map: HashMap<String, String>,
}

impl AutoCorrect {
    pub fn builtin() -> Self {
        let mut map = HashMap::new();
        for (k, v) in parse(BUILTIN) {
            map.insert(k, v);
        }
        Self { map }
    }

    pub fn with_user_entries(mut self, user: &[(String, String)]) -> Self {
        for (k, v) in user {
            self.map.insert(k.clone(), v.clone());
        }
        self
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.map.get(key).map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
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
