//! Windows virtual-key codes -> engine keys.

use std::cell::Cell;

use avro_core::keys::{KeyCode, KeyInput, Modifiers};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

fn down(vk: VIRTUAL_KEY) -> bool {
    unsafe { (GetKeyState(vk.0 as i32) as u16 & 0x8000) != 0 }
}

fn toggled(vk: VIRTUAL_KEY) -> bool {
    unsafe { (GetKeyState(vk.0 as i32) & 1) != 0 }
}

/// Caps Lock is on (it changes the Bangla letters: "ami" gives আমী).
pub fn caps_lock_on() -> bool {
    toggled(VK_CAPITAL)
}

thread_local! {
    /// The shortcut key that was last pressed and is still down, and the
    /// timer that watches for its release.
    static HELD: Cell<Option<(u32, usize)>> = const { Cell::new(None) };
}

/// Is this another press of a shortcut key that was never let go? Windows
/// repeats a key that is held down, and a switch must not flicker.
pub fn is_repeat(vk: u32) -> bool {
    unsafe extern "system" fn check(_: HWND, _: u32, _: usize, _: u32) {
        if let Some((vk, _)) = HELD.with(|h| h.get())
            && unsafe { GetAsyncKeyState(vk as i32) } >= 0
        {
            forget_held_key();
        }
    }
    if HELD.with(|h| h.get()).is_some_and(|(held, _)| held == vk) {
        return true;
    }
    forget_held_key();
    if unsafe { GetAsyncKeyState(vk as i32) } < 0 {
        let timer = unsafe { SetTimer(None, 0, 30, Some(check)) };
        if timer != 0 {
            HELD.with(|h| h.set(Some((vk, timer))));
        }
    }
    false
}

/// Stop watching (also before this DLL goes away).
pub fn forget_held_key() {
    if let Some((_, timer)) = HELD.with(|h| h.take()) {
        unsafe {
            let _ = KillTimer(None, timer);
        }
    }
}

/// Current modifier state. `fixed_layout` decides whether Ctrl+Alt / Right
/// Alt act as AltGr (fixed layouts use it for extra characters).
pub fn modifiers(fixed_layout: bool) -> Modifiers {
    let lctrl = down(VK_LCONTROL);
    let rctrl = down(VK_RCONTROL);
    let lalt = down(VK_LMENU);
    let ralt = down(VK_RMENU);
    let mut m = Modifiers {
        shift: down(VK_SHIFT),
        ctrl: lctrl || rctrl,
        alt: lalt || ralt,
        altgr: false,
        meta: down(VK_LWIN) || down(VK_RWIN),
        caps_lock: toggled(VK_CAPITAL),
    };
    if fixed_layout && (ralt || (m.ctrl && m.alt)) {
        m.altgr = true;
        m.ctrl = false;
        m.alt = false;
    }
    m
}

/// Translate a key event (wParam = virtual key, lParam = flags).
pub fn key_input(wparam: WPARAM, lparam: LPARAM, fixed_layout: bool) -> KeyInput {
    let vk = VIRTUAL_KEY(wparam.0 as u16);
    let extended = (lparam.0 >> 24) & 1 == 1;
    KeyInput {
        code: key_code(vk, extended),
        mods: modifiers(fixed_layout),
    }
}

