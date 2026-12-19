//! Unicode -> Bijoy (ANSI, SutonnyMJ-compatible) converter.
//! Port of `clsUnicodeToBijoy2000.pas` (`TUnicodeToBijoy2000.Convert`).
//!
//! Bijoy fonts put their glyphs on Windows-1252 code points. Like the
//! original (which sent UTF-16 text), the result holds the *Unicode*
//! characters of those code points, e.g. `\u{2020}` (†) for the e-kar at the
//! start of a word; applications using a Bijoy font show them as Bangla.
//!
//! The steps run in the same order as the original and each one is a direct
//! translation, including its quirks (for example a lone e-kar with nothing
//! before it is dropped).

/// Convert Unicode Bangla text to Bijoy 2000 ANSI encoding.
pub fn unicode_to_bijoy(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let s = denormalize(text);
    let s = rearrange_kars(&s);
    let s = rearrange_reph(s);
    let s = replace_kars_vowels(s);
    let s = convert_rfola_zfola_hasanta(s);
    let s = replace_full_forms(s);
    let s = first_half_forms(s);
    let s = second_half_forms(s);
    let s = consonants(s);
    final_touch(s)
}

// ---- Bangla characters (BanglaChars.pas) -----------------------------------

const B_K: char = '\u{995}';
const B_KH: char = '\u{996}';
const B_G: char = '\u{997}';
const B_GH: char = '\u{998}';
const B_NGA: char = '\u{999}';
const B_C: char = '\u{99A}';
const B_CH: char = '\u{99B}';
const B_J: char = '\u{99C}';
const B_JH: char = '\u{99D}';
const B_NYA: char = '\u{99E}';
const B_TT: char = '\u{99F}';
const B_TTH: char = '\u{9A0}';
const B_DD: char = '\u{9A1}';
const B_DDH: char = '\u{9A2}';
const B_NN: char = '\u{9A3}';
const B_T: char = '\u{9A4}';
const B_TH: char = '\u{9A5}';
const B_D: char = '\u{9A6}';
const B_DH: char = '\u{9A7}';
const B_N: char = '\u{9A8}';
const B_P: char = '\u{9AA}';
const B_PH: char = '\u{9AB}';
const B_B: char = '\u{9AC}';
const B_BH: char = '\u{9AD}';
const B_M: char = '\u{9AE}';
const B_Z: char = '\u{9AF}';
const B_R: char = '\u{9B0}';
const B_L: char = '\u{9B2}';
const B_SH: char = '\u{9B6}';
const B_SS: char = '\u{9B7}';
const B_S: char = '\u{9B8}';
const B_H: char = '\u{9B9}';
const B_RR: char = '\u{9DC}';
const B_RRH: char = '\u{9DD}';
const B_Y: char = '\u{9DF}';
const B_NUKTA: char = '\u{9BC}';
const B_AAKAR: char = '\u{9BE}';
const B_IKAR: char = '\u{9BF}';
const B_IIKAR: char = '\u{9C0}';
const B_UKAR: char = '\u{9C1}';
const B_UUKAR: char = '\u{9C2}';
const B_RRIKAR: char = '\u{9C3}';
const B_EKAR: char = '\u{9C7}';
const B_OIKAR: char = '\u{9C8}';
const B_OKAR: char = '\u{9CB}';
const B_OUKAR: char = '\u{9CC}';
const B_HASANTA: char = '\u{9CD}';
const B_LENGTH_MARK: char = '\u{9D7}';
const ZWJ: char = '\u{200D}';
const ZWNJ: char = '\u{200C}';

// ---- Bijoy 2000 font map (constants of clsUnicodeToBijoy2000.pas) ---------

