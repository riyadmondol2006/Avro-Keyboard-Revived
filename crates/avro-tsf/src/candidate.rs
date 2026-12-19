//! The suggestion (candidate) window and the big "বাংলা / English" banner.
//!
//! Plain Win32 + GDI: GDI shapes Bangla correctly through Uniscribe, the
//! windows never take focus (`WS_EX_NOACTIVATE`, `MA_NOACTIVATE`), and they
//! live on the application's own UI thread like the rest of the text
//! service.

use std::cell::RefCell;
use std::sync::{Once, OnceLock};

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::PCWSTR;

use crate::util::{guard_proc, wide_z};

const CANDIDATE_CLASS: PCWSTR = windows_core::w!("AvroRevivedCandidateWindow");
const BANNER_CLASS: PCWSTR = windows_core::w!("AvroRevivedModeBanner");
const BANNER_TIMER: usize = 1;

/// Colours and sizes, from the user's settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    /// Point size of suggestion text.
    pub points: f32,
    pub high_contrast: bool,
    pub show_typed_letters: bool,
    pub bangla_ui: bool,
    /// Caps Lock is on: say so under the suggestions.
    pub caps_lock: bool,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            points: 18.0,
            high_contrast: false,
            show_typed_letters: true,
            bangla_ui: true,
            caps_lock: false,
        }
    }
}

pub(crate) struct Palette {
    pub(crate) bg: COLORREF,
    pub(crate) text: COLORREF,
    pub(crate) dim: COLORREF,
    pub(crate) border: COLORREF,
    pub(crate) sel_bg: COLORREF,
    pub(crate) sel_text: COLORREF,
}

pub(crate) fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF(r as u32 | (g as u32) << 8 | (b as u32) << 16)
}

pub(crate) fn palette(high_contrast: bool) -> Palette {
    if high_contrast {
        Palette {
            bg: rgb(0, 0, 0),
            text: rgb(255, 255, 255),
            dim: rgb(255, 255, 255),
            border: rgb(255, 255, 0),
            sel_bg: rgb(255, 255, 0),
            sel_text: rgb(0, 0, 0),
        }
    } else {
        Palette {
            bg: rgb(255, 255, 255),
            text: rgb(26, 26, 26),
            dim: rgb(84, 98, 94),
            border: rgb(11, 122, 85),
            sel_bg: rgb(11, 122, 85),
            sel_text: rgb(255, 255, 255),
        }
    }
}

type ClickHandler = Box<dyn Fn(usize)>;

#[derive(Default)]
struct State {
    roman: String,
    items: Vec<String>,
    selected: usize,
    style: Style,
    /// y offset of the first suggestion row and the row height (pixels).
    rows_top: i32,
    row_h: i32,
    /// Height of the Caps Lock line (0 when it is not shown).
    caps_h: i32,
    on_click: Option<ClickHandler>,
}

thread_local! {
    static STATES: RefCell<Vec<(isize, Box<State>)>> = const { RefCell::new(Vec::new()) };
}

fn with_state<R>(hwnd: HWND, f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATES.with(|s| {
        let mut s = s.borrow_mut();
        s.iter_mut()
            .find(|(h, _)| *h == hwnd.0 as isize)
            .map(|(_, st)| f(st))
    })
}

fn register_classes() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| unsafe {
        let hinst = crate::dll_instance();
        let cursor = LoadCursorW(None, IDC_ARROW).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DROPSHADOW | CS_HREDRAW | CS_VREDRAW | CS_IME,
            lpfnWndProc: Some(candidate_proc),
            hInstance: hinst,
            hCursor: cursor,
            lpszClassName: CANDIDATE_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        let wc2 = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DROPSHADOW | CS_IME,
            lpfnWndProc: Some(banner_proc),
            hInstance: hinst,
            hCursor: cursor,
            lpszClassName: BANNER_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc2);
    });
}

fn create_popup(class: PCWSTR) -> Option<HWND> {
    register_classes();
    unsafe {
        CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class,
            windows_core::w!(""),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(crate::dll_instance()),
            None,
        )
        .ok()
    }
}

type GetDpiForWindowFn = unsafe extern "system" fn(HWND) -> u32;

