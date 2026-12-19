//! macOS virtual key codes (`kVK_*` from HIToolbox `Events.h`) and
//! `NSEvent.modifierFlags` → [`avro_core::KeyInput`].
//!
//! `NSEvent.keyCode` identifies the *physical* key, independent of the
//! active keyboard layout, which is exactly what the engine wants (keys are
//! named after their US-QWERTY position).
//!
//! Pure Rust so it can be unit-tested on every OS.

use avro_core::keys::key_for_us_char;
use avro_core::{KeyCode, KeyInput, Modifiers};

// --- NSEventModifierFlags (device independent, high 16 bits) ---------------
pub const FLAG_CAPS_LOCK: usize = 1 << 16;
pub const FLAG_SHIFT: usize = 1 << 17;
pub const FLAG_CONTROL: usize = 1 << 18;
pub const FLAG_OPTION: usize = 1 << 19;
pub const FLAG_COMMAND: usize = 1 << 20;

// --- Device dependent bits (IOKit `NX_DEVICE*KEYMASK`, low 16 bits) --------
// AppKit passes them through in `modifierFlags`; they tell left and right
// modifier keys apart.
pub const NX_DEVICE_LALT: usize = 0x0000_0020;
pub const NX_DEVICE_RALT: usize = 0x0000_0040;

/// `kVK_ANSI_*` and friends.
#[allow(dead_code)]
pub mod vk {
    pub const A: u16 = 0x00;
    pub const S: u16 = 0x01;
    pub const D: u16 = 0x02;
    pub const F: u16 = 0x03;
    pub const H: u16 = 0x04;
    pub const G: u16 = 0x05;
    pub const Z: u16 = 0x06;
    pub const X: u16 = 0x07;
    pub const C: u16 = 0x08;
    pub const V: u16 = 0x09;
    pub const ISO_SECTION: u16 = 0x0A;
    pub const B: u16 = 0x0B;
    pub const Q: u16 = 0x0C;
    pub const W: u16 = 0x0D;
    pub const E: u16 = 0x0E;
    pub const R: u16 = 0x0F;
    pub const Y: u16 = 0x10;
    pub const T: u16 = 0x11;
    pub const DIGIT1: u16 = 0x12;
    pub const DIGIT2: u16 = 0x13;
    pub const DIGIT3: u16 = 0x14;
    pub const DIGIT4: u16 = 0x15;
    pub const DIGIT6: u16 = 0x16;
    pub const DIGIT5: u16 = 0x17;
    pub const EQUAL: u16 = 0x18;
    pub const DIGIT9: u16 = 0x19;
    pub const DIGIT7: u16 = 0x1A;
    pub const MINUS: u16 = 0x1B;
    pub const DIGIT8: u16 = 0x1C;
    pub const DIGIT0: u16 = 0x1D;
    pub const RIGHT_BRACKET: u16 = 0x1E;
    pub const O: u16 = 0x1F;
    pub const U: u16 = 0x20;
    pub const LEFT_BRACKET: u16 = 0x21;
    pub const I: u16 = 0x22;
    pub const P: u16 = 0x23;
    pub const RETURN: u16 = 0x24;
    pub const L: u16 = 0x25;
    pub const J: u16 = 0x26;
    pub const QUOTE: u16 = 0x27;
    pub const K: u16 = 0x28;
    pub const SEMICOLON: u16 = 0x29;
    pub const BACKSLASH: u16 = 0x2A;
    pub const COMMA: u16 = 0x2B;
    pub const SLASH: u16 = 0x2C;
    pub const N: u16 = 0x2D;
    pub const M: u16 = 0x2E;
    pub const PERIOD: u16 = 0x2F;
    pub const TAB: u16 = 0x30;
    pub const SPACE: u16 = 0x31;
    pub const GRAVE: u16 = 0x32;
    /// Backspace.
    pub const DELETE: u16 = 0x33;
    pub const ESCAPE: u16 = 0x35;
    pub const RIGHT_COMMAND: u16 = 0x36;
    pub const COMMAND: u16 = 0x37;
    pub const SHIFT: u16 = 0x38;
    pub const CAPS_LOCK: u16 = 0x39;
    pub const OPTION: u16 = 0x3A;
    pub const CONTROL: u16 = 0x3B;
    pub const RIGHT_SHIFT: u16 = 0x3C;
    pub const RIGHT_OPTION: u16 = 0x3D;
    pub const RIGHT_CONTROL: u16 = 0x3E;
    pub const FUNCTION: u16 = 0x3F;
    pub const F17: u16 = 0x40;
    pub const KEYPAD_DECIMAL: u16 = 0x41;
    pub const KEYPAD_MULTIPLY: u16 = 0x43;
    pub const KEYPAD_PLUS: u16 = 0x45;
    pub const KEYPAD_CLEAR: u16 = 0x47;
    pub const KEYPAD_DIVIDE: u16 = 0x4B;
    pub const KEYPAD_ENTER: u16 = 0x4C;
    pub const KEYPAD_MINUS: u16 = 0x4E;
    pub const F18: u16 = 0x4F;
    pub const F19: u16 = 0x50;
    pub const KEYPAD_EQUALS: u16 = 0x51;
    pub const KEYPAD0: u16 = 0x52;
    pub const KEYPAD1: u16 = 0x53;
    pub const KEYPAD2: u16 = 0x54;
    pub const KEYPAD3: u16 = 0x55;
    pub const KEYPAD4: u16 = 0x56;
    pub const KEYPAD5: u16 = 0x57;
    pub const KEYPAD6: u16 = 0x58;
    pub const KEYPAD7: u16 = 0x59;
    pub const F20: u16 = 0x5A;
    pub const KEYPAD8: u16 = 0x5B;
    pub const KEYPAD9: u16 = 0x5C;
    pub const F5: u16 = 0x60;
    pub const F6: u16 = 0x61;
    pub const F7: u16 = 0x62;
    pub const F3: u16 = 0x63;
    pub const F8: u16 = 0x64;
    pub const F9: u16 = 0x65;
    pub const F11: u16 = 0x67;
    pub const F13: u16 = 0x69;
    pub const F16: u16 = 0x6A;
    pub const F14: u16 = 0x6B;
    pub const F10: u16 = 0x6D;
    pub const F12: u16 = 0x6F;
    pub const F15: u16 = 0x71;
    /// Help (the Insert position on full-size Apple keyboards).
    pub const HELP: u16 = 0x72;
    pub const HOME: u16 = 0x73;
    pub const PAGE_UP: u16 = 0x74;
    /// Forward delete.
    pub const FORWARD_DELETE: u16 = 0x75;
    pub const F4: u16 = 0x76;
    pub const END: u16 = 0x77;
    pub const F2: u16 = 0x78;
    pub const PAGE_DOWN: u16 = 0x79;
    pub const F1: u16 = 0x7A;
    pub const LEFT_ARROW: u16 = 0x7B;
    pub const RIGHT_ARROW: u16 = 0x7C;
    pub const DOWN_ARROW: u16 = 0x7D;
    pub const UP_ARROW: u16 = 0x7E;