// Vowels and kars.
const A_AA: &str = "Av";
const A_IKAR: char = 'w';
const A_IIKAR: char = 'x';
const A_UKAR2: char = 'y';
const A_UKAR1: char = 'z';
const A_UKAR3: char = '\u{2013}';
const A_UKAR4: char = '\u{201C}';
const A_UUKAR2: char = '~';
const A_UUKAR1: char = '\u{201A}';
const A_UUKAR3: char = '\u{192}';
const A_RRIKAR1: char = '\u{201E}';
const A_RRIKAR2: char = '\u{2026}';
const A_EKAR1: char = '\u{2020}';
const A_EKAR2: char = '\u{2021}';
const A_OIKAR1: char = '\u{2C6}';
const A_OIKAR2: char = '\u{2030}';
const A_OUKAR: char = '\u{160}';
// Symbols.
const A_HASANTA: char = '&';
const A_START_DOUBLE_QUOTE: char = '\u{D2}';
const A_END_DOUBLE_QUOTE: char = '\u{D3}';
// Consonants.
const A_N: char = 'b';
const A_M: char = 'g';
// Full forms used by the rules below.
const A_G_UKAR: char = '\u{B8}';
const A_K_R: char = '\u{B5}';
const A_K_SS: char = '\u{B6}';
const A_BH_R: char = '\u{E5}';
const A_SH_UKAR: char = '\u{EF}';
const A_H_UKAR: char = '\u{FB}';
const A_H_RRIKAR: char = '\u{FC}';
const A_T_R: char = '\u{CE}';
// First half forms.
const A_REPH: char = '\u{A9}';
const A_M_1H: char = '\u{A4}';
const A_SS_1H: char = '\u{AE}';
const A_S_1H_1: char = '\u{AF}';
const A_N_1H_1: char = '\u{161}';
const A_D_1H_1: char = '\u{2DC}';
const A_C_1H: char = '\u{201D}';
const A_NGA_1H: char = '\u{2022}';
const A_N_1H_2: char = '\u{203A}';
const A_D_1H_2: char = '\u{2122}';
// Second half forms.
const A_B_2H_1: char = '^';
const A_B_2H_2: char = '\u{A1}';
const A_BH_2H: char = '\u{A2}';
const A_BH_R_2H: char = '\u{A3}';
const A_M_2H_1: char = '\u{A5}';
const A_B_2H_3: char = '\u{A6}';
const A_M_2H_2: char = '\u{A7}';
const A_ZFOLA: char = '\u{A8}';
const A_RFOLA_1: char = '\u{AA}';
const A_RFOLA_2: char = '\u{AB}';
const A_L_2H_1: char = '\u{AC}';
const A_T_R_2H: char = '\u{BF}';
const A_RFOLA_3: char = '\u{D6}';
const A_NN_2H_1: char = '\u{E8}';
const A_K_R_2H: char = '\u{152}';
const A_NN_2H_2: char = '\u{153}';
const A_B_2H_4: char = '\u{178}';
const A_T_2H: char = '\u{2014}';
const A_T_UKAR_2H: char = '\u{2018}';
const A_TH_2H: char = '\u{2019}';
const A_K_2H: char = '\u{2039}';
const A_L_2H_3: char = '\u{2212}';

