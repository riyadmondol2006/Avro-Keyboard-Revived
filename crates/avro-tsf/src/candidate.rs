//! The suggestion list and the big "বাংলা / English" sign.
//!
//! Drawn on our own [`Canvas`] (smooth corners, soft shadow). The windows
//! never take focus (`WS_EX_NOACTIVATE`, `MA_NOACTIVATE`), and they live on
//! the application's own UI thread like the rest of the text service.

use std::cell::RefCell;
use std::sync::{Once, OnceLock};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::PCWSTR;

use crate::paint::{Align, Canvas, Color, Rect, hex, measure};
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

/// The colours of all our small windows.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Theme {
    pub bg: Color,
    pub text: Color,
    pub dim: Color,
    /// Marks that are not text.
    pub faint: Color,
    /// The hairline around a window.
    pub line: Color,
    /// Bangla / the chosen suggestion.
    pub accent: Color,
    pub on_accent: Color,
    /// English is on.
    pub neutral: Color,
    pub on_neutral: Color,
    /// Quiet fill behind a group of buttons, and hovered buttons.
    pub soft: Color,
    pub hover: Color,
    pub warn_bg: Color,
    pub warn_text: Color,
    pub shadow: Color,
}

pub(crate) const fn theme(high_contrast: bool) -> Theme {
    if high_contrast {
        Theme {
            bg: hex(0x000000),
            text: hex(0xFFFFFF),
            dim: hex(0xFFFFFF),
            faint: hex(0xFFFFFF),
            line: hex(0xFFFFFF),
            accent: hex(0xFFE500),
            on_accent: hex(0x000000),
            neutral: hex(0xFFFFFF),
            on_neutral: hex(0x000000),
            soft: hex(0x000000),
            hover: hex(0x333333),
            warn_bg: hex(0x000000),
            warn_text: hex(0xFFE500),
            shadow: hex(0x000000).alpha(0.0),
        }
    } else {
        Theme {
            bg: hex(0xFFFFFF),
            text: hex(0x1C2522),
            dim: hex(0x5B6864),
            faint: hex(0xAEB8B4),
            line: hex(0x10201A).alpha(0.16),
            accent: hex(0x0B7A55),
            on_accent: hex(0xFFFFFF),
            neutral: hex(0x3E4A46),
            on_neutral: hex(0xFFFFFF),
            soft: hex(0xECF0EE),
            hover: hex(0xDCE3E0),
            warn_bg: hex(0xFFEFC7),
            warn_text: hex(0x774700),
            shadow: hex(0x0A1712).alpha(0.30),
        }
    }
}

/// Room around a window for its shadow, at 96 dpi.
pub(crate) const SHADOW: f32 = 12.0;

/// The shadow, hairline and background shared by our windows. `r` is the
/// visible window inside the canvas, `room` the space around it at 96 dpi.
pub(crate) fn window_body(
    c: &mut Canvas,
    r: Rect,
    radius: f32,
    scale: f32,
    room: f32,
    bg: Color,
    t: &Theme,
) {
    if t.shadow.a > 0.0 {
        let blur = room * 0.75 * scale;
        c.shadow(r, radius, blur, room * 0.2 * scale, t.shadow);
    }
    let line = if t.line.a < 1.0 { scale } else { 2.0 * scale };
    // The hairline sits just outside the background.
    c.rounded(r.inset(-line), radius + line, t.line);
    c.rounded(r, radius, bg);
}

type ClickHandler = Box<dyn Fn(usize)>;

#[derive(Default)]
struct State {
    /// First suggestion row (window coordinates) and the row height.
    rows: Rect,
    row_h: f32,
    count: usize,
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
        for (class, proc) in [
            (
                CANDIDATE_CLASS,
                candidate_proc as unsafe extern "system" fn(_, _, _, _) -> _,
            ),
            (BANNER_CLASS, banner_proc),
        ] {
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_IME,
                lpfnWndProc: Some(proc),
                hInstance: hinst,
                hCursor: cursor,
                lpszClassName: class,
                ..Default::default()
            };
            RegisterClassExW(&wc);
        }
    });
}

