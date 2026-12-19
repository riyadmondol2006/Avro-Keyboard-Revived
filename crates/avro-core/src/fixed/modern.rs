//! Modern typing style: port of `TGenericLayoutModern.MyProcessVKeyDown`
//! (`clsGenericLayoutModern.pas`). Kars are typed after the consonant.

use super::{CHANDRA, FixedEngine, HASANTA, RA, REPH, Step, YA_PHALA, full_vowel};
use crate::chars::{self, ZWJ, ZWNJ};

/// `DeadKeyChars`: after these characters a kar forms the full vowel.
const DEAD_KEY_CHARS: &str = concat!(
    // Standard symbols (no `&`, exactly like the original).
    "`~!@#$%^+*-_=+\\|\"/;:,./?><()[]{}'",
    // English numbers and letters.
    "1234567890qwertyuiopasdfghjklzxcvbnmQWERTYUIOPASDFGHJKLZXCVBNM",
    // Bangla numbers.
    "\u{9E6}\u{9E7}\u{9E8}\u{9E9}\u{9EA}\u{9EB}\u{9EC}\u{9ED}\u{9EE}\u{9EF}",
    // Vowels and kars.
    "\u{985}\u{986}\u{9BE}\u{987}\u{988}\u{9C0}\u{9BF}\u{989}\u{9C1}\u{98A}\u{9C2}",
    "\u{98B}\u{9C3}\u{98F}\u{9C7}\u{993}\u{990}\u{9C8}\u{9CB}\u{994}\u{9CC}",
    // Unusual vowels and kars.
    "\u{98C}\u{9E1}\u{9E0}\u{9C4}\u{9E2}\u{9E3}",
    // Anushar, bisharga, khanda ta, dari, taka.
    "\u{982}\u{983}\u{9CE}\u{964}\u{9F3}",
    // Length mark, rupee mark, currency numerators/denominator.
    "\u{9D7}\u{9F2}\u{9F4}\u{9F5}\u{9F6}\u{9F7}\u{9F8}\u{9F9}",
);

/// `IsDeadKeyChar`: only the last character of the key's text counts.
fn is_dead_key_char(s: &str) -> bool {
    s.chars()
        .next_back()
        .is_some_and(|c| DEAD_KEY_CHARS.contains(c))
}

impl FixedEngine {
    /// `MyProcessVKeyDown` for a key whose layout text is `c` (empty when the
    /// key has no mapping).
    pub(super) fn modern_key(&mut self, c: &str) -> Step {
        if !self.options.automatic_vowel_forming {
            self.dead_key = false;
        }

        // Automatic vowel forming: a kar right after a vowel, a kar, a digit,
        // a sign or at the beginning of a word is the full vowel.
        if self.dead_key {
            if let Some(v) = full_vowel(c, false) {
                return Step::Emit(v.to_string());
            }
            self.dead_key = false;
        }

        // A kar after hasanta replaces the hasanta with the full vowel; a
        // second hasanta makes it explicit (ZWNJ). Note: the original does
        // this whether or not automatic vowel forming is enabled.
        if self.last_char() == HASANTA {
            if let Some(v) = full_vowel(c, false) {
                self.internal_backspace(1);
                self.dead_key = true;
                return Step::Emit(v.to_string());
            }
            if c == chars::B_HASANTA {
                self.dead_key = true;
                return Step::Emit(ZWNJ.to_string());
            }
        }

        if c == REPH {
            let reph = self.insert_reph(self.options.old_style_reph);
            return Step::Emit(reph);
        }
        if c.is_empty() {
            self.dead_key = false;
            return Step::Pass;
        }
        if c == YA_PHALA {
            // র + ্য is "র‍্য" (ra + ZWJ + ya-phala), not ra-reph + ya.
            return if self.last_char() == RA && self.lc(2) != HASANTA {
                Step::Emit(format!("{ZWJ}{YA_PHALA}"))
            } else {
                Step::Emit(YA_PHALA.to_string())
            };
        }
        if is_dead_key_char(c) {
            self.dead_key = true;
            if chars::starts_with_kar(c) {
                return Step::Emit(self.modern_insert_kar(c));
            }
        }
        Step::Emit(c.to_string())
    }

    /// `InsertKar`: with "automatically fix chandra position" a kar typed
    /// after chandrabindu goes before it.
    fn modern_insert_kar(&mut self, kar: &str) -> String {
        if self.options.fix_chandra_position && self.last_char() == CHANDRA {
            self.internal_backspace(1);
            format!("{kar}{CHANDRA}")
        } else {
            kar.to_string()
        }
    }
}