/// `ReplaceFullForms`: digits, signs and conjuncts with their own glyph, in
/// the original order (longer conjuncts first where they overlap).
#[rustfmt::skip]
const FULL_FORMS: &[(&str, char)] = &[
    // Numbers.
    ("\u{9E6}", '0'), ("\u{9E7}", '1'), ("\u{9E8}", '2'), ("\u{9E9}", '3'), ("\u{9EA}", '4'),
    ("\u{9EB}", '5'), ("\u{9EC}", '6'), ("\u{9ED}", '7'), ("\u{9EE}", '8'), ("\u{9EF}", '9'),
    // Symbols: taka, dari, double dari.
    ("\u{9F3}", '$'), ("\u{964}", '|'), ("\u{965}", '\\'),
    // Khanda ta, anushar, bisharga, chandra.
    ("\u{9CE}", 'r'), ("\u{982}", 's'), ("\u{983}", 't'), ("\u{981}", 'u'),
    // Conjuncts.
    ("\u{995}\u{9CD}\u{995}", '\u{B0}'),                   // ক্ক
    ("\u{995}\u{9CD}\u{99F}", '\u{B1}'),                   // ক্ট
    ("\u{995}\u{9CD}\u{9B7}\u{9CD}\u{9AE}", '\u{B2}'),     // ক্ষ্ম
    ("\u{995}\u{9CD}\u{9A4}", '\u{B3}'),                   // ক্ত
    ("\u{995}\u{9CD}\u{9AE}", '\u{B4}'),                   // ক্ম
    ("\u{995}\u{9CD}\u{9B7}", A_K_SS),                     // ক্ষ
    ("\u{995}\u{9CD}\u{9B8}", '\u{B7}'),                   // ক্স
    ("\u{997}\u{9CD}\u{997}", '\u{B9}'),                   // গ্গ
    ("\u{997}\u{9CD}\u{9A6}", '\u{BA}'),                   // গ্দ
    ("\u{997}\u{9CD}\u{9A7}", '\u{BB}'),                   // গ্ধ
    ("\u{999}\u{9CD}\u{995}", '\u{BC}'),                   // ঙ্ক
    ("\u{999}\u{9CD}\u{997}", '\u{BD}'),                   // ঙ্গ
    ("\u{99C}\u{9CD}\u{99C}", '\u{BE}'),                   // জ্জ
    ("\u{99C}\u{9CD}\u{99D}", '\u{C0}'),                   // জ্ঝ
    ("\u{99C}\u{9CD}\u{99E}", '\u{C1}'),                   // জ্ঞ
    ("\u{99E}\u{9CD}\u{99A}", '\u{C2}'),                   // ঞ্চ
    ("\u{99E}\u{9CD}\u{99B}", '\u{C3}'),                   // ঞ্ছ
    ("\u{99E}\u{9CD}\u{99C}", '\u{C4}'),                   // ঞ্জ
    ("\u{99E}\u{9CD}\u{99D}", '\u{C5}'),                   // ঞ্ঝ
    ("\u{99F}\u{9CD}\u{99F}", '\u{C6}'),                   // ট্ট
    ("\u{9A1}\u{9CD}\u{9A1}", '\u{C7}'),                   // ড্ড
    ("\u{9A3}\u{9CD}\u{99F}", '\u{C8}'),                   // ণ্ট
    ("\u{9A3}\u{9CD}\u{9A0}", '\u{C9}'),                   // ণ্ঠ
    ("\u{9A3}\u{9CD}\u{9A1}", '\u{CA}'),                   // ণ্ড
    ("\u{9A4}\u{9CD}\u{9A4}", '\u{CB}'),                   // ত্ত
    ("\u{9A4}\u{9CD}\u{9A5}", '\u{CC}'),                   // ত্থ
    ("\u{9A4}\u{9CD}\u{9AE}", '\u{CD}'),                   // ত্ম
    ("\u{9A6}\u{9CD}\u{9A6}", '\u{CF}'),                   // দ্দ
    ("\u{9A6}\u{9CD}\u{9A7}", '\u{D7}'),                   // দ্ধ
    ("\u{9A6}\u{9CD}\u{9AC}", '\u{D8}'),                   // দ্ব
    ("\u{9A6}\u{9CD}\u{9AE}", '\u{D9}'),                   // দ্ম
    ("\u{9A8}\u{9CD}\u{9A0}", '\u{DA}'),                   // ন্ঠ
    ("\u{9A8}\u{9CD}\u{9A1}", '\u{DB}'),                   // ন্ড
    ("\u{9A8}\u{9CD}\u{9A7}", '\u{DC}'),                   // ন্ধ
    ("\u{9A8}\u{9CD}\u{9B8}", '\u{DD}'),                   // ন্স
    ("\u{9AA}\u{9CD}\u{99F}", '\u{DE}'),                   // প্ট
    ("\u{9AA}\u{9CD}\u{9A4}", '\u{DF}'),                   // প্ত
    ("\u{9AA}\u{9CD}\u{9AA}", '\u{E0}'),                   // প্প
    ("\u{9AA}\u{9CD}\u{9B8}", '\u{E1}'),                   // প্স
    ("\u{9AC}\u{9CD}\u{99C}", '\u{E2}'),                   // ব্জ
    ("\u{9AC}\u{9CD}\u{9A6}", '\u{E3}'),                   // ব্দ
    ("\u{9AC}\u{9CD}\u{9A7}", '\u{E4}'),                   // ব্ধ
    ("\u{9AE}\u{9CD}\u{9A8}", '\u{E6}'),                   // ম্ন
    ("\u{9AE}\u{9CD}\u{9AB}", '\u{E7}'),                   // ম্ফ
    ("\u{9B2}\u{9CD}\u{995}", '\u{E9}'),                   // ল্ক
    ("\u{9B2}\u{9CD}\u{997}", '\u{EA}'),                   // ল্গ
    ("\u{9B2}\u{9CD}\u{99F}", '\u{EB}'),                   // ল্ট
    ("\u{9B2}\u{9CD}\u{9A1}", '\u{EC}'),                   // ল্ড
    ("\u{9B2}\u{9CD}\u{9AA}", '\u{ED}'),                   // ল্প
    ("\u{9B2}\u{9CD}\u{9AB}", '\u{EE}'),                   // ল্ফ
    ("\u{9B6}\u{9CD}\u{99A}", '\u{F0}'),                   // শ্চ
    ("\u{9B6}\u{9CD}\u{99B}", '\u{F1}'),                   // শ্ছ
    ("\u{9B7}\u{9CD}\u{9A3}", '\u{F2}'),                   // ষ্ণ
    ("\u{9B7}\u{9CD}\u{99F}", '\u{F3}'),                   // ষ্ট
    ("\u{9B7}\u{9CD}\u{9A0}", '\u{F4}'),                   // ষ্ঠ
    ("\u{9B7}\u{9CD}\u{9AB}", '\u{F5}'),                   // ষ্ফ
    ("\u{9B8}\u{9CD}\u{996}", '\u{F6}'),                   // স্খ
    ("\u{9B8}\u{9CD}\u{99F}", '\u{F7}'),                   // স্ট
    ("\u{9B8}\u{9CD}\u{9A8}", '\u{F8}'),                   // স্ন
    ("\u{9B8}\u{9CD}\u{9AB}", '\u{F9}'),                   // স্ফ
    ("\u{9B9}\u{9CD}\u{9A8}", '\u{FD}'),                   // হ্ন
    ("\u{9B9}\u{9CD}\u{9AE}", '\u{FE}'),                   // হ্ম
    ("\u{9DC}\u{9CD}\u{997}", '\u{FF}'),                   // ড়্গ
];