fn create_popup(class: PCWSTR) -> Option<HWND> {
    register_classes();
    unsafe {
        CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED,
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

fn create_font(height: i32, face: &str, bold: bool) -> HFONT {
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
            // Grey smoothing: the canvas needs one opacity per pixel, and
            // coloured (ClearType) edges look dirty on see-through windows.
            ANTIALIASED_QUALITY,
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

/// The font for `text`: the Bangla face if it has Bangla letters.
pub(crate) fn font_for(text: &str, points: f32, dpi: i32, bold: bool) -> HFONT {
    let bangla = text.chars().any(|c| ('\u{980}'..='\u{9FF}').contains(&c));
    make_font(points, dpi, bangla, bold)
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

/// The suggestion list, ready to draw.
pub(crate) struct List<'a> {
    pub roman: &'a str,
    pub items: &'a [String],
    pub selected: usize,
}

/// Draw the list. Returns the canvas, the first row's rectangle and the row
/// height.
pub(crate) fn draw_list(l: &List, style: &Style, dpi: i32) -> Option<(Canvas, Rect, f32)> {
    let t = theme(style.high_contrast);
    let scale = dpi as f32 / 96.0;
    let px = |v: f32| (v * scale).round();
    let small = (style.points * 0.62).max(9.5);
    let em = style.points * dpi as f32 / 72.0;

    let margin = px(SHADOW);
    let pad = px(5.0);
    let text_pad = px(11.0);
    let row_h = (em * 1.62).round();
    // What was typed, small, above the list.
    let typed = style.show_typed_letters && !l.roman.is_empty();
    let small_h = (small * dpi as f32 / 72.0 * 1.9).round();
    let head = if typed { small_h } else { 0.0 };
    // One quiet line under the list: how to choose, or the Caps Lock warning.
    let foot_text = if style.caps_lock {
        caps_text(style.bangla_ui)
    } else {
        hint_text(style.bangla_ui)
    };
    let foot = small_h + px(3.0);
    // The arrow keys are drawn: not every font has them.
    let arrows = if style.caps_lock { 0.0 } else { px(26.0) };

    let mut text_w = px(120.0);
    for it in l.items {
        text_w = text_w.max(measure(font_for(it, style.points, dpi, true), it).0 as f32);
    }
    text_w =
        text_w.max(measure(font_for(foot_text, small, dpi, false), foot_text).0 as f32 + arrows);
    if typed {
        text_w = text_w.max(measure(font_for(l.roman, small, dpi, false), l.roman).0 as f32);
    }
    let w = (text_w + 2.0 * text_pad + 2.0 * pad).ceil();
    let rows_h = row_h * l.items.len() as f32;
    let h = pad + head + rows_h + foot + pad;

    let mut c = Canvas::new((w + 2.0 * margin) as i32, (h + 2.0 * margin) as i32)?;
    let body = Rect::new(margin, margin, w, h);
    window_body(&mut c, body, px(10.0), scale, SHADOW, t.bg, &t);

    let left = margin + pad;
    let inner = w - 2.0 * pad;
    if typed {
        let r = Rect::new(left + text_pad, margin + pad, inner - 2.0 * text_pad, head);
        c.text(
            font_for(l.roman, small, dpi, false),
            r,
            t.dim,
            l.roman,
            Align::Left,
        );
    }
    let first = Rect::new(left, margin + pad + head, inner, row_h);
    for (i, item) in l.items.iter().enumerate() {
        let row = Rect::new(left, first.y + i as f32 * row_h, inner, row_h);
        let chosen = i == l.selected;
        if chosen {
            c.rounded(row, px(7.0), t.accent);
        }
        c.text(
            font_for(item, style.points, dpi, chosen),
            Rect::new(row.x + text_pad, row.y, row.w - 2.0 * text_pad, row.h),
            if chosen { t.on_accent } else { t.text },
            item,
            Align::Left,
        );
    }
    let foot_top = first.y + rows_h + px(3.0);
    let foot_row = Rect::new(left, foot_top, inner, foot - px(3.0));
    if style.caps_lock {
        c.rounded(foot_row, px(6.0), t.warn_bg);
    } else {
        let (x, half) = (foot_row.x + text_pad, 4.0 * scale);
        let height = 5.5 * scale;
        let (top, bottom) = (foot_row.cy() - height / 2.0, foot_row.cy() + height / 2.0);
        c.pointer(x + half, top, half, height, true, t.dim);
        c.pointer(x + 3.4 * half, bottom, half, height, false, t.dim);
    }
    c.text(
        font_for(foot_text, small, dpi, false),
        Rect::new(
            foot_row.x + text_pad + arrows,
            foot_row.y,
            foot_row.w - text_pad - arrows,
            foot_row.h,
        ),
        if style.caps_lock { t.warn_text } else { t.dim },
        foot_text,
        Align::Left,
    );
    Some((c, first, row_h))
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
        let list = List {
            roman,
            items,
            selected: selected.min(items.len() - 1),
        };
        let Some((mut canvas, rows, row_h)) = draw_list(&list, style, dpi) else {
            return;
        };
        with_state(hwnd, |st| {
            st.rows = rows;
            st.row_h = row_h;
            st.count = items.len();
        });
        show_near(hwnd, &mut canvas, &anchor, dpi);
    }
}

/// Put a drawn window next to `anchor` and show it. The shadow's room does
/// not count for the distance.
fn show_near(hwnd: HWND, canvas: &mut Canvas, anchor: &RECT, dpi: i32) {
    let scale = dpi as f32 / 96.0;
    let m = (SHADOW * scale).round() as i32;
    let (w, h) = canvas.size();
    let (x, y) = place(anchor, w - 2 * m, h - 2 * m, (4.0 * scale) as i32);
    canvas.present(hwnd, Some((x - m, y - m)));
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_NOMOVE | SWP_NOSIZE,
        );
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

/// Follows the two drawn arrows.
fn hint_text(bangla: bool) -> &'static str {
    if bangla {
        "বেছে নিন, Space চাপুন"
    } else {
        "choose, then Space"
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
                let x = (lparam.0 & 0xffff) as i16 as f32;
                let y = ((lparam.0 >> 16) & 0xffff) as i16 as f32;
                let target = with_state(hwnd, |st| {
                    let all = Rect {
                        h: st.row_h * st.count as f32,
                        ..st.rows
                    };
                    (st.row_h > 0.0 && all.contains(x, y))
                        .then(|| ((y - st.rows.y) / st.row_h) as usize)
                        .filter(|i| *i < st.count)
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
            WM_ERASEBKGND => LRESULT(1),
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    })
}

/// What a sign says, which decides its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    Bangla,
    English,
    /// Text goes out in the old Bijoy (ANSI) encoding / as Unicode again.
    BijoyOn,
    BijoyOff,
}

impl Sign {
    fn text(self) -> &'static str {
        match self {
            Sign::Bangla => "বাংলা",
            Sign::English => "English",
            Sign::BijoyOn => "বিজয় (ANSI)",
            Sign::BijoyOff => "ইউনিকোড",
        }
    }
}

