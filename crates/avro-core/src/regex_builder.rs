//! Builds the regular expression used to find dictionary words that sound
//! like what the user typed. Port of `clsPhoneticRegExBuilder.pas` and
//! `Phonetic_RegExp_Constants.pas` (fast-search variant, as shipped).
//!
//! The rule tables in `regex_rules.inc.rs` were generated from the original
//! source.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::chars::*;

#[allow(clippy::all)]
mod rules {
    use crate::chars::*;
    include!("regex_rules.inc.rs");
}

fn constants() -> &'static HashMap<&'static str, String> {
    static C: OnceLock<HashMap<&'static str, String>> = OnceLock::new();
    C.get_or_init(rules::build_regex_constants)
}

fn is_consonant(c: Option<char>) -> bool {
    matches!(
        c.map(|c| c.to_ascii_lowercase()),
        Some(
            'b' | 'c'
                | 'd'
                | 'f'
                | 'g'
                | 'h'
                | 'j'
                | 'k'
                | 'l'
                | 'm'
                | 'n'
                | 'p'
                | 'q'
                | 'r'
                | 's'
                | 't'
                | 'v'
                | 'w'
                | 'x'
                | 'y'
                | 'z'
        )
    )
}

/// Characters that are removed from the input before building the regex.
const STRIPPED: &[char] = &[
    '\\', '|', '(', ')', '[', ']', '{', '}', '^', '$', '*', '+', '?', '.', '~', '!', '@', '#', '%',
    '&', '-', '_', '=', '\'', '"', ';', '<', '>', '/', ',', ':', '`',
];

/// Build the dictionary search pattern for `english` (without the `^`/`$`
/// anchors). Returns `None` for input the original refused to search
/// (empty, or starting with the same letter four times).
pub fn build(english: &str) -> Option<String> {
    if english.is_empty() {
        return None;
    }
    // Original: ^([a-zA-Z])\1\1\1.*$  -> skip.
    let first: Vec<char> = english.chars().take(4).collect();
    if first.len() == 4 && first[0].is_ascii_alphabetic() && first.iter().all(|&c| c == first[0]) {
        return None;
    }
    let text: Vec<char> = english
        .to_lowercase()
        .chars()
        .filter(|c| !STRIPPED.contains(c))
        .collect();
    let mut b = Builder {
        t: text,
        pos: 0,
        rs: String::new(),
        c: constants(),
    };
    b.run();
    Some(b.rs)
}

struct Builder<'a> {
    t: Vec<char>,
    pos: usize,
    rs: String,
    c: &'a HashMap<&'static str, String>,
}