/// `Consonants`: the remaining single consonants.
#[rustfmt::skip]
const CONSONANTS: [(char, char); 35] = [
    (B_K, 'K'), (B_KH, 'L'), (B_G, 'M'), (B_GH, 'N'), (B_NGA, 'O'), (B_C, 'P'), (B_CH, 'Q'),
    (B_J, 'R'), (B_JH, 'S'), (B_NYA, 'T'), (B_TT, 'U'), (B_TTH, 'V'), (B_DD, 'W'), (B_DDH, 'X'),
    (B_NN, 'Y'), (B_T, 'Z'), (B_TH, '_'), (B_D, '`'), (B_DH, 'a'), (B_N, 'b'), (B_P, 'c'),
    (B_PH, 'd'), (B_B, 'e'), (B_BH, 'f'), (B_M, 'g'), (B_Z, 'h'), (B_R, 'i'), (B_L, 'j'),
    (B_SH, 'k'), (B_SS, 'l'), (B_S, 'm'), (B_H, 'n'), (B_Y, 'q'), (B_RR, 'o'), (B_RRH, 'p'),
];

/// Independent vowels (`ReplaceKarsVowels`).
#[rustfmt::skip]
const VOWELS: [(char, &str); 11] = [
    ('\u{985}', "A"), ('\u{986}', A_AA), ('\u{987}', "B"), ('\u{988}', "C"), ('\u{989}', "D"),
    ('\u{98A}', "E"), ('\u{98B}', "F"), ('\u{98F}', "G"), ('\u{990}', "H"), ('\u{993}', "I"),
    ('\u{994}', "J"),
];

// ---- helpers mirroring the Delphi string functions -------------------------

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn string(v: &[char]) -> String {
    v.iter().collect()
}

/// `ReplaceStr` with single characters.
fn replace_char(s: String, from: char, to: &str) -> String {
    if s.contains(from) {
        s.replace(from, to)
    } else {
        s
    }
}

/// `ReplaceStr`.
fn replace_str(s: String, from: &str, to: &str) -> String {
    if s.contains(from) {
        s.replace(from, to)
    } else {
        s
    }
}

/// `MidStr(s, start, count)` (1-based; like Delphi's `Copy`, a start below 1
/// is treated as 1).
fn mid(v: &[char], start: isize, count: usize) -> &[char] {
    let begin = if start < 1 { 0 } else { (start - 1) as usize };
    if begin >= v.len() {
        return &[];
    }
    &v[begin..(begin + count).min(v.len())]
}

fn mid_is(v: &[char], start: isize, pat: &str) -> bool {
    let p = chars(pat);
    mid(v, start, p.len()) == p.as_slice()
}

/// `Pos`: 1-based index of the first `pat` in `v`.
fn pos(v: &[char], pat: &[char]) -> Option<isize> {
    v.windows(pat.len())
        .position(|w| w == pat)
        .map(|i| i as isize + 1)
}

/// `WideStuffString(v, start, len, sub)`: replace `len` characters at the
/// 1-based `start` with `sub`.
fn stuff(v: &mut Vec<char>, start: isize, len: usize, sub: char) {
    let begin = (start - 1).max(0) as usize;
    let end = (begin + len).min(v.len());
    v.splice(begin..end, [sub]);
}

fn is_consonant(c: char) -> bool {
    // `IsPureConsonent`
    crate::chars::is_pure_consonant(c)
}

fn is_joiner(c: char) -> bool {
    c == B_HASANTA || c == ZWJ || c == ZWNJ
}

/// `BaseLineRightCharacter`: consonants whose glyph ends with a vertical
/// stroke on the right.
fn baseline_right(c: char) -> bool {
    matches!(
        c,
        B_KH | B_G
            | B_GH
            | B_NN
            | B_TH
            | B_D
            | B_DH
            | B_N
            | B_P
            | B_B
            | B_M
            | B_Z
            | B_R
            | B_L
            | B_SH
            | B_SS
            | B_S
            | B_H
            | B_Y
    )
}

// ---- conversion steps -------------------------------------------------------

/// `DeNormalize`: consonant + nukta -> precomposed consonant.
fn denormalize(s: &str) -> String {
    s.replace("\u{9AF}\u{9BC}", "\u{9DF}")
        .replace(&format!("{B_DD}{B_NUKTA}"), "\u{9DC}")
        .replace(&format!("{B_DDH}{B_NUKTA}"), "\u{9DD}")
}

