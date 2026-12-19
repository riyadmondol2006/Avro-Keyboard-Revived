//! Layout data: which text each key types. Port of the data side of
//! `KeyboardLayoutLoader.pas` (`LoadLayout`, `GetCharForKey`).

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use serde::Deserialize;

use super::xml;
use crate::keys::{KeyCode, KeyInput};

/// Shift/AltGr level of a key mapping (`_Normal`, `_Shift`, `_AltGr`,
/// `_ShiftAltGr` in `.avrolayout` files).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyLevel {
    Normal,
    Shift,
    AltGr,
    ShiftAltGr,
}

impl KeyLevel {
    pub fn new(shift: bool, altgr: bool) -> Self {
        match (shift, altgr) {
            (false, false) => KeyLevel::Normal,
            (true, false) => KeyLevel::Shift,
            (false, true) => KeyLevel::AltGr,
            (true, true) => KeyLevel::ShiftAltGr,
        }
    }

    fn from_suffix(s: &str) -> Option<Self> {
        Some(match s {
            "Normal" => KeyLevel::Normal,
            "Shift" => KeyLevel::Shift,
            "AltGr" => KeyLevel::AltGr,
            "ShiftAltGr" => KeyLevel::ShiftAltGr,
            _ => return None,
        })
    }
}

/// `Key_<name>_<level>` names used by `.avrolayout` files.
#[rustfmt::skip]
const KEY_NAMES: [(KeyCode, &str); 47] = {
    use KeyCode::*;
    [
        (A, "A"), (B, "B"), (C, "C"), (D, "D"), (E, "E"), (F, "F"), (G, "G"), (H, "H"),
        (I, "I"), (J, "J"), (K, "K"), (L, "L"), (M, "M"), (N, "N"), (O, "O"), (P, "P"),
        (Q, "Q"), (R, "R"), (S, "S"), (T, "T"), (U, "U"), (V, "V"), (W, "W"), (X, "X"),
        (Y, "Y"), (Z, "Z"),
        (Digit0, "0"), (Digit1, "1"), (Digit2, "2"), (Digit3, "3"), (Digit4, "4"),
        (Digit5, "5"), (Digit6, "6"), (Digit7, "7"), (Digit8, "8"), (Digit9, "9"),
        // Windows VK_OEM_1 ... VK_OEM_7 on a US keyboard.
        (Semicolon, "OEM1"), (Slash, "OEM2"), (Grave, "OEM3"), (BracketLeft, "OEM4"),
        (Backslash, "OEM5"), (BracketRight, "OEM6"), (Quote, "OEM7"),
        (Comma, "COMMA"), (Minus, "MINUS"), (Period, "PERIOD"), (Equal, "PLUS"),
    ]
};

/// Numeric keypad names (no `Key_` prefix and no levels).
#[rustfmt::skip]
const NUMPAD_NAMES: [(KeyCode, &str); 15] = {
    use KeyCode::*;
    [
        (Numpad0, "Num0"), (Numpad1, "Num1"), (Numpad2, "Num2"), (Numpad3, "Num3"),
        (Numpad4, "Num4"), (Numpad5, "Num5"), (Numpad6, "Num6"), (Numpad7, "Num7"),
        (Numpad8, "Num8"), (Numpad9, "Num9"),
        (NumpadAdd, "NumAdd"), (NumpadDecimal, "NumDecimal"), (NumpadDivide, "NumDivide"),
        (NumpadMultiply, "NumMultiply"), (NumpadSubtract, "NumSubtract"),
    ]
};

/// How `GetCharForKey` picks the level of a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyClass {
    /// Letters, digits and `, - . =`: Shift XOR Caps Lock ("logical shift").
    Main,
    /// `VK_OEM_1..7` (`; / ` [ \ ] '`): only the Shift key counts ("true
    /// shift"), Caps Lock is ignored.
    Oem,
    /// Numeric keypad: typed only without any modifier.
    Numpad,
}