    /// F1 … F20 in order.
    pub const FUNCTION_KEYS: [u16; 20] = [
        F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18, F19, F20,
    ];
}

/// Physical key for a macOS virtual key code.
pub fn key_code(vk_code: u16) -> KeyCode {
    use KeyCode as K;
    match vk_code {
        vk::A => K::A,
        vk::B => K::B,
        vk::C => K::C,
        vk::D => K::D,
        vk::E => K::E,
        vk::F => K::F,
        vk::G => K::G,
        vk::H => K::H,
        vk::I => K::I,
        vk::J => K::J,
        vk::K => K::K,
        vk::L => K::L,
        vk::M => K::M,
        vk::N => K::N,
        vk::O => K::O,
        vk::P => K::P,
        vk::Q => K::Q,
        vk::R => K::R,
        vk::S => K::S,
        vk::T => K::T,
        vk::U => K::U,
        vk::V => K::V,
        vk::W => K::W,
        vk::X => K::X,
        vk::Y => K::Y,
        vk::Z => K::Z,
        vk::DIGIT0 => K::Digit0,
        vk::DIGIT1 => K::Digit1,
        vk::DIGIT2 => K::Digit2,
        vk::DIGIT3 => K::Digit3,
        vk::DIGIT4 => K::Digit4,
        vk::DIGIT5 => K::Digit5,
        vk::DIGIT6 => K::Digit6,
        vk::DIGIT7 => K::Digit7,
        vk::DIGIT8 => K::Digit8,
        vk::DIGIT9 => K::Digit9,
        vk::GRAVE => K::Grave,
        vk::MINUS => K::Minus,
        vk::EQUAL => K::Equal,
        vk::LEFT_BRACKET => K::BracketLeft,
        vk::RIGHT_BRACKET => K::BracketRight,
        vk::BACKSLASH => K::Backslash,
        vk::SEMICOLON => K::Semicolon,
        vk::QUOTE => K::Quote,
        vk::COMMA => K::Comma,
        vk::PERIOD => K::Period,
        vk::SLASH => K::Slash,
        vk::KEYPAD0 => K::Numpad0,
        vk::KEYPAD1 => K::Numpad1,
        vk::KEYPAD2 => K::Numpad2,
        vk::KEYPAD3 => K::Numpad3,
        vk::KEYPAD4 => K::Numpad4,
        vk::KEYPAD5 => K::Numpad5,
        vk::KEYPAD6 => K::Numpad6,
        vk::KEYPAD7 => K::Numpad7,
        vk::KEYPAD8 => K::Numpad8,
        vk::KEYPAD9 => K::Numpad9,
        vk::KEYPAD_DECIMAL => K::NumpadDecimal,
        vk::KEYPAD_PLUS => K::NumpadAdd,
        vk::KEYPAD_MINUS => K::NumpadSubtract,
        vk::KEYPAD_MULTIPLY => K::NumpadMultiply,
        vk::KEYPAD_DIVIDE => K::NumpadDivide,
        vk::KEYPAD_ENTER => K::NumpadEnter,
        vk::SPACE => K::Space,
        vk::RETURN => K::Enter,
        vk::TAB => K::Tab,
        vk::DELETE => K::Backspace,
        vk::FORWARD_DELETE => K::Delete,
        vk::ESCAPE => K::Escape,
        vk::HELP => K::Insert,
        vk::UP_ARROW => K::Up,
        vk::DOWN_ARROW => K::Down,
        vk::LEFT_ARROW => K::Left,
        vk::RIGHT_ARROW => K::Right,
        vk::PAGE_UP => K::PageUp,
        vk::PAGE_DOWN => K::PageDown,
        vk::HOME => K::Home,
        vk::END => K::End,
        vk::RIGHT_COMMAND
        | vk::COMMAND
        | vk::SHIFT
        | vk::CAPS_LOCK
        | vk::OPTION
        | vk::CONTROL
        | vk::RIGHT_SHIFT
        | vk::RIGHT_OPTION
        | vk::RIGHT_CONTROL
        | vk::FUNCTION => K::Modifier,
        // ISO section key, keypad Clear/=, function keys, JIS keys, media keys…
        _ => K::Other,
    }
}

