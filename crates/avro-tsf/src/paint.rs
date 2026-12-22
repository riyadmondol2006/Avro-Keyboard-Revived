//! A small canvas for our own windows (floating bar, suggestions, signs).
//!
//! GDI alone gives jagged corners and no soft shadows, so shapes are drawn
//! here pixel by pixel with smooth edges into a bitmap with transparency,
//! which Windows then puts on the screen (`UpdateLayeredWindow`, on every
//! version since 2000). Text still comes from GDI, because Uniscribe shapes
//! Bangla correctly. Nothing here needs more than user32 and gdi32.

use std::cell::RefCell;
use std::collections::HashMap;

use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};

/// A colour with opacity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}

/// `0xRRGGBB`, opaque.
pub const fn hex(c: u32) -> Color {
    Color {
        r: (c >> 16) as u8,
        g: (c >> 8) as u8,
        b: c as u8,
        a: 1.0,
    }
}

impl Color {
    pub const fn alpha(self, a: f32) -> Color {
        Color { a, ..self }
    }

    /// The colour `t` (0..1) of the way from `self` to `to`.
    pub fn mix(self, to: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Color {
            r: m(self.r, to.r),
            g: m(self.g, to.g),
            b: m(self.b, to.b),
            a: self.a + (to.a - self.a) * t,
        }
    }
}

/// A rectangle in (fractional) pixels.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }
    pub fn inset(self, d: f32) -> Rect {
        Rect::new(self.x + d, self.y + d, self.w - 2.0 * d, self.h - 2.0 * d)
    }
    pub fn right(self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }
    pub fn cx(self) -> f32 {
        self.x + self.w / 2.0
    }
    pub fn cy(self) -> f32 {
        self.y + self.h / 2.0
    }
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
}

/// Distance from a point to the edge of a rounded rectangle (negative
/// inside).
fn rounded_distance(px: f32, py: f32, r: Rect, radius: f32) -> f32 {
    let radius = radius.min(r.w / 2.0).min(r.h / 2.0);
    let qx = (px - r.cx()).abs() - (r.w / 2.0 - radius);
    let qy = (py - r.cy()).abs() - (r.h / 2.0 - radius);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - radius
}

/// A 32-bit bitmap selected into its own device context.
struct Dib {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    w: i32,
    h: i32,
}

impl Dib {
    fn new(w: i32, h: i32) -> Option<Dib> {
        let (w, h) = (w.max(1), h.max(1));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                // Negative: the first row is the top one.
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            let dc = CreateCompatibleDC(None);
            let mut bits = std::ptr::null_mut();
            match CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
                Ok(bitmap) if !bits.is_null() => Some(Dib {
                    dc,
                    bitmap,
                    old: SelectObject(dc, bitmap.into()),
                    bits: bits as *mut u32,
                    w,
                    h,
                }),
                _ => {
                    let _ = DeleteDC(dc);
                    None
                }
            }
        }
    }

    /// The pixels. GDI must have finished drawing (`GdiFlush`).
    fn pixels(&mut self) -> &mut [u32] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.w * self.h) as usize) }
    }
}

impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

pub struct Canvas {
    dib: Dib,
}

impl Canvas {
    /// A fully transparent canvas.
    pub fn new(w: i32, h: i32) -> Option<Canvas> {
        Dib::new(w, h).map(|dib| Canvas { dib })
    }

    pub fn size(&self) -> (i32, i32) {
        (self.dib.w, self.dib.h)
    }

    fn blend(px: &mut u32, c: Color, coverage: f32) {
        let a = c.a * coverage;
        if a <= 0.0 {
            return;
        }
        // Pixels are stored multiplied by their opacity, as Windows wants.
        let keep = 1.0 - a;
        let ch = |shift: u32, v: f32| {
            let old = ((*px >> shift) & 0xff) as f32;
            ((v * a + old * keep).round() as u32).min(255) << shift
        };
        *px = ch(24, 255.0) | ch(16, c.r as f32) | ch(8, c.g as f32) | ch(0, c.b as f32);
    }

    /// Paint every pixel of `area` with the opacity `coverage` gives for its
    /// centre.
    fn shade(&mut self, area: Rect, color: Color, coverage: impl Fn(f32, f32) -> f32) {
        let (w, h) = (self.dib.w, self.dib.h);
        let x0 = (area.x.floor() as i32).clamp(0, w);
        let x1 = (area.right().ceil() as i32).clamp(0, w);
        let y0 = (area.y.floor() as i32).clamp(0, h);
        let y1 = (area.bottom().ceil() as i32).clamp(0, h);
        let pixels = self.dib.pixels();
        for y in y0..y1 {
            let row = (y * w) as usize;
            for x in x0..x1 {
                let k = coverage(x as f32 + 0.5, y as f32 + 0.5);
                if k > 0.0 {
                    Self::blend(&mut pixels[row + x as usize], color, k.min(1.0));
                }
            }
        }
    }