/// `GetDpiForWindow` exists only on Windows 10 (1607+): look it up at run
/// time so the DLL still loads on Windows 7 and 8.
fn get_dpi_for_window() -> Option<GetDpiForWindowFn> {
    static F: OnceLock<Option<GetDpiForWindowFn>> = OnceLock::new();
    *F.get_or_init(|| unsafe {
        let user32 = GetModuleHandleW(windows_core::w!("user32.dll")).ok()?;
        let f = GetProcAddress(user32, windows_core::s!("GetDpiForWindow"))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            GetDpiForWindowFn,
        >(f))
    })
}

pub(crate) fn dpi(hwnd: HWND) -> i32 {
    if let Some(f) = get_dpi_for_window() {
        let d = unsafe { f(hwnd) } as i32;
        if d > 0 {
            return d;
        }
    }
    unsafe {
        let hdc = GetDC(Some(hwnd));
        let d = GetDeviceCaps(Some(hdc), LOGPIXELSY);
        ReleaseDC(Some(hwnd), hdc);
        if d > 0 { d } else { 96 }
    }
}

/// Font for Bangla text: "Nirmala UI" (Windows 8+), else "Vrinda"
/// (Windows 7).
pub(crate) fn bangla_face() -> &'static str {
    static FACE: OnceLock<&'static str> = OnceLock::new();
    FACE.get_or_init(|| unsafe {
        let font = create_font(-16, "Nirmala UI", false);
        let hdc = GetDC(None);
        let old = SelectObject(hdc, font.into());
        let mut buf = [0u16; 64];
        GetTextFaceW(hdc, Some(&mut buf));
        SelectObject(hdc, old);
        ReleaseDC(None, hdc);
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let actual = String::from_utf16_lossy(&buf[..len]);
        if actual.eq_ignore_ascii_case("Nirmala UI") {
            "Nirmala UI"
        } else {
            "Vrinda"
        }
    })
}

pub(crate) fn create_font(height: i32, face: &str, bold: bool) -> HFONT {
    let face = wide_z(face);
    unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            if bold {
                FW_SEMIBOLD.0 as i32
            } else {
                FW_NORMAL.0 as i32
            },
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            PCWSTR(face.as_ptr()),
        )
    }
}

thread_local! {
    /// Fonts are created once per size and reused (they are never freed:
    /// only a handful of sizes are ever used).
    static FONTS: RefCell<std::collections::HashMap<(i32, bool, bool), HFONT>> = RefCell::new(Default::default());
}

/// A cached font. `bangla` selects the Bangla face, otherwise Segoe UI.
pub(crate) fn make_font(points: f32, dpi: i32, bangla: bool, bold: bool) -> HFONT {
    // Vrinda (Windows 7) draws Bangla much smaller than Nirmala UI at the
    // same point size.
    let points = if bangla && bangla_face() == "Vrinda" {
        points * 1.15
    } else {
        points
    };
    let height = -((points * dpi as f32 / 72.0).round() as i32);
    FONTS.with(|f| {
        *f.borrow_mut()
            .entry((height, bangla, bold))
            .or_insert_with(|| {
                create_font(
                    height,
                    if bangla { bangla_face() } else { "Segoe UI" },
                    bold,
                )
            })
    })
}

pub(crate) fn text_size(hdc: HDC, font: HFONT, text: &str) -> (i32, i32) {
    let w: Vec<u16> = text.encode_utf16().collect();
    let mut rc = RECT::default();
    unsafe {
        let old = SelectObject(hdc, font.into());
        let mut buf = w.clone();
        DrawTextW(
            hdc,
            &mut buf,
            &mut rc,
            DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
        );
        SelectObject(hdc, old);
    }
    (rc.right - rc.left, rc.bottom - rc.top)
}

pub(crate) fn draw_text(
    hdc: HDC,
    font: HFONT,
    color: COLORREF,
    text: &str,
    rc: &RECT,
    flags: DRAW_TEXT_FORMAT,
) {
    let mut buf: Vec<u16> = text.encode_utf16().collect();
    let mut r = *rc;
    unsafe {
        let old = SelectObject(hdc, font.into());
        SetTextColor(hdc, color);
        SetBkMode(hdc, TRANSPARENT);
        DrawTextW(
            hdc,
            &mut buf,
            &mut r,
            flags | DT_SINGLELINE | DT_NOPREFIX | DT_VCENTER,
        );
        SelectObject(hdc, old);
    }
}

