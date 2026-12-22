//! The Bangla / English key while some *other* keyboard is active.
//!
//! While Avro is the active keyboard, Windows gives the key straight to the
//! text service. With the ordinary English keyboard active nobody listens,
//! yet people expect F12 to give Bangla from anywhere, as in the original
//! Avro. So the floating bar's process listens then, and only then.
//!
//! `RegisterHotKey` is used where possible. Windows refuses some keys (F12
//! is kept for debuggers), and for those a keyboard hook watches for exactly
//! that one key and passes on everything else untouched.

use std::cell::Cell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, HOT_KEY_MODIFIERS, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey,
    VIRTUAL_KEY, VK_CONTROL, VK_F1, VK_F24, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, LLKHF_UP, PostMessageW, SetWindowsHookExW,
    UnhookWindowsHookEx, WH_KEYBOARD_LL,
};
use windows_core::PCWSTR;

use crate::keys::parse_shortcut;
use crate::util::guard_proc;

const HOTKEY_ID: i32 = 1;

/// Virtual key and modifiers (the values of `TF_MOD_*` and `MOD_*` agree).
pub(crate) type Key = (u32, u32);

/// The shortcut as a key to listen for everywhere: a function key, or any
/// key together with Ctrl or Alt. A plain letter would make it untypeable.
pub(crate) fn global_key(shortcut: &str) -> Option<Key> {
    parse_shortcut(shortcut).filter(|&(vk, mods)| {
        (VK_F1.0 as u32..=VK_F24.0 as u32).contains(&vk) || mods & !MOD_SHIFT_BIT != 0
    })
}

const MOD_SHIFT_BIT: u32 = 4;

fn is_down(vk: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(vk.0 as i32) < 0 }
}

thread_local! {
    /// What the hook looks for: the key and the window to tell.
    static WATCH: Cell<Option<(Key, isize, u32)>> = const { Cell::new(None) };
    /// The key went down and was ours: its release is ours too.
    static SWALLOWED: Cell<bool> = const { Cell::new(false) };
}

/// Listens for one key, or none.
#[derive(Default)]
pub(crate) struct GlobalKey {
    key: Option<Key>,
    hook: Option<HHOOK>,
}

impl GlobalKey {
    /// Listen for `key` (`None`: stop). `message` is posted to `hwnd` when
    /// it is pressed, unless Windows sends `WM_HOTKEY` itself.
    pub fn set(&mut self, hwnd: HWND, key: Option<Key>, message: u32) {
        if key == self.key {
            return;
        }
        // Still held down: letting go now would hand its repeats to the
        // program being typed in (or switch straight back).
        if let Some((vk, _)) = self.key
            && is_down(VIRTUAL_KEY(vk as u16))
        {
            return;
        }
        self.release(hwnd);
        let Some((vk, mods)) = key else {
            return;
        };
        self.key = key;
        unsafe {
            let flags = HOT_KEY_MODIFIERS(mods) | MOD_NOREPEAT;
            if RegisterHotKey(Some(hwnd), HOTKEY_ID, flags, vk).is_ok() {
                log::info!("listening for the Bangla / English key");
                return;
            }
            WATCH.with(|w| w.set(Some(((vk, mods), hwnd.0 as isize, message))));
            let module = GetModuleHandleW(PCWSTR::null()).ok().map(|m| m.into());
            match SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), module, 0) {
                Ok(h) => {
                    log::info!("watching for the Bangla / English key");
                    self.hook = Some(h);
                }
                Err(e) => log::warn!("cannot listen for the Bangla / English key: {e}"),
            }
        }
    }

    pub fn release(&mut self, hwnd: HWND) {
        if self.key.take().is_none() {
            return;
        }
        WATCH.with(|w| w.set(None));
        SWALLOWED.with(|s| s.set(false));
        unsafe {
            match self.hook.take() {
                Some(h) => {
                    let _ = UnhookWindowsHookEx(h);
                }
                None => {
                    let _ = UnregisterHotKey(Some(hwnd), HOTKEY_ID);
                }
            }
        }
    }
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let ours = code == HC_ACTION as i32
        && guard_proc("keyboard hook", || {
            LRESULT(is_ours(unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) }) as isize)
        })
        .0 != 0;
    if ours {
        LRESULT(1)
    } else {
        unsafe { CallNextHookEx(None, code, wparam, lparam) }
    }
}

/// Is this our key? Then nobody else gets it.
fn is_ours(k: &KBDLLHOOKSTRUCT) -> bool {
    let Some(((vk, mods), hwnd, message)) = WATCH.with(|w| w.get()) else {
        return false;
    };
    // Keys sent by programs count too: the on-screen keyboard and remote
    // help (AnyDesk, TeamViewer) work that way.
    if k.vkCode != vk {
        return false;
    }
    if k.flags.contains(LLKHF_UP) {
        return SWALLOWED.with(|s| s.replace(false));
    }
    let held = (is_down(VK_MENU) as u32)
        | (is_down(VK_CONTROL) as u32) << 1
        | (is_down(VK_SHIFT) as u32) << 2;
    if held != mods || is_down(VK_LWIN) || is_down(VK_RWIN) {
        return false;
    }
    // Down again without a release is the keyboard repeating it.
    if !SWALLOWED.with(|s| s.replace(true)) {
        unsafe {
            let _ = PostMessageW(Some(HWND(hwnd as _)), message, WPARAM(0), LPARAM(0));
        }
    }
    true
}