fn key_class(code: KeyCode) -> Option<KeyClass> {
    use KeyCode::*;
    Some(match code {
        Semicolon | Slash | Grave | BracketLeft | Backslash | BracketRight | Quote => KeyClass::Oem,
        // NOTE: the Delphi source *intends* digits to use the true shift too
        // ("Process OEM and Number Keys"), but it compares the name after
        // the `Key_` prefix was added (`KC_Key = '1'` is never true), so
        // digits -- and COMMA/MINUS/PERIOD/PLUS, which never contain "OEM" --
        // fall through to the alpha-key branch and honour Caps Lock. We keep
        // that observable behaviour.
        A | B | C | D | E | F | G | H | I | J | K | L | M | N | O | P | Q | R | S | T | U | V
        | W | X | Y | Z | Digit0 | Digit1 | Digit2 | Digit3 | Digit4 | Digit5 | Digit6 | Digit7
        | Digit8 | Digit9 | Comma | Minus | Period | Equal => KeyClass::Main,
        Numpad0 | Numpad1 | Numpad2 | Numpad3 | Numpad4 | Numpad5 | Numpad6 | Numpad7 | Numpad8
        | Numpad9 | NumpadAdd | NumpadDecimal | NumpadDivide | NumpadMultiply | NumpadSubtract => {
            KeyClass::Numpad
        }
        _ => return None,
    })
}

/// A fixed keyboard layout: which Bangla text each key types.
#[derive(Debug, Clone, Default)]
pub struct FixedLayout {
    /// Stable identifier, e.g. `probhat`, `national-jatiya`.
    pub id: String,
    /// Display name, e.g. `Probhat`.
    pub name: String,
    /// Layout version as written by its author.
    pub version: String,
    pub developer: String,
    pub comment: String,
    keys: HashMap<(KeyCode, KeyLevel), String>,
}

/// On-disk format of `data/layouts/*.json` (see `tools/extract_layouts.py`).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LayoutJson {
    id: String,
    name: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    developer: String,
    #[serde(default)]
    comment: String,
    keys: HashMap<String, String>,
}

impl FixedLayout {
    /// Parse an `.avrolayout` XML file (Avro Keyboard 5 format).
    pub fn parse_avrolayout(id: &str, xml: &str) -> Result<FixedLayout, String> {
        let root = xml::parse(xml)?;
        let version = root
            .child("AvroKeyboardVersion")
            .map(|e| e.value())
            .unwrap_or_default();
        if version.trim() != "5" {
            // The original converts older formats with TSkinLayoutConverter
            // first; those files are not supported here.
            return Err(format!(
                "not an Avro Keyboard 5 layout (AvroKeyboardVersion {:?})",
                version.trim()
            ));
        }
        let meta = |tag: &str| {
            root.child(tag)
                .map(|e| xml::decode_entities(&e.value()).trim().to_string())
                .unwrap_or_default()
        };
        let mut layout = FixedLayout {
            id: id.to_string(),
            name: meta("LayoutName"),
            version: meta("LayoutVersion"),
            developer: meta("DeveloperName"),
            comment: meta("DeveloperComment"),
            keys: HashMap::new(),
        };
        let key_data = root.child("KeyData").ok_or("no <KeyData> element")?;
        for item in &key_data.children {
            // LoadLayout: CDATA text, then TNetEncoding.HTML.Decode. Unknown
            // names are kept by the original but never looked up.
            let value = xml::decode_entities(&item.value());
            layout.insert_named(&item.name, value);
        }
        if layout.name.is_empty() {
            layout.name = id.to_string();
        }
        Ok(layout)
    }

    /// Parse the compact JSON form produced by `tools/extract_layouts.py`.
    pub fn from_json(json: &str) -> Result<FixedLayout, String> {
        let data: LayoutJson = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let mut layout = FixedLayout {
            id: data.id,
            name: data.name,
            version: data.version,
            developer: data.developer,
            comment: data.comment,
            keys: HashMap::new(),
        };
        for (name, value) in data.keys {
            if !layout.insert_named(&name, value) {
                return Err(format!("unknown key name `{name}`"));
            }
        }
        Ok(layout)
    }

