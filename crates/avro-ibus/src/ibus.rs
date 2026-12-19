//! IBus D-Bus protocol: serialisation of IBus objects (IBusText,
//! IBusLookupTable, IBusProperty) and key symbol translation.

use std::collections::HashMap;

use avro_core::keys::{KeyCode, KeyInput, Modifiers, key_for_us_char};
use zbus::zvariant::{OwnedValue, Value};

pub const SHIFT_MASK: u32 = 1 << 0;
pub const LOCK_MASK: u32 = 1 << 1;
pub const CONTROL_MASK: u32 = 1 << 2;
pub const MOD1_MASK: u32 = 1 << 3; // Alt
pub const MOD4_MASK: u32 = 1 << 6; // Super (X11)
pub const SUPER_MASK: u32 = 1 << 26;
pub const HYPER_MASK: u32 = 1 << 27;
pub const META_MASK: u32 = 1 << 28;
pub const RELEASE_MASK: u32 = 1 << 30;

/// `IBusPreeditFocusMode`: commit the preedit when focus is lost.
pub const PREEDIT_COMMIT: u32 = 1;
pub const PREEDIT_CLEAR: u32 = 0;

pub const ORIENTATION_VERTICAL: i32 = 1;

pub const PROP_TYPE_NORMAL: u32 = 0;
pub const PROP_TYPE_TOGGLE: u32 = 1;
pub const PROP_TYPE_RADIO: u32 = 2;
pub const PROP_TYPE_MENU: u32 = 3;
pub const PROP_STATE_UNCHECKED: u32 = 0;
pub const PROP_STATE_CHECKED: u32 = 1;

/// `IBusInputPurpose` values of fields whose text must be typed as is.
pub const INPUT_PURPOSE_PASSWORD: u32 = 8;
pub const INPUT_PURPOSE_PIN: u32 = 9;

pub mod keysym {
    pub const BACKSPACE: u32 = 0xff08;
    pub const TAB: u32 = 0xff09;
    pub const ISO_LEFT_TAB: u32 = 0xfe20;
    pub const RETURN: u32 = 0xff0d;
    pub const ESCAPE: u32 = 0xff1b;
    pub const DELETE: u32 = 0xffff;
    pub const INSERT: u32 = 0xff63;
    pub const HOME: u32 = 0xff50;
    pub const LEFT: u32 = 0xff51;
    pub const UP: u32 = 0xff52;
    pub const RIGHT: u32 = 0xff53;
    pub const DOWN: u32 = 0xff54;
    pub const PAGE_UP: u32 = 0xff55;
    pub const PAGE_DOWN: u32 = 0xff56;
    pub const END: u32 = 0xff57;
    pub const KP_SPACE: u32 = 0xff80;
    pub const KP_ENTER: u32 = 0xff8d;
    pub const KP_EQUAL: u32 = 0xffbd;
    pub const KP_MULTIPLY: u32 = 0xffaa;
    pub const KP_ADD: u32 = 0xffab;
    pub const KP_SUBTRACT: u32 = 0xffad;
    pub const KP_DECIMAL: u32 = 0xffae;
    pub const KP_DIVIDE: u32 = 0xffaf;
    pub const KP_0: u32 = 0xffb0;
    pub const KP_9: u32 = 0xffb9;
    pub const ALT_R: u32 = 0xffea;
    pub const ISO_LEVEL3_SHIFT: u32 = 0xfe03;
    pub const F1: u32 = 0xffbe;
    pub const SPACE: u32 = 0x20;
}