pub(crate) fn draw_sign(sign: Sign, high_contrast: bool, dpi: i32) -> Option<Canvas> {
    let t = theme(high_contrast);
    let scale = dpi as f32 / 96.0;
    let px = |v: f32| (v * scale).round();
    let text = sign.text();
    let font = font_for(text, 20.0, dpi, true);
    let (tw, _) = measure(font, text);
    let (bg, fg) = match sign {
        Sign::Bangla => (t.accent, t.on_accent),
        Sign::English | Sign::BijoyOff => (t.neutral, t.on_neutral),
        Sign::BijoyOn => (t.warn_bg, t.warn_text),
    };
    let m = px(SHADOW);
    let (w, h) = (tw as f32 + px(44.0), px(52.0));
    let mut c = Canvas::new((w + 2.0 * m) as i32, (h + 2.0 * m) as i32)?;
    let r = Rect::new(m, m, w, h);
    window_body(&mut c, r, px(13.0), scale, SHADOW, bg, &t);
    c.text(font, r, fg, text, Align::Center);
    Some(c)
}

/// A short-lived sign showing what just changed.
pub struct Banner {
    hwnd: HWND,
}

impl Banner {
    pub fn new() -> Option<Self> {
        Some(Self {
            hwnd: create_popup(BANNER_CLASS)?,
        })
    }

    /// Show `sign` near `anchor` for about a second.
    pub fn show(&self, sign: Sign, anchor: RECT, high_contrast: bool) {
        let hwnd = self.hwnd;
        let dpi = dpi(hwnd);
        let Some(mut canvas) = draw_sign(sign, high_contrast, dpi) else {
            return;
        };
        show_near(hwnd, &mut canvas, &anchor, dpi);
        unsafe {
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