    /// Store a mapping given its `.avrolayout` name (`Key_A_Shift`, `Num0`).
    /// Returns false for names this program does not know.
    fn insert_named(&mut self, name: &str, value: String) -> bool {
        let slot = if let Some(rest) = name.strip_prefix("Key_") {
            let Some((key, level)) = rest.rsplit_once('_') else {
                return false;
            };
            let code = KEY_NAMES.iter().find(|(_, n)| *n == key).map(|(c, _)| *c);
            match (code, KeyLevel::from_suffix(level)) {
                (Some(c), Some(l)) => (c, l),
                _ => return false,
            }
        } else {
            match NUMPAD_NAMES.iter().find(|(_, n)| *n == name) {
                Some((c, _)) => (*c, KeyLevel::Normal),
                None => return false,
            }
        };
        if value.is_empty() {
            self.keys.remove(&slot);
        } else {
            self.keys.insert(slot, value);
        }
        true
    }

    /// Text typed by `code` at the given shift/AltGr level. Numeric keypad
    /// keys only have a normal level.
    pub fn text_for(&self, code: KeyCode, shift: bool, altgr: bool) -> Option<&str> {
        if key_class(code)? == KeyClass::Numpad && (shift || altgr) {
            return None;
        }
        self.keys
            .get(&(code, KeyLevel::new(shift, altgr)))
            .map(String::as_str)
    }

    /// The text a key press types, deciding the level exactly like the
    /// original `GetCharForKey`: letters, digits and `, - . =` use Shift XOR
    /// Caps Lock, the other punctuation keys only Shift, and the numeric
    /// keypad types only without Shift, Caps Lock or AltGr (and only when
    /// `numpad_bangla` is on). `None` means the key has no mapping.
    pub fn char_for_key(&self, key: &KeyInput, numpad_bangla: bool) -> Option<&str> {
        let m = key.mods;
        let logical_shift = m.shift != m.caps_lock;
        let level = match key_class(key.code)? {
            KeyClass::Numpad => {
                if !numpad_bangla || logical_shift || m.shift || m.altgr {
                    return None;
                }
                KeyLevel::Normal
            }
            KeyClass::Oem => KeyLevel::new(m.shift, m.altgr),
            KeyClass::Main => KeyLevel::new(logical_shift, m.altgr),
        };
        self.keys.get(&(key.code, level)).map(String::as_str)
    }

    /// All mappings of the layout (e.g. for an on-screen layout viewer).
    pub fn mappings(&self) -> impl Iterator<Item = (KeyCode, KeyLevel, &str)> {
        self.keys
            .iter()
            .map(|(&(code, level), text)| (code, level, text.as_str()))
    }
}

/// Built-in layout data, in the order the original lists them (file names,
/// alphabetical). Generated by `tools/extract_layouts.py`.
const BUILTIN_JSON: [&str; 5] = [
    include_str!("../../data/layouts/avro-easy.json"),
    include_str!("../../data/layouts/bornona.json"),
    include_str!("../../data/layouts/munir-optima.json"),
    include_str!("../../data/layouts/national-jatiya.json"),
    include_str!("../../data/layouts/probhat.json"),
];

/// All layouts shipped with the program.
pub fn builtin_layouts() -> Vec<Arc<FixedLayout>> {
    static LAYOUTS: OnceLock<Vec<Arc<FixedLayout>>> = OnceLock::new();
    LAYOUTS
        .get_or_init(|| {
            BUILTIN_JSON
                .iter()
                .map(|json| match FixedLayout::from_json(json) {
                    Ok(l) => Arc::new(l),
                    Err(e) => panic!("built-in layout data is broken: {e}"),
                })
                .collect()
        })
        .clone()
}