/// The character the application would type for `keyval`, if any
/// (letters, digits, punctuation, number-pad keys; not Enter, Tab, arrows).
pub fn keyval_to_char(keyval: u32) -> Option<char> {
    use keysym::*;
    let c = match keyval {
        0x20..=0x7e | 0xa0..=0xff => char::from_u32(keyval)?,
        KP_0..=KP_9 => char::from(b'0' + (keyval - KP_0) as u8),
        KP_DECIMAL => '.',
        KP_ADD => '+',
        KP_SUBTRACT => '-',
        KP_MULTIPLY => '*',
        KP_DIVIDE => '/',
        KP_EQUAL => '=',
        KP_SPACE => ' ',
        // Unicode key symbols.
        0x0100_0100..=0x0110_ffff => char::from_u32(keyval - 0x0100_0000)?,
        _ => return None,
    };
    (!c.is_control()).then_some(c)
}

/// Is `keyval` a modifier key on its own (Shift, Control, Alt, ...)?
pub fn is_modifier_keysym(keyval: u32) -> bool {
    matches!(keyval, 0xffe1..=0xffee | 0xfe01..=0xfe0f | 0xff7e | 0xff7f)
}

/// Translate an X key symbol + IBus modifier state into an engine key.
pub fn key_input(keyval: u32, state: u32, altgr: bool) -> KeyInput {
    let mods = Modifiers {
        shift: state & SHIFT_MASK != 0,
        caps_lock: state & LOCK_MASK != 0,
        ctrl: state & CONTROL_MASK != 0,
        alt: state & MOD1_MASK != 0 && !altgr,
        altgr,
        meta: state & (MOD4_MASK | SUPER_MASK | HYPER_MASK | META_MASK) != 0,
    };
    use keysym::*;
    let code = match keyval {
        0x20 => KeyCode::Space,
        0x21..=0x7e => match key_for_us_char(char::from(keyval as u8)) {
            Some((code, _)) => code,
            None => KeyCode::Other,
        },
        BACKSPACE => KeyCode::Backspace,
        TAB | ISO_LEFT_TAB => KeyCode::Tab,
        RETURN => KeyCode::Enter,
        KP_ENTER => KeyCode::NumpadEnter,
        ESCAPE => KeyCode::Escape,
        DELETE => KeyCode::Delete,
        INSERT => KeyCode::Insert,
        HOME => KeyCode::Home,
        END => KeyCode::End,
        LEFT => KeyCode::Left,
        RIGHT => KeyCode::Right,
        UP => KeyCode::Up,
        DOWN => KeyCode::Down,
        PAGE_UP => KeyCode::PageUp,
        PAGE_DOWN => KeyCode::PageDown,
        KP_MULTIPLY => KeyCode::NumpadMultiply,
        KP_ADD => KeyCode::NumpadAdd,
        KP_SUBTRACT => KeyCode::NumpadSubtract,
        KP_DECIMAL => KeyCode::NumpadDecimal,
        KP_DIVIDE => KeyCode::NumpadDivide,
        KP_0..=KP_9 => {
            const PAD: [KeyCode; 10] = [
                KeyCode::Numpad0,
                KeyCode::Numpad1,
                KeyCode::Numpad2,
                KeyCode::Numpad3,
                KeyCode::Numpad4,
                KeyCode::Numpad5,
                KeyCode::Numpad6,
                KeyCode::Numpad7,
                KeyCode::Numpad8,
                KeyCode::Numpad9,
            ];
            PAD[(keyval - KP_0) as usize]
        }
        k if is_modifier_keysym(k) => KeyCode::Modifier,
        _ => KeyCode::Other,
    };
    KeyInput { code, mods }
}

type Dict = HashMap<String, OwnedValue>;

fn empty_dict() -> Dict {
    HashMap::new()
}

/// `IBusText`, optionally underlined (for preedit).
pub fn text(s: &str, underline: bool) -> Value<'static> {
    let mut attrs: Vec<Value<'static>> = Vec::new();
    let len = s.chars().count() as u32;
    if underline && len > 0 {
        // IBusAttribute: type 1 = underline, value 1 = single.
        attrs.push(Value::from((
            "IBusAttribute",
            empty_dict(),
            1u32,
            1u32,
            0u32,
            len,
        )));
    }
    let attr_list = Value::from(("IBusAttrList", empty_dict(), attrs));
    Value::from(("IBusText", empty_dict(), s.to_string(), attr_list))
}

