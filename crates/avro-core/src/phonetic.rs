//! Avro Phonetic: English letters -> Bangla text.
//!
//! A faithful port of `clsEnglishToBangla.pas` from the original Avro
//! Keyboard, so text typed with *Revived* is identical to what people have
//! typed with Avro for years. The conjunct tables in `phonetic_rules.inc.rs`
//! were generated from the original source.

use crate::autocorrect::AutoCorrect;
use crate::chars::*;

#[allow(clippy::all)]
mod rules {
    use crate::chars::*;
    include!("phonetic_rules.inc.rs");
}

/// Options that change how individual letters convert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParserOptions {
    /// Capital `J` types জ় (jo + nukta).
    pub jo_nukta: bool,
    /// `:` types bisharga (ঃ). When false, `:` is a colon and ``:` `` types ঃ.
    pub colon_is_bisharga: bool,
}

impl Default for ParserOptions {
    fn default() -> Self {
        Self {
            jo_nukta: false,
            colon_is_bisharga: true,
        }
    }
}

/// Normalise letter case the way Avro Phonetic expects: only letters whose
/// capital form means something different keep their case.
pub fn correct_case(input: &str, opts: ParserOptions) -> String {
    input
        .chars()
        .map(|c| match c {
            'o' | 'O' | 'i' | 'I' | 'u' | 'U' => c,
            'd' | 'D' | 'g' | 'G' | 'j' | 'n' | 'N' | 'r' | 'R' | 's' | 'S' | 't' | 'T' | 'y'
            | 'Y' | 'z' | 'Z' => c,
            'J' if opts.jo_nukta => c,
            _ => c.to_ascii_lowercase(),
        })
        .collect()
}

/// Split leading and trailing punctuation off a word, so `"ami,` looks up
/// `ami` in the autocorrect dictionary. (Parser variant of `CutText`.)
pub fn cut_text_for_parser(input: &str) -> (String, String, String) {
    let s: Vec<char> = input.chars().collect();
    let len = s.len();
    let at = |i: usize| s.get(i).copied();
    let mut p = 0;
    for i in 0..len {
        match s[i] {
            '~' | '!' | '@' | '#' | '%' | '&' | '*' | '(' | ')' | '-' | '_' | '=' | '+' | '['
            | ']' | '{' | '}' | '\'' | '"' | ';' | '<' | '>' | '/' | '?' | '|' | '\\' | '.' => {
                p = i + 1
            }
            ',' => {
                if at(i + 1) == Some(',') {
                    break;
                }
                p = i + 1;
            }
            ':' => {
                if at(i + 1) == Some('`') {
                    p = i + 1;
                } else {
                    break;
                }
            }
            '`' => {
                if i >= 1 && (s[i - 1] == '.' || s[i - 1] == ':') {
                    p = i + 1;
                } else {
                    break;
                }
            }
            _ => break,
        }
    }
    let r: Vec<char> = s.iter().rev().copied().collect();
    let rat = |i: usize| r.get(i).copied();
    let mut q = 0;
    for i in 0..(len - p) {
        match r[i] {
            '~' | '!' | '@' | '#' | '%' | '&' | '*' | '(' | ')' | '-' | '_' | '=' | '+' | '['
            | ']' | '{' | '}' | '\'' | '"' | ';' | '<' | '>' | '/' | '.' | '?' | '|' | '\\' => {
                q = i + 1
            }
            ',' => {
                if rat(i + 1) == Some(',') {
                    break;
                }
                q = i + 1;
            }
            '`' => {
                if rat(i + 1) == Some(':') || rat(i + 1) == Some('.') {
                    q = i + 1;
                } else {
                    break;
                }
            }
            ':' => {
                if i >= 1 && r[i - 1] == '`' {
                    q = i + 1;
                } else {
                    break;
                }
            }
            _ => break,
        }
    }
    let start: String = s[..p].iter().collect();
    let end: String = s[len - q..].iter().collect();
    let mid: String = s[p..len - q].iter().collect();
    (start, mid, end)
}