/// `ReArrangeKars`: split o-kar/ou-kar and move e-kar, i-kar and oi-kar in
/// front of their consonant (cluster).
fn rearrange_kars(s: &str) -> String {
    let s = s
        .replace(B_OKAR, &format!("{B_EKAR}{B_AAKAR}"))
        .replace(B_OUKAR, &format!("{B_EKAR}{B_LENGTH_MARK}"));
    let v = chars(&s);
    // Built back to front, like the original prepends to `wSTmp`.
    let mut rev: Vec<char> = Vec::with_capacity(v.len());
    let mut pending: Option<char> = None;
    for i in (0..v.len()).rev() {
        let c = v[i];
        if matches!(c, B_EKAR | B_IKAR | B_OIKAR) {
            pending = Some(c);
            continue;
        }
        let Some(kar) = pending else {
            rev.push(c);
            continue;
        };
        if i == 0 {
            // Beginning of the text.
            rev.extend([c, kar]);
            pending = None;
        } else if !is_consonant(c) && !is_joiner(c) {
            // Not part of the cluster: the kar goes right after it.
            rev.extend([kar, c]);
            pending = None;
        } else {
            if is_joiner(c) {
                rev.push(c);
            }
            if is_consonant(c) {
                if is_joiner(v[i - 1]) {
                    rev.push(c);
                } else {
                    rev.extend([c, kar]);
                    pending = None;
                }
            }
        }
    }
    rev.reverse();
    let s = string(&rev);
    let s = replace_char(s, '\u{201C}', &A_START_DOUBLE_QUOTE.to_string());
    replace_char(s, '\u{201D}', &A_END_DOUBLE_QUOTE.to_string())
}

/// `ReArrangeReph`: reph (র্ before a consonant) is written after the
/// consonant cluster in Bijoy.
fn rearrange_reph(s: String) -> String {
    let v = chars(&s);
    let n = v.len();
    if n < 3 {
        return s;
    }
    let mut out: Vec<char> = Vec::with_capacity(n);
    let mut pending = false;
    let mut i = 0;
    while i < n {
        let c = v[i];
        let movable = i + 2 < n
            && v[i] == B_R
            && v[i + 1] == B_HASANTA
            && v[i + 2] != ZWJ
            && v[i + 2] != ZWNJ;
        if movable {
            pending = true;
            i += 1;
        } else if !pending {
            out.push(c);
        } else if !is_consonant(c) && !is_joiner(c) {
            out.extend([A_REPH, c]);
            pending = false;
        } else if i + 1 >= n {
            out.extend([c, A_REPH]);
            pending = false;
        } else {
            if is_joiner(c) {
                out.push(c);
            }
            if is_consonant(c) {
                if is_joiner(v[i + 1]) {
                    out.push(c);
                } else {
                    out.extend([c, A_REPH]);
                    pending = false;
                }
            }
        }
        i += 1;
    }
    string(&out)
}

/// The `র` / `ল` clusters after which u-kar and uu-kar take their
/// "hanging" form (`A_UKar4` / `A_UUKar3`).
#[rustfmt::skip]
const RA_CLUSTERS_3: [&str; 12] = [
    "\u{9B6}\u{9CD}\u{9B0}", "\u{9A6}\u{9CD}\u{9B0}", "\u{997}\u{9CD}\u{9B0}", "\u{9A4}\u{9CD}\u{9B0}",
    "\u{99C}\u{9CD}\u{9B0}", "\u{9A5}\u{9CD}\u{9B0}", "\u{9A7}\u{9CD}\u{9B0}", "\u{9AA}\u{9CD}\u{9B0}",
    "\u{9AC}\u{9CD}\u{9B0}", "\u{9AD}\u{9CD}\u{9B0}", "\u{9AE}\u{9CD}\u{9B0}", "\u{9B8}\u{9CD}\u{9B0}",
];
#[rustfmt::skip]
const RA_CLUSTERS_5: [&str; 4] = [
    "\u{9A8}\u{9CD}\u{9A6}\u{9CD}\u{9B0}", "\u{9AE}\u{9CD}\u{9AA}\u{9CD}\u{9B0}",
    "\u{9B7}\u{9CD}\u{9AA}\u{9CD}\u{9B0}", "\u{9B8}\u{9CD}\u{9AA}\u{9CD}\u{9B0}",
];
#[rustfmt::skip]
const LA_CLUSTERS_3: [&str; 5] = [
    "\u{997}\u{9CD}\u{9B2}", "\u{9AA}\u{9CD}\u{9B2}", "\u{9AC}\u{9CD}\u{9B2}", "\u{9B6}\u{9CD}\u{9B2}",
    "\u{9B8}\u{9CD}\u{9B2}",
];
const LA_CLUSTER_5: &str = "\u{9B8}\u{9CD}\u{9AA}\u{9CD}\u{9B2}";