    pub fn rounded(&mut self, r: Rect, radius: f32, color: Color) {
        self.shade(r.inset(-1.0), color, |x, y| {
            0.5 - rounded_distance(x, y, r, radius)
        });
    }

    /// An outline just inside `r`.
    pub fn outline(&mut self, r: Rect, radius: f32, width: f32, color: Color) {
        self.shade(r.inset(-1.0), color, |x, y| {
            let d = rounded_distance(x, y, r, radius);
            (0.5 - d).min(d + width + 0.5)
        });
    }

    /// A soft shadow of a rounded rectangle, `drop` pixels lower.
    pub fn shadow(&mut self, r: Rect, radius: f32, blur: f32, drop: f32, color: Color) {
        let r = Rect { y: r.y + drop, ..r };
        self.shade(r.inset(-blur), color, |x, y| {
            let t = (0.5 - rounded_distance(x, y, r, radius) / (2.0 * blur)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        });
    }

    pub fn circle(&mut self, cx: f32, cy: f32, radius: f32, color: Color) {
        let area = Rect::new(cx - radius, cy - radius, 2.0 * radius, 2.0 * radius);
        self.shade(area.inset(-1.0), color, |x, y| {
            radius + 0.5 - (x - cx).hypot(y - cy)
        });
    }

    /// A gear: a ring with eight teeth.
    pub fn gear(&mut self, cx: f32, cy: f32, radius: f32, color: Color) {
        let area = Rect::new(cx - radius, cy - radius, 2.0 * radius, 2.0 * radius);
        let (body, hole, stroke) = (radius * 0.72, radius * 0.30, radius * 0.17);
        self.shade(area.inset(-1.0), color, |x, y| {
            let (dx, dy) = (x - cx, y - cy);
            let dist = dx.hypot(dy);
            // The outer edge: a circle that swells into eight rounded teeth.
            let wave = (dy.atan2(dx) * 8.0).cos();
            let edge = body + (radius - body) * (0.5 + wave * 1.6).clamp(0.0, 1.0);
            let outer = (edge - dist + 0.5).clamp(0.0, 1.0);
            let rim = (dist - (body - stroke) + 0.5).clamp(0.0, 1.0);
            let hub = (stroke / 2.0 + 0.5 - (dist - hole).abs()).clamp(0.0, 1.0);
            outer * rim.max(hub)
        });
    }

    /// A solid triangle pointing up (`up`) or down, for speech bubbles.
    pub fn pointer(&mut self, cx: f32, tip: f32, half: f32, height: f32, up: bool, color: Color) {
        let top = if up { tip } else { tip - height };
        let area = Rect::new(cx - half, top, 2.0 * half, height);
        self.shade(area, color, |x, y| {
            let from_tip = if up { y - tip } else { tip - y };
            (half * from_tip / height - (x - cx).abs() + 0.5).clamp(0.0, 1.0)
        });
    }

    /// A solid triangle pointing right, for "more here".
    pub fn pointer_right(&mut self, tip: f32, cy: f32, half: f32, length: f32, color: Color) {
        let area = Rect::new(tip - length, cy - half, length, 2.0 * half);
        self.shade(area, color, |x, y| {
            (half * (tip - x) / length - (y - cy).abs() + 0.5).clamp(0.0, 1.0)
        });
    }

    /// One line of text in `r`, centred vertically by what the eye sees (the
    /// letters, not the font's line height, which differs a lot between
    /// Bangla and Latin fonts).
    pub fn text(&mut self, font: HFONT, r: Rect, color: Color, text: &str, align: Align) {
        let (tw, th) = measure(font, text);
        let Some(mut t) = Dib::new(tw + 4, th) else {
            return;
        };
        draw_white(&t, font, text, 2);
        let (ink_top, ink_bottom) = ink(font, text);
        let x = match align {
            Align::Left => r.x,
            Align::Center => r.cx() - tw as f32 / 2.0,
        }
        .round() as i32
            - 2;
        let y = (r.cy() - (ink_top + ink_bottom) as f32 / 2.0).round() as i32;
        // Nothing is drawn outside `r` to the right (long words).
        let limit = (r.right().ceil() as i32 + 1).min(self.dib.w);
        let (w, h) = (self.dib.w, self.dib.h);
        let (sw, sh) = (t.w, t.h);
        let source = t.pixels();
        let pixels = self.dib.pixels();
        for sy in 0..sh {
            let dy = y + sy;
            if dy < 0 || dy >= h {
                continue;
            }
            for sx in 0..sw {
                let dx = x + sx;
                if dx < 0 || dx >= limit {
                    continue;
                }
                let v = coverage_of(source[(sy * sw + sx) as usize]);
                if v > 0.0 {
                    Self::blend(&mut pixels[(dy * w + dx) as usize], color, v);
                }
            }
        }
    }

    /// Put the canvas on the screen as the whole content of `hwnd` (which
    /// must have `WS_EX_LAYERED`), sizing the window to fit. `at` moves it
    /// there; `None` leaves it where it is.
    pub fn present(&mut self, hwnd: HWND, at: Option<(i32, i32)>) {
        let at = at.map(|(x, y)| POINT { x, y });
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        unsafe {
            let _ = GdiFlush();
            let r = UpdateLayeredWindow(
                hwnd,
                None,
                at.as_ref().map(|p| p as *const _),
                Some(&SIZE {
                    cx: self.dib.w,
                    cy: self.dib.h,
                }),
                Some(self.dib.dc),
                Some(&POINT { x: 0, y: 0 }),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
            if let Err(e) = r {
                log::debug!("could not draw the window: {e}");
            }
        }
    }

    /// Copy a canvas without see-through parts into a GDI drawing.
    pub fn copy_to(&self, hdc: HDC, x: i32, y: i32) {
        unsafe {
            let _ = GdiFlush();
            let _ = BitBlt(
                hdc,
                x,
                y,
                self.dib.w,
                self.dib.h,
                Some(self.dib.dc),
                0,
                0,
                SRCCOPY,
            );
        }
    }

    #[cfg(feature = "shots")]
    pub fn copy_onto(&self, other: &mut Canvas, x: i32, y: i32) {
        self.copy_to(other.dib.dc, x, y);
        unsafe {
            let _ = GdiFlush();
        }
    }

    /// Size and pixels (multiplied by their opacity), for tests and
    /// pictures.
    #[cfg(feature = "shots")]
    pub fn image(&mut self) -> (i32, i32, Vec<u32>) {
        let (w, h) = (self.dib.w, self.dib.h);
        (w, h, self.dib.pixels().to_vec())
    }
}

/// How much of a pixel white-on-black text covers. GDI draws light text a
/// little thin; a slight lift keeps small dark letters readable.
fn coverage_of(px: u32) -> f32 {
    let sum = (px & 0xff) + ((px >> 8) & 0xff) + ((px >> 16) & 0xff);
    if sum == 0 {
        0.0
    } else {
        (sum as f32 / 765.0).powf(0.85)
    }
}

fn draw_white(t: &Dib, font: HFONT, text: &str, x: i32) {
    let mut s: Vec<u16> = text.encode_utf16().collect();
    let mut rc = RECT {
        left: x,
        top: 0,
        right: t.w,
        bottom: t.h,
    };
    unsafe {
        let old = SelectObject(t.dc, font.into());
        SetTextColor(t.dc, COLORREF(0x00ff_ffff));
        SetBkMode(t.dc, TRANSPARENT);
        DrawTextW(
            t.dc,
            &mut s,
            &mut rc,
            DT_LEFT | DT_TOP | DT_SINGLELINE | DT_NOPREFIX | DT_NOCLIP,
        );
        SelectObject(t.dc, old);
        let _ = GdiFlush();
    }
}

/// Width and line height of a line of text.
pub fn measure(font: HFONT, text: &str) -> (i32, i32) {
    let mut s: Vec<u16> = text.encode_utf16().collect();
    let mut rc = RECT::default();
    unsafe {
        let dc = GetDC(None);
        let old = SelectObject(dc, font.into());
        DrawTextW(
            dc,
            &mut s,
            &mut rc,
            DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
        );
        SelectObject(dc, old);
        ReleaseDC(None, dc);
    }
    (rc.right, rc.bottom)
}

thread_local! {
    static INK: RefCell<HashMap<(isize, bool), (i32, i32)>> = RefCell::new(HashMap::new());
}

/// Top and bottom of plain letters in a line of this font: from the bar on
/// top of Bangla letters (or the top of a capital) down to the baseline.
/// Tails and marks are left out, so words with and without them line up.
fn ink(font: HFONT, text: &str) -> (i32, i32) {
    let bangla = text.chars().any(|c| ('\u{980}'..='\u{9FF}').contains(&c));
    let key = (font.0 as isize, bangla);
    if let Some(v) = INK.with(|i| i.borrow().get(&key).copied()) {
        return v;
    }
    let sample = if bangla { "বাল" } else { "H" };
    let (w, h) = measure(font, sample);
    let found = Dib::new(w + 4, h).map(|mut t| {
        draw_white(&t, font, sample, 2);
        let w = t.w as usize;
        let rows: Vec<bool> = t
            .pixels()
            .chunks(w)
            .map(|row| row.iter().any(|p| coverage_of(*p) > 0.4))
            .collect();
        let top = rows.iter().position(|r| *r).unwrap_or(0) as i32;
        let bottom = rows.iter().rposition(|r| *r).map_or(h, |i| i as i32 + 1);
        (top, bottom)
    });
    let v = found.unwrap_or((0, h));
    INK.with(|i| i.borrow_mut().insert(key, v));
    v
}