pub(crate) fn fill(hdc: HDC, rc: &RECT, color: COLORREF) {
    unsafe {
        let b = CreateSolidBrush(color);
        FillRect(hdc, rc, b);
        let _ = DeleteObject(b.into());
    }
}

/// Work area of the monitor containing `rc`.
pub(crate) fn work_area(rc: &RECT) -> RECT {
    unsafe {
        let mon = MonitorFromRect(rc, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(mon, &mut mi).as_bool() {
            mi.rcWork
        } else {
            RECT {
                left: 0,
                top: 0,
                right: GetSystemMetrics(SM_CXSCREEN),
                bottom: GetSystemMetrics(SM_CYSCREEN),
            }
        }
    }
}

/// Place a `w`×`h` popup below `anchor` (or above it if there is no room).
fn place(anchor: &RECT, w: i32, h: i32, gap: i32) -> (i32, i32) {
    let wa = work_area(anchor);
    let mut x = anchor.left;
    let mut y = anchor.bottom + gap;
    if y + h > wa.bottom {
        y = anchor.top - h - gap;
    }
    if x + w > wa.right {
        x = wa.right - w;
    }
    x = x.max(wa.left);
    y = y.max(wa.top);
    (x, y)
}

/// The suggestion list window.
pub struct CandidateWindow {
    hwnd: HWND,
}

impl CandidateWindow {
    pub fn new(on_click: ClickHandler) -> Option<Self> {
        let hwnd = create_popup(CANDIDATE_CLASS)?;
        STATES.with(|s| {
            s.borrow_mut().push((
                hwnd.0 as isize,
                Box::new(State {
                    on_click: Some(on_click),
                    ..Default::default()
                }),
            ))
        });
        Some(Self { hwnd })
    }

    pub fn hide(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    /// Show `items` with `selected` highlighted near `anchor` (screen
    /// coordinates of the text being typed).
    pub fn show(
        &self,
        roman: &str,
        items: &[String],
        selected: usize,
        anchor: RECT,
        style: &Style,
    ) {
        if items.is_empty() {
            self.hide();
            return;
        }
        let hwnd = self.hwnd;
        let dpi = dpi(hwnd);
        let scale = dpi as f32 / 96.0;
        let pad = (10.0 * scale) as i32;
        let (w, h, rows_top, row_h, caps_h) = unsafe {
            let hdc = GetDC(Some(hwnd));
            let font = make_font(style.points, dpi, true, false);
            let small = make_font((style.points * 0.7).max(11.0), dpi, false, false);
            let mut max_w = (180.0 * scale) as i32;
            let mut row_h = 0;
            for it in items {
                let (tw, th) = text_size(hdc, font, it);
                max_w = max_w.max(tw);
                row_h = row_h.max(th);
            }
            let row_h = (row_h as f32 * 1.35) as i32 + (4.0 * scale) as i32;
            let mut top = pad / 2;
            if style.show_typed_letters && !roman.is_empty() {
                let (tw, th) = text_size(hdc, small, roman);
                max_w = max_w.max(tw);
                top += th + pad / 2;
            }
            let hint = hint_text(style.bangla_ui);
            let (hw, hh) = text_size(hdc, small, hint);
            max_w = max_w.max(hw);
            let caps_h = if style.caps_lock {
                let caps_font = caps_font(style, dpi);
                let (cw, ch) = text_size(hdc, caps_font, caps_text(style.bangla_ui));
                max_w = max_w.max(cw);
                ch + pad / 3
            } else {
                0
            };
            let h = top + row_h * items.len() as i32 + caps_h + hh + pad;
            ReleaseDC(Some(hwnd), hdc);
            (
                max_w + 2 * pad + (24.0 * scale) as i32,
                h,
                top,
                row_h,
                caps_h,
            )
        };
        with_state(hwnd, |st| {
            st.roman = roman.to_string();
            st.items = items.to_vec();
            st.selected = selected.min(items.len() - 1);
            st.style = *style;
            st.rows_top = rows_top;
            st.row_h = row_h;
            st.caps_h = caps_h;
        });
        let (x, y) = place(&anchor, w, h, (4.0 * scale) as i32);
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            let _ = InvalidateRect(Some(hwnd), None, true);
        }
    }
}

impl Drop for CandidateWindow {
    fn drop(&mut self) {
        let h = self.hwnd.0 as isize;
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
        STATES.with(|s| s.borrow_mut().retain(|(hw, _)| *hw != h));
    }
}

fn caps_text(bangla: bool) -> &'static str {
    if bangla {
        "Caps Lock চালু আছে"
    } else {
        "Caps Lock is on"
    }
}