/// Shape of u-kar / uu-kar after a consonant whose glyph ends on the right.
/// Returns true for the "hanging" form.
fn hanging_u(v: &[char], i: isize, prev: char) -> Option<bool> {
    if prev == B_R {
        Some(
            RA_CLUSTERS_3.iter().any(|p| mid_is(v, i - 3, p))
                || RA_CLUSTERS_5.iter().any(|p| mid_is(v, i - 5, p))
                || mid(v, i - 2, 1) != [B_HASANTA],
        )
    } else if prev == B_L {
        Some(LA_CLUSTERS_3.iter().any(|p| mid_is(v, i - 3, p)) || mid_is(v, i - 5, LA_CLUSTER_5))
    } else {
        None
    }
}

/// Replace every `kar` found from the left with `pick(text, 1-based index)`.
fn replace_each(s: String, kar: char, mut pick: impl FnMut(&[char], isize) -> char) -> String {
    let mut v = chars(&s);
    while let Some(i) = pos(&v, &[kar]) {
        let r = pick(&v, i);
        v[(i - 1) as usize] = r;
    }
    string(&v)
}

/// Character before the 1-based index `i`, if any.
fn before(v: &[char], i: isize) -> Option<char> {
    if i >= 2 {
        Some(v[(i - 2) as usize])
    } else {
        None
    }
}

/// `ReplaceKarsVowels`.
fn replace_kars_vowels(s: String) -> String {
    let word_start =
        |v: &[char], i: isize| matches!(before(v, i), None | Some(' ' | '\r' | '\n' | '\t'));
    let s = replace_each(
        s,
        B_EKAR,
        |v, i| if word_start(v, i) { A_EKAR1 } else { A_EKAR2 },
    );
    let s = replace_each(s, B_OIKAR, |v, i| {
        if word_start(v, i) { A_OIKAR1 } else { A_OIKAR2 }
    });

    // U-kar.
    let s = replace_str(s, &format!("{B_G}{B_UKAR}"), &A_G_UKAR.to_string());
    let s = replace_str(s, &format!("{B_SH}{B_UKAR}"), &A_SH_UKAR.to_string());
    let s = replace_str(s, &format!("{B_H}{B_UKAR}"), &A_H_UKAR.to_string());
    let s = replace_str(
        s,
        &format!("{B_HASANTA}{B_T}{B_UKAR}"),
        &format!("{B_HASANTA}{A_T_UKAR_2H}"),
    );
    let s = replace_each(s, B_UKAR, |v, i| {
        let Some(prev) = before(v, i) else {
            return A_UKAR1;
        };
        if baseline_right(prev) {
            let mut r = match hanging_u(v, i, prev) {
                Some(true) => A_UKAR4,
                _ => A_UKAR2,
            };
            if mid_is(v, i - 3, "\u{9B7}\u{9CD}\u{9A3}") {
                r = A_UKAR1;
            }
            r
        } else if prev == B_RR || prev == B_RRH {
            A_UKAR3
        } else {
            A_UKAR1
        }
    });

    // Uu-kar.
    let s = replace_each(s, B_UUKAR, |v, i| {
        let Some(prev) = before(v, i) else {
            return A_UUKAR1;
        };
        if baseline_right(prev) {
            match hanging_u(v, i, prev) {
                Some(true) => A_UUKAR3,
                _ => A_UUKAR2,
            }
        } else {
            A_UUKAR1
        }
    });

    // Rri-kar.
    let s = replace_str(s, &format!("{B_H}{B_RRIKAR}"), &A_H_RRIKAR.to_string());
    let s = replace_each(s, B_RRIKAR, |v, i| match before(v, i) {
        Some(prev) if baseline_right(prev) => A_RRIKAR1,
        _ => A_RRIKAR2,
    });

    // The other kars.
    let s = replace_char(s, B_AAKAR, "v");
    let s = replace_char(s, B_IKAR, &A_IKAR.to_string());
    let s = replace_char(s, B_IIKAR, &A_IIKAR.to_string());
    let mut s = replace_char(s, B_LENGTH_MARK, &A_OUKAR.to_string());

    for (vowel, bijoy) in VOWELS {
        s = replace_char(s, vowel, bijoy);
    }
    s
}