/// `IBusLookupTable` with the given candidates.
pub fn lookup_table(candidates: &[String], cursor: usize, page_size: u32) -> Value<'static> {
    let cands: Vec<Value<'static>> = candidates.iter().map(|c| text(c, false)).collect();
    let labels: Vec<Value<'static>> = Vec::new();
    Value::from((
        "IBusLookupTable",
        empty_dict(),
        page_size,
        cursor as u32,
        true,
        false,
        ORIENTATION_VERTICAL,
        cands,
        labels,
    ))
}

/// One `IBusProperty` (menu item in the IBus / GNOME input menu).
#[derive(Debug, Clone)]
pub struct Prop {
    pub key: String,
    pub kind: u32,
    pub label: String,
    pub tooltip: String,
    pub checked: bool,
    pub sub: Vec<Prop>,
    pub symbol: String,
}

impl Prop {
    pub fn new(key: &str, kind: u32, label: &str) -> Self {
        Self {
            key: key.into(),
            kind,
            label: label.into(),
            tooltip: String::new(),
            checked: false,
            sub: Vec::new(),
            symbol: String::new(),
        }
    }

    pub fn to_value(&self) -> Value<'static> {
        Value::from((
            "IBusProperty",
            empty_dict(),
            self.key.clone(),
            self.kind,
            text(&self.label, false),
            String::new(),
            text(&self.tooltip, false),
            true,
            true,
            if self.checked {
                PROP_STATE_CHECKED
            } else {
                PROP_STATE_UNCHECKED
            },
            prop_list(&self.sub),
            text(&self.symbol, false),
        ))
    }
}

/// `IBusPropList`.
pub fn prop_list(props: &[Prop]) -> Value<'static> {
    let items: Vec<Value<'static>> = props.iter().map(Prop::to_value).collect();
    Value::from(("IBusPropList", empty_dict(), items))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures_match_ibus() {
        assert_eq!(
            text("আমি", true).value_signature().to_string(),
            "(sa{sv}sv)"
        );
        assert_eq!(
            lookup_table(&["a".into()], 0, 9)
                .value_signature()
                .to_string(),
            "(sa{sv}uubbiavav)"
        );
        let p = Prop::new("x", PROP_TYPE_NORMAL, "X");
        assert_eq!(
            p.to_value().value_signature().to_string(),
            "(sa{sv}suvsvbbuvv)"
        );
        assert_eq!(prop_list(&[p]).value_signature().to_string(), "(sa{sv}av)");
    }

    #[test]
    fn keys() {
        let k = key_input('A' as u32, SHIFT_MASK, false);
        assert_eq!(k.code, KeyCode::A);
        assert_eq!(k.us_char(), Some('A'));
        let k = key_input('!' as u32, SHIFT_MASK, false);
        assert_eq!(k.us_char(), Some('!'));
        assert_eq!(key_input(keysym::KP_0 + 5, 0, false).us_char(), Some('5'));
        assert_eq!(key_input(0xffe1, 0, false).code, KeyCode::Modifier);
    }

    #[test]
    fn keyval_chars() {
        assert_eq!(keyval_to_char('k' as u32), Some('k'));
        assert_eq!(keyval_to_char(keysym::KP_0 + 5), Some('5'));
        assert_eq!(keyval_to_char(keysym::KP_ADD), Some('+'));
        assert_eq!(keyval_to_char(0xa3), Some('£'));
        assert_eq!(keyval_to_char(0x0100_0985), Some('অ'));
        for k in [
            keysym::RETURN,
            keysym::KP_ENTER,
            keysym::TAB,
            keysym::BACKSPACE,
            keysym::LEFT,
            keysym::DELETE,
            keysym::ESCAPE,
            keysym::ALT_R,
        ] {
            assert_eq!(keyval_to_char(k), None, "{k:#x}");
        }
    }
}