/// Convert `english` to Bangla.
///
/// When `autocorrect` is given, whole words (and words wrapped in
/// punctuation) are first replaced from the autocorrect dictionary.
pub fn convert(english: &str, autocorrect: Option<&AutoCorrect>, opts: ParserOptions) -> String {
    if english.is_empty() {
        return String::new();
    }
    if let Some(dict) = autocorrect {
        // "As is" entries (emoticons etc.) map to themselves.
        if dict.get(english) == Some(english) {
            return english.to_string();
        }
    }
    let eng = correct_case(english, opts);
    let Some(dict) = autocorrect else {
        return parse(&eng, opts);
    };
    if let Some(item) = dict.get(&eng) {
        return parse(item, opts);
    }
    let (start, mid, end) = cut_text_for_parser(&eng);
    if let Some(item) = dict.get(&mid) {
        let mut out = String::new();
        if !start.is_empty() {
            out.push_str(&parse(&start, opts));
        }
        if !mid.is_empty() {
            out.push_str(&parse(item, opts));
        }
        if !end.is_empty() {
            out.push_str(&parse(&end, opts));
        }
        return out;
    }
    parse(&eng, opts)
}

/// The letter-by-letter conversion (`MyConvert`), no autocorrect.
pub fn parse(text: &str, opts: ParserOptions) -> String {
    let mut p = Parser {
        t: text.chars().collect(),
        pos: 0,
        rs: String::new(),
        opts,
    };
    p.run();
    p.rs
}

struct Parser {
    t: Vec<char>,
    pos: usize,
    rs: String,
    opts: ParserOptions,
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

fn is_vowel(c: Option<char>) -> bool {
    matches!(
        c.map(|c| c.to_ascii_lowercase()),
        Some('a' | 'e' | 'i' | 'o' | 'u')
    )
}

fn is_number(c: Option<char>) -> bool {
    matches!(c, Some('0'..='9'))
}

impl Parser {
    fn at(&self, i: isize) -> Option<char> {
        if i < 0 {
            None
        } else {
            self.t.get(i as usize).copied()
        }
    }
    fn prev(&self) -> Option<char> {
        self.at(self.pos as isize - 1)
    }
    fn prev_ex(&self, n: usize) -> Option<char> {
        self.at(self.pos as isize - n as isize)
    }
    fn next(&self) -> Option<char> {
        self.at(self.pos as isize + 1)
    }
    /// Single character `skip + 1` positions after the current one.
    fn next_ex(&self, skip: usize) -> Option<char> {
        self.at((self.pos + skip + 1) as isize)
    }
    /// Start of a word: the previous character is not a letter or digit.
    fn beginning(&self) -> bool {
        !matches!(self.prev(), Some(c) if c.is_ascii_alphanumeric())
    }
    fn add(&mut self, s: &str) {
        self.rs.push_str(s);
        self.pos += 1;
    }
    fn add_ex(&mut self, s: &str, advance: usize) {
        self.rs.push_str(s);
        self.pos += advance;
    }
    fn add_parts(&mut self, parts: &[&str], advance: usize) {
        for p in parts {
            self.rs.push_str(p);
        }
        self.pos += advance;
    }
    fn starts_with(&self, pat: &str) -> bool {
        pat.chars()
            .enumerate()
            .all(|(k, c)| self.t.get(self.pos + k) == Some(&c))
    }
    fn cnv(&mut self, pat: &str, out: &[&str]) -> bool {
        if self.starts_with(pat) {
            self.add_parts(out, pat.chars().count());
            true
        } else {
            false
        }
    }
    fn table(&mut self, rules: &[(&str, &[&str])]) {
        for (pat, out) in rules {
            if self.cnv(pat, out) {
                return;
            }
        }
    }

