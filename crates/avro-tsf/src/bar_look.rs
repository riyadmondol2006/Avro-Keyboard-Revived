//! How the floating bar looks: where its parts are and how they are drawn.
//!
//! ```text
//!  ┌────────────────────────────────────────┐
//!  │ ⠿ ( [ বাংলা ]   English )   Caps Lock  ⚙ │
//!  └────────────────────────────────────────┘
//! ```
//!
//! One switch with both languages on it, so it says what is on *and* what a
//! click gives. The amber labels are there only when they matter. Nothing
//! here knows about windows or settings; see [`crate::topbar`].

use crate::candidate::{font_for, theme, window_body};
use crate::paint::{Align, Canvas, Rect, measure};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    /// The dots on the left: drag the bar here (a click opens the menu).
    Grip,
    Bangla,
    English,
    /// Caps Lock is on while typing Bangla; a click turns it off.
    Caps,
    /// Old Bijoy (ANSI) text is being written; a click goes back to Unicode.
    Bijoy,
    Menu,
}

/// Every part (tooltip ids are the position here + 1).
pub(crate) const PARTS: [Part; 6] = [
    Part::Grip,
    Part::Bangla,
    Part::English,
    Part::Caps,
    Part::Bijoy,
    Part::Menu,
];

/// Room around the bar for its shadow, at 96 dpi. Small, because clicks
/// there do not reach the window underneath.
const MARGIN: f32 = 8.0;

const CAPS_LABEL: &str = "Caps Lock";
const BIJOY_LABEL: &str = "বিজয়";

/// What the bar shows.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Look {
    pub dpi: i32,
    /// The user's text size (1.0 = normal).
    pub size: f32,
    pub high_contrast: bool,
    /// Where the switch is: 0.0 on বাংলা, 1.0 on English, between them
    /// while it slides.
    pub slide: f32,
    pub caps: bool,
    pub bijoy: bool,
    pub hover: Option<Part>,
    pub pressed: Option<Part>,
}

/// Where everything is, in window pixels.
#[derive(Debug, Clone, Default)]
pub(crate) struct Layout {
    /// The window, including the room for the shadow.
    pub w: i32,
    pub h: i32,
    /// The visible bar.
    pub body: Rect,
    pub parts: Vec<(Part, Rect)>,
    track: Rect,
}

impl Layout {
    pub fn rect(&self, part: Part) -> Option<Rect> {
        self.parts.iter().find(|(p, _)| *p == part).map(|(_, r)| *r)
    }

    /// The part under a point. Points just outside the bar (in its shadow,
    /// or pushed against the top of the screen) count for the nearest part.
    pub fn part_at(&self, x: i32, y: i32) -> Option<Part> {
        let b = self.body;
        let x = (x as f32 + 0.5).clamp(b.x, b.right() - 0.5);
        let y = (y as f32 + 0.5).clamp(b.y, b.bottom() - 0.5);
        self.parts
            .iter()
            .find(|(_, r)| r.contains(x, y))
            .map(|(p, _)| *p)
    }
}

impl Look {
    /// Pixels per unit.
    fn scale(&self) -> f32 {
        self.dpi as f32 / 96.0 * self.size
    }

    fn px(&self, v: f32) -> f32 {
        (v * self.scale()).round()
    }

    pub fn margin(&self) -> f32 {
        self.px(MARGIN)
    }

    fn label_points(&self) -> f32 {
        11.5 * self.size
    }

    fn chip_points(&self) -> f32 {
        9.5 * self.size
    }