/// `ConvertRFola_ZFola_Hasanta`.
fn convert_rfola_zfola_hasanta(s: String) -> String {
    let s = replace_str(s, &format!("{B_HASANTA}{B_Z}"), &A_ZFOLA.to_string());
    let s = replace_str(s, &format!("{B_HASANTA}{ZWNJ}"), &A_HASANTA.to_string());
    let mut v = chars(&s);
    while let Some(i) = pos(&v, &[B_HASANTA, B_R]) {
        let prev = mid(&v, i - 1, 1).first().copied();
        let hasanta_before = mid(&v, i - 2, 1) == [B_HASANTA];
        match prev {
            Some(B_P | B_G) => stuff(&mut v, i, 2, A_RFOLA_3),
            Some(B_BH) => stuff(
                &mut v,
                i - 1,
                3,
                if hasanta_before { A_BH_R_2H } else { A_BH_R },
            ),
            Some(B_K) => stuff(
                &mut v,
                i - 1,
                3,
                if hasanta_before { A_K_R_2H } else { A_K_R },
            ),
            Some(B_T) => {
                if !hasanta_before {
                    stuff(&mut v, i - 1, 3, A_T_R);
                } else if matches!(mid(&v, i - 3, 1), [B_K | B_T]) {
                    stuff(&mut v, i, 2, A_RFOLA_2);
                } else {
                    stuff(&mut v, i - 1, 3, A_T_R_2H);
                }
            }
            Some(B_PH) => stuff(&mut v, i, 2, A_RFOLA_2),
            _ => stuff(&mut v, i, 2, A_RFOLA_1),
        }
    }
    string(&v)
}

/// `ReplaceFullForms`.
fn replace_full_forms(mut s: String) -> String {
    for &(from, to) in FULL_FORMS {
        s = replace_str(s, from, &to.to_string());
    }
    s
}

/// `FirstHalfForms`: the left part of some conjuncts.
fn first_half_forms(s: String) -> String {
    let s = replace_str(
        s,
        &format!("{B_M}{B_HASANTA}"),
        &format!("{A_M_1H}{B_HASANTA}"),
    );
    let s = replace_str(
        s,
        &format!("{B_SS}{B_HASANTA}"),
        &format!("{A_SS_1H}{B_HASANTA}"),
    );
    let s = replace_str(
        s,
        &format!("{B_C}{B_HASANTA}"),
        &format!("{A_C_1H}{B_HASANTA}"),
    );
    let s = replace_str(
        s,
        &format!("{B_NGA}{B_HASANTA}"),
        &format!("{A_NGA_1H}{B_HASANTA}"),
    );
    let s = replace_str(
        s,
        &format!("{B_S}{B_HASANTA}"),
        &format!("{A_S_1H_1}{B_HASANTA}"),
    );

    let mut v = chars(&s);
    while let Some(i) = pos(&v, &[B_D, B_HASANTA]) {
        v[(i - 1) as usize] = if mid(&v, i + 2, 1) == [B_G] {
            A_D_1H_1
        } else {
            A_D_1H_2
        };
    }
    while let Some(i) = pos(&v, &[B_N, B_HASANTA]) {
        v[(i - 1) as usize] = match mid(&v, i + 2, 1) {
            [B_T | B_TH | B_L | B_B | A_T_R_2H | A_T_UKAR_2H] => A_N_1H_1,
            [B_M | B_N] => A_N,
            _ => A_N_1H_2,
        };
    }
    string(&v)
}

/// `SecondHalfForms`: the right part (phala) of some conjuncts.
fn second_half_forms(s: String) -> String {
    let s = replace_str(s, &format!("{B_HASANTA}{B_BH}"), &A_BH_2H.to_string());
    let s = replace_str(s, &format!("{B_HASANTA}{B_T}"), &A_T_2H.to_string());
    let s = replace_str(s, &format!("{B_HASANTA}{B_TH}"), &A_TH_2H.to_string());
    let s = replace_str(s, &format!("{B_HASANTA}{B_K}"), &A_K_2H.to_string());

    let mut v = chars(&s);
    // Ba-phala.
    while let Some(i) = pos(&v, &[B_HASANTA, B_B]) {
        let sub = match mid(&v, i - 1, 1) {
            [B_S | B_SS | B_M | B_N | B_D | A_M_1H | A_SS_1H | A_S_1H_1 | A_N_1H_1 | A_D_1H_2] => {
                A_B_2H_1
            }
            [B_DH | B_B | B_H] => A_B_2H_4,
            [B_SH | B_G | B_P] => A_B_2H_3,
            _ => A_B_2H_2,
        };
        stuff(&mut v, i, 2, sub);
    }
    // Ma-phala.
    while let Some(i) = pos(&v, &[B_HASANTA, B_M]) {
        let sub = match mid(&v, i - 1, 1) {
            [A_M_1H | A_SS_1H | A_C_1H | A_S_1H_1 | A_D_1H_2 | A_N_1H_1 | A_N_1H_2] => A_M_2H_2,
            [A_NGA_1H] => A_M,
            _ => A_M_2H_1,
        };
        stuff(&mut v, i, 2, sub);
    }
    // La-phala.
    while let Some(i) = pos(&v, &[B_HASANTA, B_L]) {
        let sub = match mid(&v, i - 1, 1) {
            [c] if baseline_right(*c) => A_L_2H_3,
            _ => A_L_2H_1,
        };
        stuff(&mut v, i, 2, sub);
    }
    let s = string(&v);
    let s = replace_str(s, &format!("{B_HASANTA}{B_NN}"), &A_NN_2H_1.to_string());
    replace_str(s, &format!("{B_HASANTA}{B_N}"), &A_NN_2H_2.to_string())
}