/// Is only the *right* Option key held (no left Option)?
pub fn right_option_only(flags: usize) -> bool {
    flags & FLAG_OPTION != 0 && flags & NX_DEVICE_RALT != 0 && flags & NX_DEVICE_LALT == 0
}

/// Modifier state from raw `NSEvent.modifierFlags`.
///
/// `right_option_is_altgr`: treat the right Option key as AltGr (used by
/// fixed keyboard layouts for their extra characters). Otherwise every
/// Option key is a plain Alt, i.e. a shortcut modifier, and the key goes to
/// the application so the usual Option+key characters keep working.
pub fn modifiers(flags: usize, right_option_is_altgr: bool) -> Modifiers {
    let option = flags & FLAG_OPTION != 0;
    let altgr = option && right_option_is_altgr && right_option_only(flags);
    Modifiers {
        shift: flags & FLAG_SHIFT != 0,
        ctrl: flags & FLAG_CONTROL != 0,
        alt: option && !altgr,
        altgr,
        meta: flags & FLAG_COMMAND != 0,
        caps_lock: flags & FLAG_CAPS_LOCK != 0,
    }
}

/// Full translation of a key-down event.
pub fn key_input(vk_code: u16, flags: usize, right_option_is_altgr: bool) -> KeyInput {
    KeyInput::new(key_code(vk_code), modifiers(flags, right_option_is_altgr))
}