pub fn key_code(vk: VIRTUAL_KEY, extended: bool) -> KeyCode {
    use KeyCode as K;
    const LETTERS: [KeyCode; 26] = [
        K::A,
        K::B,
        K::C,
        K::D,
        K::E,
        K::F,
        K::G,
        K::H,
        K::I,
        K::J,
        K::K,
        K::L,
        K::M,
        K::N,
        K::O,
        K::P,
        K::Q,
        K::R,
        K::S,
        K::T,
        K::U,
        K::V,
        K::W,
        K::X,
        K::Y,
        K::Z,
    ];
    const DIGITS: [KeyCode; 10] = [
        K::Digit0,
        K::Digit1,
        K::Digit2,
        K::Digit3,
        K::Digit4,
        K::Digit5,
        K::Digit6,
        K::Digit7,
        K::Digit8,
        K::Digit9,
    ];
    const PAD: [KeyCode; 10] = [
        K::Numpad0,
        K::Numpad1,
        K::Numpad2,
        K::Numpad3,
        K::Numpad4,
        K::Numpad5,
        K::Numpad6,
        K::Numpad7,
        K::Numpad8,
        K::Numpad9,
    ];
    let v = vk.0;
    match v {
        0x41..=0x5A => LETTERS[(v - 0x41) as usize],
        0x30..=0x39 => DIGITS[(v - 0x30) as usize],
        0x60..=0x69 => PAD[(v - 0x60) as usize],
        _ => match vk {
            VK_OEM_1 => K::Semicolon,
            VK_OEM_PLUS => K::Equal,
            VK_OEM_COMMA => K::Comma,
            VK_OEM_MINUS => K::Minus,
            VK_OEM_PERIOD => K::Period,
            VK_OEM_2 => K::Slash,
            VK_OEM_3 => K::Grave,
            VK_OEM_4 => K::BracketLeft,
            VK_OEM_5 | VK_OEM_102 => K::Backslash,
            VK_OEM_6 => K::BracketRight,
            VK_OEM_7 => K::Quote,
            VK_MULTIPLY => K::NumpadMultiply,
            VK_ADD => K::NumpadAdd,
            VK_SUBTRACT => K::NumpadSubtract,
            VK_DECIMAL => K::NumpadDecimal,
            VK_DIVIDE => K::NumpadDivide,
            VK_SPACE => K::Space,
            VK_RETURN => {
                if extended {
                    K::NumpadEnter
                } else {
                    K::Enter
                }
            }
            VK_TAB => K::Tab,
            VK_BACK => K::Backspace,
            VK_DELETE => K::Delete,
            VK_ESCAPE => K::Escape,
            VK_INSERT => K::Insert,
            VK_LEFT => K::Left,
            VK_RIGHT => K::Right,
            VK_UP => K::Up,
            VK_DOWN => K::Down,
            VK_PRIOR => K::PageUp,
            VK_NEXT => K::PageDown,
            VK_HOME => K::Home,
            VK_END => K::End,
            VK_SHIFT | VK_LSHIFT | VK_RSHIFT | VK_CONTROL | VK_LCONTROL | VK_RCONTROL | VK_MENU
            | VK_LMENU | VK_RMENU | VK_LWIN | VK_RWIN | VK_CAPITAL | VK_NUMLOCK | VK_SCROLL
            | VK_APPS => K::Modifier,
            _ => K::Other,
        },
    }
}

/// Parse a shortcut like "F12", "Ctrl+Space", "Ctrl+Alt+B" into a
/// virtual key and TSF modifier flags.
pub fn parse_shortcut(spec: &str) -> Option<(u32, u32)> {
    use windows::Win32::UI::TextServices::{TF_MOD_ALT, TF_MOD_CONTROL, TF_MOD_SHIFT};
    let mut mods = 0u32;
    let mut vk = None;
    for part in spec.split('+').map(str::trim).filter(|p| !p.is_empty()) {
        let p = part.to_ascii_lowercase();
        match p.as_str() {
            "ctrl" | "control" => mods |= TF_MOD_CONTROL,
            "alt" => mods |= TF_MOD_ALT,
            "shift" => mods |= TF_MOD_SHIFT,
            "space" => vk = Some(VK_SPACE.0 as u32),
            _ => {
                if let Some(n) = p.strip_prefix('f').and_then(|n| n.parse::<u32>().ok())
                    && (1..=24).contains(&n)
                {
                    vk = Some(VK_F1.0 as u32 + n - 1);
                    continue;
                }
                let c = p.chars().next()?;
                if p.chars().count() == 1 && c.is_ascii_alphanumeric() {
                    vk = Some(c.to_ascii_uppercase() as u32);
                } else {
                    return None;
                }
            }
        }
    }
    vk.map(|v| (v, mods))
}