/// `Consonants`.
fn consonants(mut s: String) -> String {
    for (bangla, bijoy) in CONSONANTS {
        s = replace_char(s, bangla, &bijoy.to_string());
    }
    s
}

/// `FinalTouch`: drop hasanta and joiners, then a few glyph fixes.
fn final_touch(s: String) -> String {
    let s: String = s.chars().filter(|&c| !is_joiner(c)).collect();
    // The Delphi source (Windows-1252) spells these with ANSI characters:
    // è = U+00E8, œ = U+0153, ¶ = U+00B6, ‚ = U+201A, … = U+2026, „ = U+201E.
    let s = replace_str(s, "n\u{E8}", "n\u{153}");
    let s = replace_str(s, "K\u{153}", "K\u{E8}");
    let s = replace_str(s, "\u{B6}y", "\u{B6}z");
    let s = replace_str(s, "Rz", "Ry");
    let s = replace_str(s, "R\u{201A}", "R~");
    replace_str(s, "R\u{2026}", "R\u{201E}")
}

#[cfg(test)]
mod tests {
    use super::unicode_to_bijoy as b;

    #[test]
    fn simple_words() {
        assert_eq!(b(""), "");
        assert_eq!(b("আমি"), "Avwg");
        assert_eq!(b("বাংলা"), "evsjv");
        assert_eq!(b("আমার সোনার বাংলা"), "Avgvi †mvbvi evsjv");
        assert_eq!(b("আমি।"), "Avwg|");
        assert_eq!(b("৳৫০"), "$50");
    }

    #[test]
    fn e_kar_forms() {
        // At the start of a word: A_EKar1 (U+2020), inside: A_EKar2 (U+2021).
        assert_eq!(b("কেমন"), "\u{2020}Kgb");
        assert_eq!(b("আদেশ"), "Av\u{2021}`k");
        // O-kar / ou-kar are split around the consonant.
        assert_eq!(b("বোন"), "\u{2020}evb");
        assert_eq!(b("কৌশল"), "\u{2020}K\u{160}kj");
        // Pre-base kars move in front of the whole cluster.
        assert_eq!(b("শ্রেণি"), "\u{2020}k\u{AA}wY");
        assert_eq!(b("ক্রিয়া"), "w\u{B5}qv");
    }

    #[test]
    fn reph() {
        assert_eq!(b("কর্ম"), "Kg\u{A9}");
        assert_eq!(b("অর্থ"), "A_\u{A9}");
        assert_eq!(b("বর্ষা"), "el\u{A9}v");
        assert_eq!(b("কার্তিক"), "KvwZ\u{A9}K");
        // র + ZWJ + ্য is ra + ya-phala, not reph.
        assert_eq!(b("র\u{200D}্যাব"), "i\u{A8}ve");
    }

    #[test]
    fn u_kar_and_rri_kar_forms() {
        assert_eq!(b("শুভ"), "\u{EF}f");
        assert_eq!(b("গুরু"), "\u{B8}i\u{201C}");
        assert_eq!(b("বন্ধু"), "e\u{DC}y");
        assert_eq!(b("বিষ্ণু"), "we\u{F2}z");
        assert_eq!(b("জুতা"), "RyZv");
        assert_eq!(b("হৃদয়"), "\u{FC}`q");
        assert_eq!(b("কৃষক"), "K\u{2026}lK");
        assert_eq!(b("পৃথিবী"), "c\u{201E}w_ex");
    }

    #[test]
    fn conjuncts_and_phalas() {
        assert_eq!(b("ক্ষমা"), "\u{B6}gv");
        assert_eq!(b("বিদ্যুৎ"), "we`\u{A8}yr");
        assert_eq!(b("সম্ভব"), "m\u{A4}\u{A2}e");
        assert_eq!(b("স্বাধীনতা"), "\u{AF}^vaxbZv");
        assert_eq!(b("রাষ্ট্র"), "iv\u{F3}\u{AA}");
        assert_eq!(b("ক্ন"), "K\u{E8}");
        // Explicit hasanta (hasanta + ZWNJ).
        assert_eq!(b("ক্\u{200C}"), "K&");
    }

    #[test]
    fn quotes_and_nukta() {
        assert_eq!(b("\u{201C}কি\u{201D}"), "\u{D2}wK\u{D3}");
        // য + nukta is য়.
        assert_eq!(b("য\u{9BC}"), "q");
    }
}