/// Find a built-in layout by id.
pub fn builtin_layout(id: &str) -> Option<Arc<FixedLayout>> {
    builtin_layouts().into_iter().find(|l| l.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Modifiers;

    fn probhat() -> Arc<FixedLayout> {
        builtin_layout("probhat").unwrap()
    }

    fn input(code: KeyCode, shift: bool, caps_lock: bool, altgr: bool) -> KeyInput {
        KeyInput::new(
            code,
            Modifiers {
                shift,
                caps_lock,
                altgr,
                ..Default::default()
            },
        )
    }

    #[test]
    fn builtin_layouts_load() {
        let ids: Vec<String> = builtin_layouts().iter().map(|l| l.id.clone()).collect();
        assert_eq!(
            ids,
            [
                "avro-easy",
                "bornona",
                "munir-optima",
                "national-jatiya",
                "probhat"
            ]
        );
        let n = builtin_layout("national-jatiya").unwrap();
        assert_eq!(n.name, "National (Jatiya)");
        assert_eq!(n.developer, "Bangladesh Computer Council (BCC)");
        let b = builtin_layout("bornona").unwrap();
        assert!(
            b.comment
                .starts_with("The original layout was designed by 'The Safeworks'")
        );
        assert!(builtin_layout("nope").is_none());
    }

    #[test]
    fn text_for_levels() {
        let p = probhat();
        assert_eq!(p.text_for(KeyCode::K, false, false), Some("ক"));
        assert_eq!(p.text_for(KeyCode::K, true, false), Some("খ"));
        assert_eq!(p.text_for(KeyCode::A, false, true), Some("ঌ"));
        assert_eq!(p.text_for(KeyCode::A, true, true), Some("ৠ"));
        assert_eq!(p.text_for(KeyCode::Grave, false, false), Some("\u{200D}"));
        // Empty in the layout file.
        assert_eq!(p.text_for(KeyCode::Digit5, false, true), None);
        assert_eq!(p.text_for(KeyCode::Numpad1, false, false), Some("১"));
        assert_eq!(p.text_for(KeyCode::Numpad1, true, false), None);
        assert_eq!(p.text_for(KeyCode::Space, false, false), None);
        // Entities in CDATA are decoded (National: Shift+7 is `&amp;`).
        let n = builtin_layout("national-jatiya").unwrap();
        assert_eq!(n.text_for(KeyCode::Digit7, true, false), Some("&"));
        assert_eq!(n.text_for(KeyCode::Quote, false, false), Some("'"));
    }

    #[test]
    fn caps_lock_follows_get_char_for_key() {
        let p = probhat();
        // Letters: Shift XOR Caps Lock.
        assert_eq!(
            p.char_for_key(&input(KeyCode::K, false, true, false), true),
            Some("খ")
        );
        assert_eq!(
            p.char_for_key(&input(KeyCode::K, true, true, false), true),
            Some("ক")
        );
        // OEM keys: Caps Lock is ignored.
        assert_eq!(
            p.char_for_key(&input(KeyCode::Slash, false, true, false), true),
            Some("্")
        );
        assert_eq!(
            p.char_for_key(&input(KeyCode::Slash, true, true, false), true),
            Some("?")
        );
        // Digits and , - . = honour Caps Lock (see key_class).
        assert_eq!(
            p.char_for_key(&input(KeyCode::Digit1, false, true, false), true),
            Some("!")
        );
        assert_eq!(
            p.char_for_key(&input(KeyCode::Period, false, true, false), true),
            Some("ঁ")
        );
        // AltGr levels.
        assert_eq!(
            p.char_for_key(&input(KeyCode::Period, false, false, true), true),
            Some("\u{9BC}")
        );
        assert_eq!(
            p.char_for_key(&input(KeyCode::Digit4, true, false, true), true),
            Some("৲")
        );
        // Numeric keypad: no modifier at all (Caps Lock counts), and only
        // with the Bangla numpad option.
        assert_eq!(
            p.char_for_key(&input(KeyCode::Numpad5, false, false, false), true),
            Some("৫")
        );
        assert_eq!(
            p.char_for_key(&input(KeyCode::Numpad5, false, true, false), true),
            None
        );
        assert_eq!(
            p.char_for_key(&input(KeyCode::Numpad5, false, false, false), false),
            None
        );
        assert_eq!(
            p.char_for_key(&input(KeyCode::Backspace, false, false, false), true),
            None
        );
    }

    #[test]
    fn parses_avrolayout_files() {
        let xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Layout>\n\
            <AvroKeyboardVersion>5</AvroKeyboardVersion>\n\
            <LayoutName><![CDATA[My Layout]]></LayoutName>\n\
            <LayoutVersion><![CDATA[2]]></LayoutVersion>\n\
            <DeveloperName><![CDATA[Me ]]></DeveloperName>\n\
            <DeveloperComment><![CDATA[by &apos;me&apos;]]></DeveloperComment>\n\
            <ImageNormalShift>Qk0=</ImageNormalShift>\n\
            <KeyData>\n\
              <Key_K_Normal>\n  <![CDATA[ক]]>\n</Key_K_Normal>\n\
              <Key_K_Shift><![CDATA[]]></Key_K_Shift>\n\
              <Key_OEM7_Shift><![CDATA[&quot;]]></Key_OEM7_Shift>\n\
              <Key_Z_ShiftAltGr><![CDATA[্য]]></Key_Z_ShiftAltGr>\n\
              <Num0><![CDATA[০]]></Num0>\n\
              <Something_Else><![CDATA[x]]></Something_Else>\n\
            </KeyData>\n</Layout>\n";
        let l = FixedLayout::parse_avrolayout("mine", xml).unwrap();
        assert_eq!(l.id, "mine");
        assert_eq!(l.name, "My Layout");
        assert_eq!(l.version, "2");
        assert_eq!(l.developer, "Me");
        assert_eq!(l.comment, "by 'me'");
        assert_eq!(l.text_for(KeyCode::K, false, false), Some("ক"));
        assert_eq!(l.text_for(KeyCode::K, true, false), None);
        assert_eq!(l.text_for(KeyCode::Quote, true, false), Some("\""));
        assert_eq!(l.text_for(KeyCode::Z, true, true), Some("্য"));
        assert_eq!(l.text_for(KeyCode::Numpad0, false, false), Some("০"));
        assert_eq!(l.mappings().count(), 4);

        let old = xml.replace(">5<", ">4<");
        assert!(FixedLayout::parse_avrolayout("old", &old).is_err());
        assert!(FixedLayout::parse_avrolayout("bad", "<Layout>").is_err());
    }

    #[test]
    fn shipped_avrolayout_files_match_json() {
        // The .avrolayout sources live in the repository's assets folder.
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/keyboard-layouts");
        let files = [
            ("Avro Easy.avrolayout", "avro-easy"),
            ("Bornona.avrolayout", "bornona"),
            ("Munir_Optima__uni_.avrolayout", "munir-optima"),
            ("National (Jatiya).avrolayout", "national-jatiya"),
            ("Probhat.avrolayout", "probhat"),
        ];
        for (file, id) in files {
            let Ok(xml) = std::fs::read_to_string(format!("{dir}/{file}")) else {
                continue; // not available (e.g. packaged crate)
            };
            let parsed = FixedLayout::parse_avrolayout(id, &xml).unwrap();
            let builtin = builtin_layout(id).unwrap();
            assert_eq!(parsed.name, builtin.name, "{id}");
            assert_eq!(parsed.version, builtin.version, "{id}");
            assert_eq!(parsed.developer, builtin.developer, "{id}");
            assert_eq!(parsed.comment, builtin.comment, "{id}");
            assert_eq!(parsed.keys, builtin.keys, "{id}");
        }
    }
}
