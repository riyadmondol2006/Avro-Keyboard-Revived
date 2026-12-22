//! The floating bar's menu: an ordinary Windows menu (keyboard, screen
//! readers and all), with items drawn by us. The system's menu font is tiny
//! and ignores the text size chosen in our settings.

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{CreateSolidBrush, DeleteObject, ExcludeClipRect, HBRUSH, HDC};
use windows::Win32::UI::Accessibility::MSAAMENUINFO;
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_SELECTED, ODT_MENU};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{PCWSTR, PWSTR};

use crate::candidate::{font_for, theme};
use crate::paint::{Align, Canvas, Rect, measure};
use crate::util::wide_z;

/// Marks item data that screen readers can take the text from.
const MSAA_MENU_SIG: u32 = 0xAA0D_F00D;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Style {
    pub dpi: i32,
    pub size: f32,
    pub high_contrast: bool,
}

impl Style {
    fn px(&self, v: f32) -> f32 {
        (v * self.dpi as f32 / 96.0 * self.size).round()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Command,
    Submenu,
    Separator,
}

/// Windows keeps a pointer to this for every item.
#[repr(C)]
struct Item {
    msaa: MSAAMENUINFO,
    name: Vec<u16>,
    text: String,
    /// Said quietly after the text.
    detail: String,
    checked: bool,
    kind: Kind,
    style: Style,
}

pub(crate) struct Menu {
    handle: HMENU,
    style: Style,
    /// Boxed because Windows keeps pointers to them.
    #[allow(clippy::vec_box)]
    items: Vec<Box<Item>>,
    submenus: Vec<Menu>,
    background: HBRUSH,
}

impl Menu {
    pub fn new(style: Style) -> Menu {
        let bg = theme(style.high_contrast).bg;
        let color = COLORREF(bg.r as u32 | (bg.g as u32) << 8 | (bg.b as u32) << 16);
        unsafe {
            let handle = CreatePopupMenu().unwrap_or_default();
            let background = CreateSolidBrush(color);
            let info = MENUINFO {
                cbSize: std::mem::size_of::<MENUINFO>() as u32,
                fMask: MIM_BACKGROUND,
                hbrBack: background,
                ..Default::default()
            };
            let _ = SetMenuInfo(handle, &info);
            Menu {
                handle,
                style,
                items: Vec::new(),
                submenus: Vec::new(),
                background,
            }
        }
    }

    fn add(&mut self, flags: MENU_ITEM_FLAGS, id: usize, item: Item) {
        let mut item = Box::new(item);
        item.msaa = MSAAMENUINFO {
            dwMSAASignature: MSAA_MENU_SIG,
            cchWText: item.name.len() as u32 - 1,
            pszWText: PWSTR(item.name.as_mut_ptr()),
        };
        let data = PCWSTR(&raw const *item as *const u16);
        unsafe {
            let _ = AppendMenuW(self.handle, flags | MF_OWNERDRAW, id, data);
        }
        self.items.push(item);
    }

    fn make(&self, text: &str, detail: &str, checked: bool, kind: Kind) -> Item {
        Item {
            msaa: MSAAMENUINFO::default(),
            name: wide_z(text),
            text: text.into(),
            detail: detail.into(),
            checked,
            kind,
            style: self.style,
        }
    }

    pub fn command(&mut self, id: u32, text: &str, detail: &str, checked: bool) {
        let item = self.make(text, detail, checked, Kind::Command);
        let flags = if checked { MF_CHECKED } else { MF_UNCHECKED };
        self.add(flags, id as usize, item);
    }

    pub fn separator(&mut self) {
        let item = self.make("", "", false, Kind::Separator);
        self.add(MF_SEPARATOR, 0, item);
    }

    pub fn submenu(&mut self, text: &str, menu: Menu) {
        let item = self.make(text, "", false, Kind::Submenu);
        self.add(MF_POPUP, menu.handle.0 as usize, item);
        self.submenus.push(menu);
    }

    /// Show the menu and return the chosen command (0 = none).
    pub fn track(&self, hwnd: HWND, x: i32, y: i32, flags: TRACK_POPUP_MENU_FLAGS) -> u32 {
        let flags = flags | TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        unsafe { TrackPopupMenu(self.handle, flags, x, y, None, hwnd, None).0 as u32 }
    }
}

impl Drop for Menu {
    fn drop(&mut self) {
        unsafe {
            // Destroying a menu destroys its submenus too: theirs then fails,
            // which is harmless.
            let _ = DestroyMenu(self.handle);
            let _ = DeleteObject(self.background.into());
        }
    }
}

impl Item {
    const TEXT: f32 = 11.5;
    const DETAIL: f32 = 10.0;
    /// Room on the left for the check mark.
    const MARK: f32 = 30.0;

