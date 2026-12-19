//! All-caps abbreviations (`BBC` -> বিবিসি). Port of `clsAbbreviation.pas`.

use crate::chars::*;

/// Convert an all-uppercase English abbreviation to its Bangla spelling.
/// Returns `None` when `english` is empty or not all uppercase.
pub fn convert(english: &str) -> Option<String> {
    let t = english.trim();
    if t.is_empty() || t.to_uppercase() != t {
        return None;
    }
    let mut out = String::new();
    for c in t.chars() {
        let rep: &[&str] = match c {
            'A' => &[B_E],
            'B' => &[B_B, B_IKAR],
            'C' => &[B_S, B_IKAR],
            'D' => &[B_DD, B_IKAR],
            'E' => &[B_I],
            'F' => &[B_E, B_PH],
            'G' => &[B_J, B_IKAR],
            'H' => &[B_E, B_I, B_C],
            'I' => &[B_AA, B_I],
            'J' => &[B_J, B_EKAR],
            'K' => &[B_K, B_EKAR],
            'L' => &[B_E, B_L],
            'M' => &[B_E, B_M],
            'N' => &[B_E, B_N],
            'O' => &[B_O],
            'P' => &[B_P, B_IKAR],
            'Q' => &[B_K, B_IKAR, B_U],
            'R' => &[B_AA, B_R],
            'S' => &[B_E, B_S],
            'T' => &[B_TT, B_IKAR],
            'U' => &[B_I, B_U],
            'V' => &[B_BH, B_IKAR],
            'W' => &[B_DD, B_B, B_HASANTA, B_L, B_IKAR, B_U],
            'X' => &[B_E, B_K, B_HASANTA, B_S],
            'Y' => &[B_O, B_Y, B_AAKAR, B_I],
            'Z' => &[B_J, B_EKAR, B_DD],
            '0' => &[B_0],
            '1' => &[B_1],
            '2' => &[B_2],
            '3' => &[B_3],
            '4' => &[B_4],
            '5' => &[B_5],
            '6' => &[B_6],
            '7' => &[B_7],
            '8' => &[B_8],
            '9' => &[B_9],
            _ => {
                out.push(c);
                continue;
            }
        };
        for r in rep {
            out.push_str(r);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn bbc() {
        assert_eq!(super::convert("BBC").as_deref(), Some("বিবিসি"));
        assert_eq!(super::convert("Bbc"), None);
    }
}