    fn run(&mut self) {
        let len = self.t.len();
        while self.pos < len {
            let before = self.pos;
            let c = self.t[self.pos];
            self.step(c);
            if self.pos == before {
                // Never loop forever on an unexpected character.
                self.rs.push(c);
                self.pos += 1;
            }
        }
    }

    fn vowel_sign(&mut self, full: &str, kar: &str) {
        let next = self.next();
        if (!is_consonant(self.prev()) || self.beginning()) && next != Some('`') {
            self.add(full);
        } else if next == Some('`') {
            self.add_ex(kar, 2);
        } else {
            self.add(kar);
        }
    }

    /// `y`/`Z` after `r`: decide whether a ZWJ is needed so র্য renders as
    /// র‍্য (ra + jo-phola) instead of reph + jo.
    fn jophola(&mut self) {
        if self.prev() == Some('r') {
            let p2 = self.prev_ex(2);
            if is_consonant(p2) && !matches!(p2, Some('r' | 'y' | 'w' | 'x')) {
                // Previous character is r-phola, no ZWJ.
                self.add_parts(&[B_HASANTA, B_Z], 1);
            } else {
                self.add_parts(&[ZWJ, B_HASANTA, B_Z], 1);
            }
        } else {
            self.add_parts(&[B_HASANTA, B_Z], 1);
        }
    }

    fn step(&mut self, c: char) {
        match c {
            '0' => self.add(B_0),
            '1' => self.add(B_1),
            '2' => self.add(B_2),
            '3' => self.add(B_3),
            '4' => self.add(B_4),
            '5' => self.add(B_5),
            '6' => self.add(B_6),
            '7' => self.add(B_7),
            '8' => self.add(B_8),
            '9' => self.add(B_9),
            'o' => self.small_o(),
            'a' | 'A' => {
                let next = self.next();
                let prev = self.prev();
                if next == Some('Z') {
                    self.add_parts(&[B_A, B_HASANTA, B_Z, B_AAKAR], 2);
                } else if self.beginning() && next != Some('`') {
                    self.add(B_AA);
                } else if !is_consonant(prev) && prev != Some('a') && next != Some('`') {
                    self.add_parts(&[B_Y, B_AAKAR], 1);
                } else if next == Some('`') {
                    self.add_ex(B_AAKAR, 2);
                } else if prev == Some('a') && next != Some('`') {
                    self.add(B_AA);
                } else {
                    self.add(B_AAKAR);
                }
            }
            'i' => self.vowel_sign(B_I, B_IKAR),
            'I' => self.vowel_sign(B_II, B_IIKAR),
            'u' => self.vowel_sign(B_U, B_UKAR),
            'U' => self.vowel_sign(B_UU, B_UUKAR),
            'e' | 'E' => {
                let next = self.next();
                if (!is_consonant(self.prev()) || self.beginning()) && next != Some('`') {
                    if next == Some('e') {
                        self.add_ex(B_II, 2);
                    } else {
                        self.add(B_E);
                    }
                } else if next == Some('`') {
                    self.add_ex(B_EKAR, 2);
                } else if next == Some('e') {
                    self.add_ex(B_IIKAR, 2);
                } else {
                    self.add(B_EKAR);
                }
            }
            'O' => self.big_o(),
            'k' => self.table(rules::RULES_K),
            'G' | 'g' => self.table(rules::RULES_G),
            'N' | 'n' => self.table(rules::RULES_N),
            'c' => self.table(rules::RULES_C),
            'J' | 'j' => self.j(),
            'T' | 't' => self.table(rules::RULES_T),
            'D' | 'd' => self.table(rules::RULES_D),
            'p' | 'f' => self.table(rules::RULES_P),
            'b' | 'v' => self.table(rules::RULES_B),
            'm' => self.table(rules::RULES_M),
            'z' => self.add(B_Z),
            'Z' => self.jophola(),
            'R' | 'r' => self.r(),
            'l' => self.table(rules::RULES_L),
            'S' | 's' => self.table(rules::RULES_S),
            'h' => self.table(rules::RULES_H),
            'y' => {
                if !is_consonant(self.prev()) && !self.beginning() {
                    self.add(B_Y);
                } else if self.beginning() {
                    self.add_parts(&[B_I, B_Y], 1);
                } else {
                    self.jophola();
                }
            }
            'Y' => self.add(B_Y),
            'w' => {
                if self.beginning() && is_vowel(self.next()) {
                    self.add_parts(&[B_O, B_Y], 1);
                } else if is_consonant(self.prev()) {
                    self.add_parts(&[B_HASANTA, B_B], 1);
                } else {
                    self.add(B_O);
                }
            }
            'q' => self.add(B_K),
            'x' => {
                if self.beginning() {
                    self.add_parts(&[B_E, B_K, B_HASANTA, B_S], 1);
                } else {
                    self.add_parts(&[B_K, B_HASANTA, B_S], 1);
                }
            }
            '.' => self.dot(),
            ':' => {
                let next_is_tick = self.next() == Some('`');
                if self.opts.colon_is_bisharga {
                    if !next_is_tick {
                        self.add(B_BISHARGA)
                    } else {
                        self.add_ex(":", 2)
                    }
                } else if next_is_tick {
                    self.add_ex(B_BISHARGA, 2)
                } else {
                    self.add(":")
                }
            }
            '^' => {
                if self.next() != Some('`') {
                    self.add(B_CHANDRA)
                } else {
                    self.add_ex("^", 2)
                }
            }
            ',' => {
                if self.next() == Some(',') {
                    self.add_parts(&[B_HASANTA, ZWNJ], 2);
                } else {
                    self.add(",");
                }
            }
            '$' => self.add(B_TAKA),
            '`' => self.pos += 1,
            other => {
                let mut b = [0u8; 4];
                self.add(other.encode_utf8(&mut b));
            }
        }
    }

