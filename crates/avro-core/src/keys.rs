//! Platform independent keyboard input.
//!
//! Every frontend (Windows TSF, Linux IBus, macOS InputMethodKit) translates
//! its native key events into a [`KeyInput`]. Keys are identified by their
//! *physical position on a US QWERTY keyboard*, exactly like the original
//! Avro Keyboard worked with Windows virtual-key codes. This keeps typing
//! identical no matter which system keyboard layout is active underneath.

/// Physical key, named after the US QWERTY key at that position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyCode {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    /// `` ` `` and `~`
    Grave,
    /// `-` and `_`
    Minus,
    /// `=` and `+`
    Equal,
    /// `[` and `{`
    BracketLeft,
    /// `]` and `}`
    BracketRight,
    /// `\` and `|`
    Backslash,
    /// `;` and `:`
    Semicolon,
    /// `'` and `"`
    Quote,
    /// `,` and `<`
    Comma,
    /// `.` and `>`
    Period,
    /// `/` and `?`
    Slash,
    Numpad0,
    Numpad1,
    Numpad2,
    Numpad3,
    Numpad4,
    Numpad5,
    Numpad6,
    Numpad7,
    Numpad8,
    Numpad9,
    NumpadDecimal,
    NumpadAdd,
    NumpadSubtract,
    NumpadMultiply,
    NumpadDivide,
    Space,
    Enter,
    NumpadEnter,
    Tab,
    Backspace,
    Delete,
    Escape,
    Insert,
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Home,
    End,
    /// Shift, Control, Alt, Super/Command, Caps Lock, Num Lock ... pressed on their own.
    Modifier,
    /// Function keys and anything else the engine does not care about.
    Other,
}

/// Modifier state at the time of the key press.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    /// Left Alt / Option (or any Alt when the platform can't tell them apart
    /// and AltGr is not active).
    pub alt: bool,
    /// Right Alt (AltGr). Fixed keyboard layouts use it for extra characters.
    pub altgr: bool,
    /// Windows key / Super / Command.
    pub meta: bool,
    pub caps_lock: bool,
}

impl Modifiers {
    /// True when a shortcut modifier (Ctrl, Alt, Meta) is held. AltGr alone
    /// is *not* a shortcut modifier.
    pub fn has_shortcut_modifier(&self) -> bool {
        self.ctrl || self.alt || self.meta
    }
}

/// One key press delivered to the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyInput {
    pub code: KeyCode,
    pub mods: Modifiers,
}

impl KeyInput {
    pub fn new(code: KeyCode, mods: Modifiers) -> Self {
        Self { code, mods }
    }

    pub fn plain(code: KeyCode) -> Self {
        Self {
            code,
            mods: Modifiers::default(),
        }
    }

    pub fn shifted(code: KeyCode) -> Self {
        Self {
            code,
            mods: Modifiers {
                shift: true,
                ..Default::default()
            },
        }
    }

    /// The character this key produces on a US keyboard. Letters respect
    /// Shift XOR Caps Lock ("logical shift"); symbols only respect Shift
    /// ("true shift"), like the original Avro Keyboard.
    pub fn us_char(&self) -> Option<char> {
        us_char(self.code, self.mods.shift, self.mods.caps_lock)
    }
}