fn caps_font(style: &Style, dpi: i32) -> HFONT {
    make_font((style.points * 0.7).max(11.0), dpi, style.bangla_ui, true)
}

/// Dark amber on white (readable), yellow in high contrast.
fn caps_color(high_contrast: bool) -> COLORREF {
    if high_contrast {
        rgb(255, 255, 0)
    } else {
        rgb(150, 82, 0)
    }
}

fn hint_text(bangla: bool) -> &'static str {
    if bangla {
        "↑ ↓ বেছে নিন  ·  Space লিখুন"
    } else {
        "↑ ↓ choose  ·  Space accept"
    }
}

unsafe extern "system" fn candidate_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    guard_proc("candidate window", || unsafe {
        match msg {
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_SETCURSOR => {
                if let Ok(c) = LoadCursorW(None, IDC_HAND) {
                    SetCursor(Some(c));
                }
                LRESULT(1)
            }
            WM_LBUTTONUP => {
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                let target = with_state(hwnd, |st| {
                    if st.row_h <= 0 || y < st.rows_top {
                        return None;
                    }
                    let i = ((y - st.rows_top) / st.row_h) as usize;
                    (i < st.items.len()).then_some(i)
                })
                .flatten();
                if let Some(i) = target {
                    // Take the handler out while calling it: the handler may
                    // update (re-enter) this window.
                    let handler = with_state(hwnd, |st| st.on_click.take()).flatten();
                    if let Some(h) = handler {
                        h(i);
                        with_state(hwnd, |st| st.on_click = Some(h));
                    }
                }
                LRESULT(0)
            }
            WM_PAINT => {
                paint_candidates(hwnd);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    })
}

fn paint_candidates(hwnd: HWND) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut rc = RECT::default();
        let _ = GetClientRect(hwnd, &mut rc);
        let mem = CreateCompatibleDC(Some(hdc));
        let bmp = CreateCompatibleBitmap(hdc, rc.right, rc.bottom);
        let old_bmp = SelectObject(mem, bmp.into());
        let dpi = dpi(hwnd);
        let scale = dpi as f32 / 96.0;
        let pad = (10.0 * scale) as i32;
        with_state(hwnd, |st| {
            let pal = palette(st.style.high_contrast);
            fill(mem, &rc, pal.border);
            let bw = (2.0 * scale).max(1.0) as i32;
            let inner = RECT {
                left: bw,
                top: bw,
                right: rc.right - bw,
                bottom: rc.bottom - bw,
            };
            fill(mem, &inner, pal.bg);
            let font = make_font(st.style.points, dpi, true, false);
            let bold = make_font(st.style.points, dpi, true, true);
            let small = make_font((st.style.points * 0.7).max(11.0), dpi, false, false);
            if st.style.show_typed_letters && !st.roman.is_empty() {
                let r = RECT {
                    left: pad,
                    top: pad / 2,
                    right: rc.right - pad,
                    bottom: st.rows_top - pad / 4,
                };
                draw_text(mem, small, pal.dim, &st.roman, &r, DT_LEFT);
            }
            for (i, item) in st.items.iter().enumerate() {
                let top = st.rows_top + i as i32 * st.row_h;
                let row = RECT {
                    left: bw,
                    top,
                    right: rc.right - bw,
                    bottom: top + st.row_h,
                };
                let selected = i == st.selected;
                if selected {
                    fill(mem, &row, pal.sel_bg);
                }
                let tr = RECT { left: pad, ..row };
                let marker = RECT {
                    left: pad / 3,
                    top: row.top,
                    right: pad,
                    bottom: row.bottom,
                };
                if selected {
                    draw_text(mem, small, pal.sel_text, "▸", &marker, DT_LEFT);
                }
                draw_text(
                    mem,
                    if selected { bold } else { font },
                    if selected { pal.sel_text } else { pal.text },
                    item,
                    &RECT {
                        left: tr.left + (8.0 * scale) as i32,
                        ..tr
                    },
                    DT_LEFT,
                );
            }
            let mut hint_top = st.rows_top + st.items.len() as i32 * st.row_h;
            if st.caps_h > 0 {
                let cr = RECT {
                    left: pad,
                    top: hint_top,
                    right: rc.right - pad,
                    bottom: hint_top + st.caps_h,
                };
                draw_text(
                    mem,
                    caps_font(&st.style, dpi),
                    caps_color(st.style.high_contrast),
                    caps_text(st.style.bangla_ui),
                    &cr,
                    DT_LEFT,
                );
                hint_top += st.caps_h;
            }
            let hr = RECT {
                left: pad,
                top: hint_top,
                right: rc.right - pad,
                bottom: rc.bottom - bw,
            };
            draw_text(
                mem,
                small,
                pal.dim,
                hint_text(st.style.bangla_ui),
                &hr,
                DT_LEFT,
            );
        });
        let _ = BitBlt(hdc, 0, 0, rc.right, rc.bottom, Some(mem), 0, 0, SRCCOPY);
        SelectObject(mem, old_bmp);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        let _ = EndPaint(hwnd, &ps);
    }
}