/// Does a key press match a shortcut written like `"Ctrl+Space"`, `"F12"`,
/// `"Ctrl+Alt+B"` or `"Cmd+Shift+Space"` (the `ui.toggle_shortcut` setting)?
/// Modifiers must match exactly; Caps Lock is ignored.
pub fn matches_shortcut(spec: &str, vk_code: u16, mods: &Modifiers) -> bool {
    let spec = spec.trim();
    if spec.is_empty() {
        return false;
    }
    let (mut ctrl, mut alt, mut shift, mut meta) = (false, false, false, false);
    let mut key: Option<String> = None;
    for part in spec.split('+').map(str::trim) {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => ctrl = true,
            "alt" | "option" | "opt" => alt = true,
            "shift" => shift = true,
            "cmd" | "command" | "meta" | "super" | "win" => meta = true,
            "" => key = Some("+".into()), // "Ctrl++"
            other => key = Some(other.to_string()),
        }
    }
    let Some(key) = key else { return false };
    if mods.ctrl != ctrl
        || (mods.alt || mods.altgr) != alt
        || mods.shift != shift
        || mods.meta != meta
    {
        return false;
    }
    match key.as_str() {
        "space" => return vk_code == vk::SPACE,
        "tab" => return vk_code == vk::TAB,
        "enter" | "return" => return vk_code == vk::RETURN,
        "esc" | "escape" => return vk_code == vk::ESCAPE,
        _ => {}
    }
    if let Some(n) = key.strip_prefix('f').and_then(|n| n.parse::<usize>().ok()) {
        return (1..=vk::FUNCTION_KEYS.len()).contains(&n) && vk::FUNCTION_KEYS[n - 1] == vk_code;
    }
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => key_for_us_char(c).is_some_and(|(code, _)| code == key_code(vk_code)),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_and_digits_are_physical_positions() {
        assert_eq!(key_code(vk::A), KeyCode::A);
        assert_eq!(key_code(vk::Z), KeyCode::Z);
        assert_eq!(key_code(vk::DIGIT5), KeyCode::Digit5);
        assert_eq!(key_code(vk::DIGIT6), KeyCode::Digit6);
        assert_eq!(key_code(vk::GRAVE), KeyCode::Grave);
        assert_eq!(key_code(vk::KEYPAD_ENTER), KeyCode::NumpadEnter);
        assert_eq!(key_code(vk::DELETE), KeyCode::Backspace);
        assert_eq!(key_code(vk::FORWARD_DELETE), KeyCode::Delete);
        assert_eq!(key_code(vk::RIGHT_OPTION), KeyCode::Modifier);
        assert_eq!(key_code(vk::F5), KeyCode::Other);
    }

    #[test]
    fn every_us_character_key_is_mapped() {
        // All printable ASCII characters must be reachable through some kVK code.
        let mapped: Vec<KeyCode> = (0u16..0x80).map(key_code).collect();
        for c in (0x20u8..0x7f).map(char::from) {
            let (code, _) = key_for_us_char(c).unwrap();
            assert!(mapped.contains(&code), "{c:?} ({code:?}) has no kVK code");
        }
    }

    #[test]
    fn option_keys() {
        let left = FLAG_OPTION | NX_DEVICE_LALT;
        let right = FLAG_OPTION | NX_DEVICE_RALT;
        let both = FLAG_OPTION | NX_DEVICE_LALT | NX_DEVICE_RALT;
        // Phonetic: every Option is Alt.
        assert!(modifiers(right, false).alt);
        assert!(!modifiers(right, false).altgr);
        // Fixed layouts: right Option alone is AltGr.
        let m = modifiers(right, true);
        assert!(m.altgr && !m.alt && !m.has_shortcut_modifier());
        assert!(modifiers(left, true).alt);
        assert!(modifiers(both, true).alt);
        // Without device bits we cannot tell: plain Alt.
        assert!(modifiers(FLAG_OPTION, true).alt);
    }

    #[test]
    fn other_modifiers() {
        let m = modifiers(FLAG_SHIFT | FLAG_CAPS_LOCK | FLAG_COMMAND, false);
        assert!(m.shift && m.caps_lock && m.meta && !m.ctrl && !m.alt);
        assert!(modifiers(FLAG_CONTROL, false).ctrl);
        let k = key_input(vk::A, FLAG_SHIFT, false);
        assert_eq!(k.us_char(), Some('A'));
    }

    #[test]
    fn shortcuts() {
        let ctrl = Modifiers {
            ctrl: true,
            ..Default::default()
        };
        assert!(matches_shortcut("Ctrl+Space", vk::SPACE, &ctrl));
        assert!(!matches_shortcut(
            "Ctrl+Space",
            vk::SPACE,
            &Modifiers::default()
        ));
        assert!(matches_shortcut("F12", vk::F12, &Modifiers::default()));
        assert!(!matches_shortcut("F12", vk::F11, &Modifiers::default()));
        let ca = Modifiers {
            ctrl: true,
            alt: true,
            ..Default::default()
        };
        assert!(matches_shortcut("Ctrl+Alt+B", vk::B, &ca));
        assert!(!matches_shortcut("Ctrl+Alt+B", vk::N, &ca));
        let cmd_shift = Modifiers {
            meta: true,
            shift: true,
            ..Default::default()
        };
        assert!(matches_shortcut("Cmd+Shift+Space", vk::SPACE, &cmd_shift));
        assert!(!matches_shortcut("", vk::SPACE, &Modifiers::default()));
        assert!(!matches_shortcut("Ctrl", vk::SPACE, &ctrl));
    }
}
