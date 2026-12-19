//! The input-mode button shown in the Windows taskbar input indicator
//! (and the classic language bar): অ for Bangla, A for English. Clicking
//! it switches mode; right-click shows a small menu.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use windows::Win32::Foundation::{E_INVALIDARG, HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::HBITMAP;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::TextServices::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{BSTR, GUID, Interface, PCWSTR, Ref, implement};

use crate::guids::CLSID_TEXT_SERVICE;
use crate::util::{guard, wide, wide_z};

/// Icon resource ids (100 = application icon, used by the profile).
pub const ICON_BANGLA: u16 = 101;
pub const ICON_ENGLISH: u16 = 102;

/// Actions the button can ask the text service to perform.
pub trait ButtonHost {
    fn toggle_mode(&self);
    fn open_settings(&self);
}

const ID_TOGGLE: u32 = 1;
const ID_SETTINGS: u32 = 2;

#[implement(ITfLangBarItemButton, ITfSource, Agile = false)]
pub struct LangBarButton {
    /// What the button acts on. TSF may still call the button after the
    /// text service was deactivated, so [`LangBarButton::detach`] clears it
    /// then and later clicks do nothing.
    host: RefCell<Option<Rc<dyn ButtonHost>>>,
    sink: RefCell<Option<ITfLangBarItemSink>>,
    bangla: Cell<bool>,
    ui_bangla: Cell<bool>,
}

const SINK_COOKIE: u32 = 0x4156_524f; // "AVRO"
const CONNECT_E_NOCONNECTION: windows_core::HRESULT = windows_core::HRESULT(0x8004_0200_u32 as i32);
const CONNECT_E_CANNOTCONNECT: windows_core::HRESULT =
    windows_core::HRESULT(0x8004_0202_u32 as i32);

impl LangBarButton {
    pub fn new(host: Rc<dyn ButtonHost>, bangla: bool, ui_bangla: bool) -> Self {
        Self {
            host: RefCell::new(Some(host)),
            sink: RefCell::new(None),
            bangla: Cell::new(bangla),
            ui_bangla: Cell::new(ui_bangla),
        }
    }

    pub fn set_state(&self, bangla: bool, ui_bangla: bool) {
        self.bangla.set(bangla);
        self.ui_bangla.set(ui_bangla);
        let sink = self.sink.borrow().clone();
        if let Some(s) = sink {
            unsafe {
                let _ = s.OnUpdate(TF_LBI_ICON | TF_LBI_TEXT | TF_LBI_TOOLTIP);
            }
        }
    }

    fn tooltip(&self) -> &'static str {
        match (self.bangla.get(), self.ui_bangla.get()) {
            (true, true) => "এখন বাংলা লেখা হচ্ছে — ইংরেজির জন্য ক্লিক করুন",
            (false, true) => "এখন ইংরেজি লেখা হচ্ছে — বাংলার জন্য ক্লিক করুন",
            (true, false) => "Typing Bangla — click for English",
            (false, false) => "Typing English — click for Bangla",
        }
    }

    /// Forget the text service (called when it is deactivated).
    pub fn detach(&self) {
        *self.host.borrow_mut() = None;
    }

    /// Run `f` with the text service, if it is still there. The borrow is
    /// released first: the action may come back to this button.
    fn with_host(&self, f: impl FnOnce(&dyn ButtonHost)) {
        let host = self.host.borrow().clone();
        if let Some(h) = host {
            f(&*h);
        }
    }

    /// The menu: (command, text).
    fn menu_items(&self) -> [(u32, &'static str); 2] {
        let bn = self.ui_bangla.get();
        let toggle = match (self.bangla.get(), bn) {
            (true, true) => "ইংরেজিতে লিখুন",
            (false, true) => "বাংলায় লিখুন",
            (true, false) => "Switch to English",
            (false, false) => "Switch to Bangla",
        };
        let settings = if bn {
            "সেটিংস ও সাহায্য…"
        } else {
            "Settings and help…"
        };
        [(ID_TOGGLE, toggle), (ID_SETTINGS, settings)]
    }

    fn run(&self, id: u32) {
        match id {
            ID_TOGGLE => self.with_host(|h| h.toggle_mode()),
            ID_SETTINGS => self.with_host(|h| h.open_settings()),
            _ => {}
        }
    }
}

impl ITfLangBarItem_Impl for LangBarButton_Impl {
    fn GetInfo(&self, info: *mut TF_LANGBARITEMINFO) -> windows_core::Result<()> {
        if info.is_null() {
            return Err(E_INVALIDARG.into());
        }
        let mut desc = [0u16; 32];
        for (i, c) in "Avro Keyboard Revived".encode_utf16().take(31).enumerate() {
            desc[i] = c;
        }
        unsafe {
            *info = TF_LANGBARITEMINFO {
                clsidService: CLSID_TEXT_SERVICE,
                guidItem: GUID_LBI_INPUTMODE,
                dwStyle: TF_LBI_STYLE_BTN_BUTTON | TF_LBI_STYLE_SHOWNINTRAY,
                ulSort: 0,
                szDescription: desc,
            };
        }
        Ok(())
    }