thread_local! {
    static BANNER_TEXT: RefCell<(String, bool)> = const { RefCell::new((String::new(), false)) };
}

/// A short-lived big sign showing the new typing mode.
pub struct Banner {
    hwnd: HWND,
}

impl Banner {
    pub fn new() -> Option<Self> {
        Some(Self {
            hwnd: create_popup(BANNER_CLASS)?,
        })
    }

    /// Show `text` near `anchor` for about a second.
    pub fn show(&self, text: &str, anchor: RECT, high_contrast: bool) {
        BANNER_TEXT.with(|b| *b.borrow_mut() = (text.to_string(), high_contrast));
        let hwnd = self.hwnd;
        let dpi = dpi(hwnd);
        let scale = dpi as f32 / 96.0;
        let (w, h) = unsafe {
            let hdc = GetDC(Some(hwnd));
            let font = make_font(28.0, dpi, true, true);
            let (tw, th) = text_size(hdc, font, text);
            ReleaseDC(Some(hwnd), hdc);
            (tw + (48.0 * scale) as i32, th + (28.0 * scale) as i32)
        };
        let (x, y) = place(&anchor, w, h, (8.0 * scale) as i32);
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            let _ = InvalidateRect(Some(hwnd), None, true);
            SetTimer(Some(hwnd), BANNER_TIMER, 1100, None);
        }
    }
}

impl Drop for Banner {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

unsafe extern "system" fn banner_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    guard_proc("mode banner", || unsafe {
        match msg {
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_TIMER => {
                let _ = KillTimer(Some(hwnd), BANNER_TIMER);
                let _ = ShowWindow(hwnd, SW_HIDE);
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let _ = ShowWindow(hwnd, SW_HIDE);
                LRESULT(0)
            }
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let (text, hc) = BANNER_TEXT.with(|b| b.borrow().clone());
                let pal = palette(hc);
                fill(hdc, &rc, pal.sel_bg);
                let font = make_font(28.0, dpi(hwnd), true, true);
                draw_text(hdc, font, pal.sel_text, &text, &rc, DT_CENTER);
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    })
}

/// Screen rectangle of the caret in the focused window of this thread, if
/// the application uses a system caret.
pub fn caret_rect() -> Option<RECT> {
    unsafe {
        let mut gti = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        let tid = windows::Win32::System::Threading::GetCurrentThreadId();
        GetGUIThreadInfo(tid, &mut gti).ok()?;
        if gti.hwndCaret.0.is_null() {
            return None;
        }
        let mut tl = POINT {
            x: gti.rcCaret.left,
            y: gti.rcCaret.top,
        };
        let mut br = POINT {
            x: gti.rcCaret.right,
            y: gti.rcCaret.bottom,
        };
        let _ = ClientToScreen(gti.hwndCaret, &mut tl);
        let _ = ClientToScreen(gti.hwndCaret, &mut br);
        Some(RECT {
            left: tl.x,
            top: tl.y,
            right: br.x,
            bottom: br.y,
        })
    }
}

/// Centre of the foreground window (last resort for positioning).
pub fn foreground_center() -> RECT {
    unsafe {
        let mut rc = RECT::default();
        let _ = GetWindowRect(GetForegroundWindow(), &mut rc);
        let cx = (rc.left + rc.right) / 2;
        let cy = (rc.top + rc.bottom) / 2;
        RECT {
            left: cx - 60,
            top: cy - 20,
            right: cx + 60,
            bottom: cy,
        }
    }
}