impl Builder<'_> {
    fn at(&self, i: usize) -> Option<char> {
        self.t.get(i).copied()
    }

    /// NOTE: the original `PrevT` returns the *current* character at the
    /// first position (Delphi `MidStr(s, 0, 1)` clamps to index 1). We keep
    /// that quirk so suggestions match the original program.
    fn prev(&self) -> Option<char> {
        if self.pos == 0 {
            self.at(0)
        } else {
            self.at(self.pos - 1)
        }
    }

    fn next(&self) -> Option<char> {
        self.at(self.pos + 1)
    }

    fn beginning(&self) -> bool {
        !matches!(self.prev(), Some(c) if c.is_ascii_alphanumeric())
    }

    fn inject(&mut self, next_after_block: Option<char>, last_of_block: Option<char>) {
        if is_consonant(last_of_block) && is_consonant(next_after_block) {
            self.rs.push_str(&self.c["r_InjectHasanta"]);
        } else if next_after_block.is_some() {
            self.rs.push_str(&self.c["r_InjectFola"]);
            self.rs.push_str(&self.c["r_InjectChandraBisharga"]);
        } else {
            self.rs.push_str(&self.c["r_InjectChandraBisharga"]);
        }
    }

    /// `AddRs` from the original: append a fragment for one character.
    fn add_rs(&mut self, frag: &str) {
        let (prev, next) = (self.prev(), self.next());
        self.rs.push_str(frag);
        if is_consonant(prev) && is_consonant(next) {
            self.rs.push_str(&self.c["r_InjectHasanta"]);
        } else if next.is_some() {
            self.rs.push_str(&self.c["r_InjectFola"]);
            self.rs.push_str(&self.c["r_InjectChandraBisharga"]);
        } else {
            self.rs.push_str(&self.c["r_InjectChandraBisharga"]);
        }
        self.pos += 1;
    }

    fn cnv(&mut self, pat: &str, key: &str) -> bool {
        let n = pat.chars().count();
        if !pat
            .chars()
            .enumerate()
            .all(|(k, c)| self.at(self.pos + k) == Some(c))
        {
            return false;
        }
        let next_after = self.at(self.pos + n);
        let last_of_block = self.at(self.pos + n - 1);
        self.rs.push_str(&self.c[key]);
        self.inject(next_after, last_of_block);
        self.pos += n;
        true
    }

    fn table(&mut self, rules: &[(&str, &str)]) {
        for (pat, key) in rules {
            if self.cnv(pat, key) {
                return;
            }
        }
    }

    fn run(&mut self) {
        while self.pos < self.t.len() {
            let before = self.pos;
            let ch = self.t[self.pos];
            match ch {
                '0' => self.add_rs(&format!(
                    "(({B_0})|(0)|({B_SH}{B_UUKAR}{B_N}{B_HASANTA}{B_Z}))"
                )),
                '1' => self.add_rs(&format!("(({B_1})|(1)|({B_E}{B_K}))")),
                '2' => self.add_rs(&format!("(({B_2})|(2)|({B_D}{B_UKAR}{B_I}))")),
                '3' => self.add_rs(&format!("(({B_3})|(3)|({B_T}{B_IKAR}{B_N}))")),
                '4' => self.add_rs(&format!("(({B_4})|(4)|({B_C}{B_AAKAR}{B_R}))")),
                '5' => self.add_rs(&format!("(({B_5})|(5)|({B_P}{B_AAKAR}{B_CHANDRA}{B_C}))")),
                '6' => self.add_rs(&format!("((6)|({B_6})|({B_CH}{B_Y}))")),
                '7' => self.add_rs(&format!("(({B_7})|(7)|({B_S}{B_AAKAR}{B_T}))")),
                '8' => self.add_rs(&format!("(({B_8})|(8)|({B_AA}{B_TT}))")),
                '9' => self.add_rs(&format!("(({B_9})|(9)|({B_N}{B_Y}))")),
                'a' => self.table(rules::RX_A),
                'b' => self.table(rules::RX_B),
                'c' => self.table(rules::RX_C),
                'd' => self.table(rules::RX_D),
                'e' => self.table(rules::RX_E),
                'f' => self.table(rules::RX_F),
                'g' => self.table(rules::RX_G),
                'h' => self.table(rules::RX_H),
                'i' => self.table(rules::RX_I),
                'j' => self.table(rules::RX_J),
                'k' => self.table(rules::RX_K),
                'l' => self.table(rules::RX_L),
                'm' => self.table(rules::RX_M),
                'n' => self.table(rules::RX_N),
                'o' => {
                    let handled =
                        self.cnv("oo", "r_OO") || self.cnv("oi", "r_OI") || self.cnv("ou", "r_OU");
                    if !handled {
                        if self.beginning() {
                            self.cnv("o", "r_OFirst");
                        } else {
                            self.cnv("o", "r_O");
                        }
                    }
                }
                'p' => self.table(rules::RX_P),
                'q' => self.table(rules::RX_Q),
                'r' => self.table(rules::RX_R),
                's' => self.table(rules::RX_S),
                't' => self.table(rules::RX_T),
                'u' => self.table(rules::RX_U),
                'v' => self.table(rules::RX_V),
                'w' => self.table(rules::RX_W),
                'x' => self.table(rules::RX_X),
                'y' => self.table(rules::RX_Y),
                'z' => self.table(rules::RX_Z),
                other => {
                    let s = regex::escape(&other.to_string());
                    self.add_rs(&s);
                }
            }
            if self.pos == before {
                self.pos += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn builds_and_compiles() {
        for w in [
            "ami", "bangla", "kemon", "shikkha", "ngkSh", "o", "123", "chchh",
        ] {
            let p = super::build(w).expect("pattern");
            regex::RegexBuilder::new(&format!("^{p}$"))
                .size_limit(64 << 20)
                .build()
                .unwrap_or_else(|e| panic!("{w}: {e}"));
        }
        assert!(super::build("aaaa").is_none());
    }
}