    fn size(&self) -> (f32, f32) {
        let s = self.style;
        if self.kind == Kind::Separator {
            return (0.0, s.px(9.0));
        }
        let width = |text: &str, points: f32| {
            if text.is_empty() {
                0.0
            } else {
                measure(font_for(text, points * s.size, s.dpi, false), text).0 as f32
            }
        };
        let detail = width(&self.detail, Self::DETAIL);
        let gap = if detail > 0.0 { s.px(10.0) } else { 0.0 };
        (
            s.px(Self::MARK) + width(&self.text, Self::TEXT) + gap + detail + s.px(26.0),
            s.px(34.0),
        )
    }

    pub fn draw(&self, w: i32, h: i32, selected: bool) -> Option<Canvas> {
        let s = self.style;
        let t = theme(s.high_contrast);
        let mut c = Canvas::new(w, h)?;
        let all = Rect::new(0.0, 0.0, w as f32, h as f32);
        c.rounded(all.inset(-2.0), 0.0, t.bg);
        if self.kind == Kind::Separator {
            let line = s.px(1.0).max(1.0);
            let y = ((h as f32 - line) / 2.0).round();
            c.rounded(
                Rect::new(s.px(10.0), y, w as f32 - s.px(20.0), line),
                0.0,
                t.line,
            );
            return Some(c);
        }
        if selected {
            let r = Rect::new(s.px(3.0), 0.0, w as f32 - s.px(6.0), h as f32);
            c.rounded(r, s.px(6.0), if s.high_contrast { t.hover } else { t.soft });
        }
        if self.checked {
            c.circle(s.px(16.0), all.cy(), s.px(4.0), t.accent);
        }
        let font = font_for(&self.text, Self::TEXT * s.size, s.dpi, false);
        let line = Rect {
            x: s.px(Self::MARK),
            w: w as f32 - s.px(Self::MARK),
            ..all
        };
        c.text(font, line, t.text, &self.text, Align::Left);
        if !self.detail.is_empty() {
            let x = line.x + measure(font, &self.text).0 as f32 + s.px(10.0);
            let r = Rect {
                x,
                w: w as f32 - x,
                ..all
            };
            let small = font_for(&self.detail, Self::DETAIL * s.size, s.dpi, false);
            c.text(small, r, t.dim, &self.detail, Align::Left);
        }
        if self.kind == Kind::Submenu {
            let half = s.px(4.0);
            c.pointer_right(w as f32 - s.px(12.0), all.cy(), half, s.px(5.0), t.dim);
        }
        Some(c)
    }
}

/// `WM_MEASUREITEM`. Returns false if it is not about our menu.
///
/// # Safety
/// `lparam` must come from that message.
pub(crate) unsafe fn on_measure(lparam: LPARAM) -> bool {
    let Some(m) = (unsafe { (lparam.0 as *mut MEASUREITEMSTRUCT).as_mut() }) else {
        return false;
    };
    if m.CtlType != ODT_MENU || m.itemData == 0 {
        return false;
    }
    let item = unsafe { &*(m.itemData as *const Item) };
    let (w, h) = item.size();
    m.itemWidth = w.ceil() as u32;
    m.itemHeight = h.ceil() as u32;
    true
}

/// `WM_DRAWITEM`. Returns false if it is not about our menu.
///
/// # Safety
/// `lparam` must come from that message.
pub(crate) unsafe fn on_draw(lparam: LPARAM) -> bool {
    let Some(d) = (unsafe { (lparam.0 as *const DRAWITEMSTRUCT).as_ref() }) else {
        return false;
    };
    if d.CtlType != ODT_MENU || d.itemData == 0 {
        return false;
    }
    let item = unsafe { &*(d.itemData as *const Item) };
    let (hdc, r): (HDC, RECT) = (d.hDC, d.rcItem);
    let selected = d.itemState.0 & ODS_SELECTED.0 != 0;
    if let Some(c) = item.draw(r.right - r.left, r.bottom - r.top, selected) {
        c.copy_to(hdc, r.left, r.top);
        // Keeps Windows from drawing its own submenu arrow over ours.
        unsafe {
            ExcludeClipRect(hdc, r.left, r.top, r.right, r.bottom);
        }
    }
    true
}

/// A picture of a menu, for `shots`.
#[cfg(feature = "shots")]
pub(crate) fn picture(menu: &Menu) -> Option<Canvas> {
    let w = menu.items.iter().map(|i| i.size().0).fold(0.0, f32::max) as i32 + 16;
    let h: f32 = menu.items.iter().map(|i| i.size().1).sum();
    let mut all = Canvas::new(w, h as i32)?;
    let mut y = 0;
    for (i, item) in menu.items.iter().enumerate() {
        let h = item.size().1 as i32;
        item.draw(w, h, i == 0)?.copy_onto(&mut all, 0, y);
        y += h;
    }
    Some(all)
}