    fn dot(&mut self) {
        if self.cnv("...", &["..."]) || self.cnv(".`", &["."]) || self.cnv("..", &[B_DARI, B_DARI])
        {
            return;
        }
        if is_number(self.next()) {
            self.cnv(".", &["."]);
        } else {
            self.cnv(".", &[B_DARI]);
        }
    }

    fn small_o(&mut self) {
        if (!is_consonant(self.prev()) || self.beginning()) && self.next() != Some('`') {
            if self.cnv("oo", &[B_U]) || self.cnv("oZ", &[B_A, B_HASANTA, B_Z]) {
                return;
            }
            if is_vowel(self.prev()) && self.prev() != Some('o') {
                if self.cnv("o", &[B_O]) {
                    return;
                }
            } else if self.cnv("o", &[B_A]) {
                return;
            }
        }
        if self.cnv("oo", &[B_UKAR]) || self.cnv("o`", &[""]) {
            return;
        }
        self.cnv("o", &[""]);
    }

    fn big_o(&mut self) {
        if self.cnv("OI`", &[B_OIKAR]) || self.cnv("OU`", &[B_OUKAR]) || self.cnv("O`", &[B_OKAR]) {
            return;
        }
        if !is_consonant(self.prev()) || self.beginning() {
            let _ = self.cnv("OI", &[B_OI]) || self.cnv("OU", &[B_OU]) || self.cnv("O", &[B_O]);
        } else {
            let _ = self.cnv("OI", &[B_OIKAR])
                || self.cnv("OU", &[B_OUKAR])
                || self.cnv("O", &[B_OKAR]);
        }
    }

