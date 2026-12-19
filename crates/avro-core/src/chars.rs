//! Bangla Unicode characters used across the engine.
//!
//! Names follow the original Avro Keyboard source (`BanglaChars.pas`) so the
//! ported rules can be compared line by line with the Delphi implementation.

#![allow(dead_code)]

pub const B_VOCALIC_L: &str = "\u{98C}";
pub const B_VOCALIC_LL: &str = "\u{9E1}";
pub const B_VOCALIC_RR: &str = "\u{9E0}";
pub const B_VOCALIC_RR_KAR: &str = "\u{9C4}";
pub const B_VOCALIC_L_KAR: &str = "\u{9E2}";
pub const B_VOCALIC_LL_KAR: &str = "\u{9E3}";
pub const B_NUKTA: &str = "\u{9BC}";
pub const B_AVAGRAHA: &str = "\u{9BD}";
pub const B_LENGTH_MARK: &str = "\u{9D7}";
pub const B_RUPEE_MARK: &str = "\u{9F2}";
pub const B_CURRENCY_NUMERATOR1: &str = "\u{9F4}";
pub const B_CURRENCY_NUMERATOR2: &str = "\u{9F5}";
pub const B_CURRENCY_NUMERATOR3: &str = "\u{9F6}";
pub const B_CURRENCY_NUMERATOR4: &str = "\u{9F7}";
pub const B_CURRENCY_NUMERATOR1_LESS: &str = "\u{9F8}";
pub const B_CURRENCY_DENOMINATOR16: &str = "\u{9F9}";
pub const B_CURRENCY_ESSHAR: &str = "\u{9FA}";

pub const B_0: &str = "\u{9E6}";
pub const B_1: &str = "\u{9E7}";
pub const B_2: &str = "\u{9E8}";
pub const B_3: &str = "\u{9E9}";
pub const B_4: &str = "\u{9EA}";
pub const B_5: &str = "\u{9EB}";
pub const B_6: &str = "\u{9EC}";
pub const B_7: &str = "\u{9ED}";
pub const B_8: &str = "\u{9EE}";
pub const B_9: &str = "\u{9EF}";

pub const B_A: &str = "\u{985}";
pub const B_AA: &str = "\u{986}";
pub const B_AAKAR: &str = "\u{9BE}";
pub const B_I: &str = "\u{987}";
pub const B_II: &str = "\u{988}";
pub const B_IIKAR: &str = "\u{9C0}";
pub const B_IKAR: &str = "\u{9BF}";
pub const B_U: &str = "\u{989}";
pub const B_UKAR: &str = "\u{9C1}";
pub const B_UU: &str = "\u{98A}";
pub const B_UUKAR: &str = "\u{9C2}";
pub const B_RRI: &str = "\u{98B}";
pub const B_RRIKAR: &str = "\u{9C3}";
pub const B_E: &str = "\u{98F}";
pub const B_EKAR: &str = "\u{9C7}";
pub const B_O: &str = "\u{993}";
pub const B_OI: &str = "\u{990}";
pub const B_OIKAR: &str = "\u{9C8}";
pub const B_OKAR: &str = "\u{9CB}";
pub const B_OU: &str = "\u{994}";
pub const B_OUKAR: &str = "\u{9CC}";

pub const B_ANUSHAR: &str = "\u{982}";
pub const B_B: &str = "\u{9AC}";
pub const B_BH: &str = "\u{9AD}";
pub const B_BISHARGA: &str = "\u{983}";
pub const B_C: &str = "\u{99A}";
pub const B_CH: &str = "\u{99B}";
pub const B_CHANDRA: &str = "\u{981}";
pub const B_D: &str = "\u{9A6}";
pub const B_DD: &str = "\u{9A1}";
pub const B_DDH: &str = "\u{9A2}";
pub const B_DH: &str = "\u{9A7}";
pub const B_G: &str = "\u{997}";
pub const B_GH: &str = "\u{998}";
pub const B_H: &str = "\u{9B9}";
pub const B_J: &str = "\u{99C}";
pub const B_JH: &str = "\u{99D}";
pub const B_K: &str = "\u{995}";
pub const B_KH: &str = "\u{996}";
pub const B_L: &str = "\u{9B2}";
pub const B_M: &str = "\u{9AE}";
pub const B_N: &str = "\u{9A8}";
pub const B_NGA: &str = "\u{999}";
pub const B_NN: &str = "\u{9A3}";
pub const B_NYA: &str = "\u{99E}";
pub const B_P: &str = "\u{9AA}";
pub const B_PH: &str = "\u{9AB}";
pub const B_R: &str = "\u{9B0}";
pub const B_RR: &str = "\u{9DC}";
pub const B_RRH: &str = "\u{9DD}";
pub const B_S: &str = "\u{9B8}";
pub const B_SH: &str = "\u{9B6}";
pub const B_SS: &str = "\u{9B7}";
pub const B_T: &str = "\u{9A4}";
pub const B_TH: &str = "\u{9A5}";
pub const B_TT: &str = "\u{99F}";
pub const B_TTH: &str = "\u{9A0}";
pub const B_Y: &str = "\u{9DF}";
pub const B_Z: &str = "\u{9AF}";
pub const B_KHANDATTA: &str = "\u{9CE}";

pub const B_DARI: &str = "\u{964}";
pub const B_HASANTA: &str = "\u{9CD}";
pub const B_TAKA: &str = "\u{9F3}";
pub const ZWJ: &str = "\u{200D}";
pub const ZWNJ: &str = "\u{200C}";

/// Independent vowels and vowel signs (kars).
pub fn is_vowel(c: char) -> bool {
    matches!(
        c,
        '\u{985}'..='\u{98C}'
            | '\u{98F}'
            | '\u{990}'
            | '\u{993}'
            | '\u{994}'
            | '\u{9E0}'
            | '\u{9E1}'
            | '\u{9BE}'..='\u{9C4}'
            | '\u{9C7}'
            | '\u{9C8}'
            | '\u{9CB}'
            | '\u{9CC}'
            | '\u{9E2}'
            | '\u{9E3}'
    )
}

/// Vowel signs (kars), exactly as the original `IsKar` (note: o-kar is not
/// included there, and we keep that behaviour for compatibility).
pub fn is_kar(c: char) -> bool {
    matches!(
        c,
        '\u{9BE}'..='\u{9C4}' | '\u{9C7}' | '\u{9C8}' | '\u{9CC}' | '\u{9E2}' | '\u{9E3}'
    )
}

/// Consonants (including khanda ta and the nukta forms).
pub fn is_pure_consonant(c: char) -> bool {
    matches!(
        c,
        '\u{995}'
            ..='\u{9B9}' | '\u{9CE}' | '\u{9DC}' | '\u{9DD}' | '\u{9DF}' | '\u{9F0}' | '\u{9F1}'
    )
}

/// True when `s` ends with a Bangla vowel or kar.
pub fn ends_with_vowel(s: &str) -> bool {
    s.chars().last().is_some_and(is_vowel)
}

/// True when `s` starts with a kar.
pub fn starts_with_kar(s: &str) -> bool {
    s.chars().next().is_some_and(is_kar)
}

/// Any character in the Bengali Unicode block.
pub fn is_bangla(c: char) -> bool {
    ('\u{980}'..='\u{9FF}').contains(&c)
}