/// Character produced by `code` on a US QWERTY layout.
pub fn us_char(code: KeyCode, shift: bool, caps_lock: bool) -> Option<char> {
    use KeyCode::*;
    let letter = |c: char| {
        if shift ^ caps_lock {
            Some(c.to_ascii_uppercase())
        } else {
            Some(c)
        }
    };
    let sym = |n: char, s: char| if shift { Some(s) } else { Some(n) };
    match code {
        A => letter('a'),
        B => letter('b'),
        C => letter('c'),
        D => letter('d'),
        E => letter('e'),
        F => letter('f'),
        G => letter('g'),
        H => letter('h'),
        I => letter('i'),
        J => letter('j'),
        K => letter('k'),
        L => letter('l'),
        M => letter('m'),
        N => letter('n'),
        O => letter('o'),
        P => letter('p'),
        Q => letter('q'),
        R => letter('r'),
        S => letter('s'),
        T => letter('t'),
        U => letter('u'),
        V => letter('v'),
        W => letter('w'),
        X => letter('x'),
        Y => letter('y'),
        Z => letter('z'),
        Digit0 => sym('0', ')'),
        Digit1 => sym('1', '!'),
        Digit2 => sym('2', '@'),
        Digit3 => sym('3', '#'),
        Digit4 => sym('4', '$'),
        Digit5 => sym('5', '%'),
        Digit6 => sym('6', '^'),
        Digit7 => sym('7', '&'),
        Digit8 => sym('8', '*'),
        Digit9 => sym('9', '('),
        Grave => sym('`', '~'),
        Minus => sym('-', '_'),
        Equal => sym('=', '+'),
        BracketLeft => sym('[', '{'),
        BracketRight => sym(']', '}'),
        Backslash => sym('\\', '|'),
        Semicolon => sym(';', ':'),
        Quote => sym('\'', '"'),
        Comma => sym(',', '<'),
        Period => sym('.', '>'),
        Slash => sym('/', '?'),
        Numpad0 => Some('0'),
        Numpad1 => Some('1'),
        Numpad2 => Some('2'),
        Numpad3 => Some('3'),
        Numpad4 => Some('4'),
        Numpad5 => Some('5'),
        Numpad6 => Some('6'),
        Numpad7 => Some('7'),
        Numpad8 => Some('8'),
        Numpad9 => Some('9'),
        NumpadDecimal => Some('.'),
        NumpadAdd => Some('+'),
        NumpadSubtract => Some('-'),
        NumpadMultiply => Some('*'),
        NumpadDivide => Some('/'),
        Space => Some(' '),
        _ => None,
    }
}

/// Reverse lookup: which US key (and shift state) types `c`.
/// Useful for frontends that only receive characters (e.g. X11 keysyms).
pub fn key_for_us_char(c: char) -> Option<(KeyCode, bool)> {
    use KeyCode::*;
    let r = match c {
        'a'..='z' | 'A'..='Z' => {
            const LETTERS: [KeyCode; 26] = [
                A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
            ];
            let idx = (c.to_ascii_lowercase() as u8 - b'a') as usize;
            (LETTERS[idx], c.is_ascii_uppercase())
        }
        '0' => (Digit0, false),
        ')' => (Digit0, true),
        '1' => (Digit1, false),
        '!' => (Digit1, true),
        '2' => (Digit2, false),
        '@' => (Digit2, true),
        '3' => (Digit3, false),
        '#' => (Digit3, true),
        '4' => (Digit4, false),
        '$' => (Digit4, true),
        '5' => (Digit5, false),
        '%' => (Digit5, true),
        '6' => (Digit6, false),
        '^' => (Digit6, true),
        '7' => (Digit7, false),
        '&' => (Digit7, true),
        '8' => (Digit8, false),
        '*' => (Digit8, true),
        '9' => (Digit9, false),
        '(' => (Digit9, true),
        '`' => (Grave, false),
        '~' => (Grave, true),
        '-' => (Minus, false),
        '_' => (Minus, true),
        '=' => (Equal, false),
        '+' => (Equal, true),
        '[' => (BracketLeft, false),
        '{' => (BracketLeft, true),
        ']' => (BracketRight, false),
        '}' => (BracketRight, true),
        '\\' => (Backslash, false),
        '|' => (Backslash, true),
        ';' => (Semicolon, false),
        ':' => (Semicolon, true),
        '\'' => (Quote, false),
        '"' => (Quote, true),
        ',' => (Comma, false),
        '<' => (Comma, true),
        '.' => (Period, false),
        '>' => (Period, true),
        '/' => (Slash, false),
        '?' => (Slash, true),
        ' ' => (Space, false),
        _ => return None,
    };
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_respect_caps_and_shift() {
        assert_eq!(us_char(KeyCode::A, false, false), Some('a'));
        assert_eq!(us_char(KeyCode::A, true, false), Some('A'));
        assert_eq!(us_char(KeyCode::A, false, true), Some('A'));
        assert_eq!(us_char(KeyCode::A, true, true), Some('a'));
        // caps lock does not affect symbols
        assert_eq!(us_char(KeyCode::Digit1, false, true), Some('1'));
    }

    #[test]
    fn reverse_lookup_roundtrip() {
        for c in (0x20u8..0x7f).map(char::from) {
            if let Some((code, shift)) = key_for_us_char(c) {
                assert_eq!(us_char(code, shift, false), Some(c), "char {c:?}");
            }
        }
    }
}