    pub fn layout(&self) -> Layout {
        let px = |v: f32| self.px(v);
        let width = |text: &str, points: f32| {
            measure(font_for(text, points, self.dpi, true), text).0 as f32
        };
        let m = self.margin();
        let (bar_h, pad) = (px(38.0), px(4.0));
        let inner = bar_h - 2.0 * pad;
        let segment = (width("বাংলা", self.label_points())
            .max(width("English", self.label_points()))
            + px(22.0))
        .round();

        // Each part reaches the full height of the bar, so there is no dead
        // edge to miss.
        let mut parts = Vec::new();
        let mut add = |part, x: f32, w: f32| parts.push((part, Rect::new(x, m, w, bar_h)));
        let mut x = m;
        add(Part::Grip, x, px(20.0));
        x += px(20.0);
        let track = Rect::new(x, m + pad, 2.0 * segment + px(4.0), inner);
        let half = track.w / 2.0;
        add(Part::Bangla, x, half);
        add(Part::English, x + half, half);
        x = track.right();
        for (on, part, label) in [
            (self.bijoy, Part::Bijoy, BIJOY_LABEL),
            (self.caps, Part::Caps, CAPS_LABEL),
        ] {
            if on {
                let w = (width(label, self.chip_points()) + px(16.0)).round();
                add(part, x, w + px(6.0));
                x += w + px(6.0);
            }
        }
        add(Part::Menu, x, inner + px(4.0) + pad);
        x += inner + px(4.0) + pad;
        Layout {
            w: (x + m) as i32,
            h: (bar_h + 2.0 * m) as i32,
            body: Rect::new(m, m, x - m, bar_h),
            parts,
            track,
        }
    }

    pub fn draw(&self, l: &Layout) -> Option<Canvas> {
        let t = theme(self.high_contrast);
        let scale = self.scale();
        let px = |v: f32| self.px(v);
        let hot = |p: Part| self.hover == Some(p) || self.pressed == Some(p);
        let mut c = Canvas::new(l.w, l.h)?;
        window_body(&mut c, l.body, px(11.0), scale, MARGIN, t.bg, &t);

        // The dots to drag it by.
        if let Some(r) = l.rect(Part::Grip) {
            let color = if hot(Part::Grip) { t.dim } else { t.faint };
            let (cx, cy, gap) = (r.cx() + px(1.0), r.cy(), 5.0 * scale);
            for row in -1..=1 {
                for col in [-0.5, 0.5] {
                    c.circle(cx + col * gap, cy + row as f32 * gap, 1.35 * scale, color);
                }
            }
        }

        // The switch.
        let radius = px(8.0);
        c.rounded(l.track, radius, t.soft);
        if self.high_contrast {
            c.outline(l.track, radius, scale.max(1.0), t.line);
        }
        let groove = px(2.0);
        let half = l.track.w / 2.0;
        let bangla = Rect::new(l.track.x, l.track.y, half, l.track.h);
        let english = Rect {
            x: bangla.x + half,
            ..bangla
        };
        for (part, r, off) in [
            (Part::Bangla, bangla, self.slide),
            (Part::English, english, 1.0 - self.slide),
        ] {
            if hot(part) && off > 0.5 {
                c.rounded(r.inset(groove), radius - groove, t.hover);
            }
        }
        let thumb = Rect {
            x: bangla.x + half * self.slide,
            ..bangla
        }
        .inset(groove);
        c.rounded(thumb, radius - groove, t.accent.mix(t.neutral, self.slide));
        for (r, label, on, on_color) in [
            (bangla, "বাংলা", 1.0 - self.slide, t.on_accent),
            (english, "English", self.slide, t.on_neutral),
        ] {
            c.text(
                font_for(label, self.label_points(), self.dpi, true),
                r,
                t.dim.mix(on_color, on),
                label,
                Align::Center,
            );
        }

        for (part, label) in [(Part::Bijoy, BIJOY_LABEL), (Part::Caps, CAPS_LABEL)] {
            let Some(r) = l.rect(part) else { continue };
            let chip = Rect::new(r.x + px(6.0), r.y + px(8.0), r.w - px(6.0), r.h - px(16.0));
            let bg = if hot(part) {
                t.warn_bg.mix(t.warn_text, 0.14)
            } else {
                t.warn_bg
            };
            c.rounded(chip, chip.h / 2.0, bg);
            if self.high_contrast {
                c.outline(chip, chip.h / 2.0, scale.max(1.0), t.warn_text);
            }
            c.text(
                font_for(label, self.chip_points(), self.dpi, true),
                chip,
                t.warn_text,
                label,
                Align::Center,
            );
        }

        if let Some(r) = l.rect(Part::Menu) {
            let size = l.track.h;
            let b = Rect::new(r.x + px(4.0), l.track.y, size, size);
            if hot(Part::Menu) {
                c.rounded(b, radius, t.hover);
            }
            let color = if hot(Part::Menu) { t.text } else { t.dim };
            c.gear(b.cx(), b.cy(), 8.0 * scale, color);
        }
        Some(c)
    }
}