    fn j(&mut self) {
        if self.cnv("jjh", &[B_J, B_HASANTA, B_JH])
            || self.cnv("jNG", &[B_J, B_HASANTA, B_NYA])
            || self.cnv("jh", &[B_JH])
            || self.cnv("jj", &[B_J, B_HASANTA, B_J])
            || self.cnv("j", &[B_J])
        {
            return;
        }
        if self.opts.jo_nukta {
            self.cnv("J", &[B_J, B_NUKTA]);
        } else {
            self.cnv("J", &[B_J]);
        }
    }

    fn r(&mut self) {
        if self.next_ex(2) == Some('`') && self.cnv("rri", &[B_RRIKAR]) {
            return;
        }
        let prev = self.prev();
        if !is_consonant(prev) || self.beginning() {
            if self.cnv("rri", &[B_RRI]) {
                return;
            }
        } else if self.cnv("rri", &[B_RRIKAR]) {
            return;
        }
        let n1 = self.next_ex(1);
        if !is_consonant(prev)
            && !is_vowel(n1)
            && n1 != Some('r')
            && n1.is_some()
            && self.cnv("rr", &[B_R, B_HASANTA])
        {
            return;
        }
        if self.cnv("Rg", &[B_RR, B_HASANTA, B_G]) || self.cnv("Rh", &[B_RRH]) {
            return;
        }
        if is_consonant(prev) && !matches!(prev, Some('r' | 'y' | 'w' | 'x' | 'Z')) {
            if self.cnv("r", &[B_HASANTA, B_R]) {
                return;
            }
        } else if self.cnv("r", &[B_R]) {
            return;
        }
        self.cnv("R", &[B_RR]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> String {
        convert(s, None, ParserOptions::default())
    }

    #[test]
    fn basic_words() {
        assert_eq!(p("ami"), "আমি");
        assert_eq!(p("tumi"), "তুমি");
        assert_eq!(p("bangla"), "বাংলা");
        assert_eq!(p("amar sonar bangla"), "আমার সনার বাংলা");
        assert_eq!(p("amar sOnar bangla"), "আমার সোনার বাংলা");
        assert_eq!(p("ami bhalo achi"), "আমি ভাল আছি");
        assert_eq!(p("bhalO"), "ভালো");
    }

    #[test]
    fn conjuncts() {
        assert_eq!(p("kSh"), "ক্ষ");
        assert_eq!(p("bidZut"), "বিদ্যুত");
        assert_eq!(p("rZab"), "র‍্যাব");
        assert_eq!(p("krriShok"), "কৃষক");
        assert_eq!(p("Ot``"), "ওৎ");
        assert_eq!(p("sht"), "শ্ত");
    }

    #[test]
    fn reph_and_phola() {
        assert_eq!(p("korte"), "করতে");
        assert_eq!(p("korrmo"), "কর্ম");
        assert_eq!(p("prem"), "প্রেম");
        assert_eq!(p("ar"), "আর");
    }

    #[test]
    fn punctuation_and_numbers() {
        assert_eq!(p("ami."), "আমি।");
        assert_eq!(p("1.5"), "১.৫");
        assert_eq!(p("$"), "৳");
        assert_eq!(p("ha:"), "হাঃ");
        let o = ParserOptions {
            colon_is_bisharga: false,
            ..Default::default()
        };
        assert_eq!(convert("ha:", None, o), "হা:");
        assert_eq!(convert("ha:`", None, o), "হাঃ");
    }

    #[test]
    fn autocorrect_applies() {
        let ac = AutoCorrect::builtin().with_user_entries(&[("amr".into(), "amar".into())]);
        assert_eq!(convert("amr", Some(&ac), ParserOptions::default()), "আমার");
        assert_eq!(
            convert("\"amr\"", Some(&ac), ParserOptions::default()),
            "\"আমার\""
        );
    }

    #[test]
    fn cut_text() {
        assert_eq!(
            cut_text_for_parser("\"ami,"),
            ("\"".into(), "ami".into(), ",".into())
        );
        assert_eq!(
            cut_text_for_parser("..."),
            ("...".into(), "".into(), "".into())
        );
    }
}