    fn GetStatus(&self) -> windows_core::Result<u32> {
        Ok(0)
    }

    fn Show(&self, _show: windows_core::BOOL) -> windows_core::Result<()> {
        Ok(())
    }

    fn GetTooltipString(&self) -> windows_core::Result<BSTR> {
        Ok(BSTR::from(self.tooltip()))
    }
}

impl ITfLangBarItemButton_Impl for LangBarButton_Impl {
    fn OnClick(
        &self,
        click: TfLBIClick,
        pt: &POINT,
        _area: *const RECT,
    ) -> windows_core::Result<()> {
        guard("LangBar OnClick", || {
            if click == TF_LBI_CLK_LEFT {
                self.with_host(|h| h.toggle_mode());
            } else {
                self.show_menu(*pt);
            }
            Ok(())
        })
    }

    /// Hosts that draw the menu themselves (in their own process) ask for
    /// its items here, and report the choice to `OnMenuSelect`.
    fn InitMenu(&self, menu: Ref<ITfMenu>) -> windows_core::Result<()> {
        guard("LangBar InitMenu", || {
            let Some(menu) = menu.as_ref() else {
                return Ok(());
            };
            for (id, text) in self.menu_items() {
                unsafe {
                    menu.AddMenuItem(
                        id,
                        0,
                        HBITMAP::default(),
                        HBITMAP::default(),
                        &wide(text),
                        std::ptr::null_mut(),
                    )?;
                }
            }
            Ok(())
        })
    }

    fn OnMenuSelect(&self, id: u32) -> windows_core::Result<()> {
        guard("LangBar OnMenuSelect", || {
            self.run(id);
            Ok(())
        })
    }

    fn GetIcon(&self) -> windows_core::Result<HICON> {
        let id = if self.bangla.get() {
            ICON_BANGLA
        } else {
            ICON_ENGLISH
        };
        unsafe {
            let size = GetSystemMetrics(SM_CXSMICON);
            let h = LoadImageW(
                Some(crate::dll_instance()),
                PCWSTR(id as usize as *const u16),
                IMAGE_ICON,
                size,
                size,
                LR_DEFAULTCOLOR,
            )?;
            Ok(HICON(h.0))
        }
    }

    fn GetText(&self) -> windows_core::Result<BSTR> {
        Ok(BSTR::from(if self.bangla.get() { "অ" } else { "A" }))
    }
}

/// A window of this thread to own the menu: `TrackPopupMenu` fails with a
/// window of another thread, and the foreground window often is one (the
/// taskbar, or another thread of the program).
fn menu_owner() -> Option<HWND> {
    unsafe {
        let tid = GetCurrentThreadId();
        let mut gti = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(tid, &mut gti).is_ok() {
            for h in [gti.hwndActive, gti.hwndFocus] {
                if !h.0.is_null() {
                    return Some(GetAncestor(h, GA_ROOT)).filter(|r| !r.0.is_null());
                }
            }
        }
        let fg = GetForegroundWindow();
        (!fg.0.is_null() && GetWindowThreadProcessId(fg, None) == tid).then_some(fg)
    }
}

impl LangBarButton_Impl {
    fn show_menu(&self, pt: POINT) {
        let Some(owner) = menu_owner() else {
            log::warn!("no window to show the language bar menu with");
            return;
        };
        let cmd = unsafe {
            let Ok(menu) = CreatePopupMenu() else { return };
            for (id, text) in self.menu_items() {
                let t = wide_z(text);
                let _ = AppendMenuW(menu, MF_STRING, id as usize, PCWSTR(t.as_ptr()));
            }
            // The usual dance so a click elsewhere closes the menu.
            let _ = SetForegroundWindow(owner);
            let cmd = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
                pt.x,
                pt.y,
                Some(0),
                owner,
                None,
            );
            let _ = PostMessageW(Some(owner), WM_NULL, WPARAM(0), LPARAM(0));
            let _ = DestroyMenu(menu);
            cmd.0 as u32
        };
        self.run(cmd);
    }
}

impl ITfSource_Impl for LangBarButton_Impl {
    fn AdviseSink(
        &self,
        riid: *const GUID,
        punk: Ref<windows_core::IUnknown>,
    ) -> windows_core::Result<u32> {
        unsafe {
            if riid.is_null() || *riid != ITfLangBarItemSink::IID {
                return Err(CONNECT_E_CANNOTCONNECT.into());
            }
        }
        let sink: ITfLangBarItemSink = punk.ok()?.cast()?;
        *self.sink.borrow_mut() = Some(sink);
        Ok(SINK_COOKIE)
    }

    fn UnadviseSink(&self, cookie: u32) -> windows_core::Result<()> {
        if cookie != SINK_COOKIE {
            return Err(CONNECT_E_NOCONNECTION.into());
        }
        *self.sink.borrow_mut() = None;
        Ok(())
    }
}