/// The one-time speech bubble that points at the switch.
pub(crate) struct Bubble<'a> {
    pub title: &'a str,
    pub detail: &'a str,
    pub dpi: i32,
    pub size: f32,
    pub high_contrast: bool,
    /// The bubble is under the bar and points up.
    pub below: bool,
}

pub(crate) struct DrawnBubble {
    pub canvas: Canvas,
    /// The bubble without its arrow and shadow.
    pub body: Rect,
}

impl Bubble<'_> {
    fn scale(&self) -> f32 {
        self.dpi as f32 / 96.0 * self.size
    }

    pub fn arrow_height(&self) -> f32 {
        (8.0 * self.scale()).round()
    }

    /// Size of the body.
    pub fn measure(&self) -> (f32, f32) {
        let px = |v: f32| (v * self.scale()).round();
        let (a, b) = self.fonts();
        let w = measure(a, self.title).0.max(measure(b, self.detail).0) as f32;
        let lines = if self.detail.is_empty() { 26.0 } else { 48.0 };
        (w + px(32.0), px(lines + 18.0))
    }

    fn fonts(
        &self,
    ) -> (
        windows::Win32::Graphics::Gdi::HFONT,
        windows::Win32::Graphics::Gdi::HFONT,
    ) {
        (
            font_for(self.title, 11.5 * self.size, self.dpi, true),
            font_for(self.detail, 10.0 * self.size, self.dpi, false),
        )
    }

    /// `arrow_x`: where the arrow points, from the left of the body.
    pub fn draw(&self, arrow_x: f32) -> Option<DrawnBubble> {
        let t = theme(self.high_contrast);
        let px = |v: f32| (v * self.scale()).round();
        let (w, h) = self.measure();
        let (m, arrow) = (px(12.0), self.arrow_height());
        let mut c = Canvas::new((w + 2.0 * m) as i32, (h + arrow + 2.0 * m) as i32)?;
        let body = Rect::new(m, if self.below { m + arrow } else { m }, w, h);
        let bg = if self.high_contrast { t.bg } else { t.text };
        let fg = if self.high_contrast { t.text } else { t.bg };
        window_body(&mut c, body, px(11.0), self.scale(), 12.0, bg, &t);
        let half = px(9.0);
        let ax = m + arrow_x.clamp(px(11.0) + half, w - px(11.0) - half);
        let tip = if self.below { m } else { body.bottom() + arrow };
        if self.high_contrast {
            c.pointer(ax, tip, half, arrow, self.below, t.line);
        } else {
            // One pixel into the body, so no seam shows.
            let tip = if self.below { tip + 1.0 } else { tip - 1.0 };
            c.pointer(ax, tip, half, arrow, self.below, bg);
        }
        let (title, detail) = self.fonts();
        let line = Rect::new(body.x + px(16.0), body.y + px(9.0), w - px(32.0), px(26.0));
        c.text(title, line, fg, self.title, Align::Left);
        if !self.detail.is_empty() {
            let line = Rect {
                y: line.bottom(),
                h: px(22.0),
                ..line
            };
            c.text(detail, line, fg.alpha(0.82), self.detail, Align::Left);
        }
        Some(DrawnBubble { canvas: c, body })
    }
}
