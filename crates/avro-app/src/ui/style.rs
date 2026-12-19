//! Colours and widget styles.
//!
//! Two palettes: a calm light one (green from the logo) and a high
//! contrast one (white on black, yellow for focus and selection). All text
//! colours have a contrast ratio of at least 4.5:1 against their background
//! (see the test at the bottom).

use iced::widget::{button, container, progress_bar, scrollable, text_input};
use iced::{Background, Border, Color, Shadow, Theme, Vector, color};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colors {
    pub high_contrast: bool,
    /// Window background.
    pub bg: Color,
    /// Cards, inputs, secondary buttons.
    pub surface: Color,
    /// Surface of a hovered or selected card.
    pub surface_selected: Color,
    pub text: Color,
    /// Secondary text (descriptions).
    pub muted: Color,
    /// Borders of inputs, cards and buttons.
    pub border: Color,
    pub primary: Color,
    pub primary_hover: Color,
    pub on_primary: Color,
    /// Focus / hover ring.
    pub focus: Color,
    pub sidebar: Color,
    pub on_sidebar: Color,
    pub sidebar_hover: Color,
    pub sidebar_selected: Color,
    pub on_sidebar_selected: Color,
    pub danger: Color,
    pub on_danger: Color,
    pub ok_bg: Color,
    pub ok_fg: Color,
    pub error_bg: Color,
    pub error_fg: Color,
    pub info_bg: Color,
    pub info_fg: Color,
    pub warn_bg: Color,
    pub warn_fg: Color,
}

impl Colors {
    pub fn new(high_contrast: bool) -> Self {
        if high_contrast {
            Self::HIGH_CONTRAST
        } else {
            Self::LIGHT
        }
    }

    pub const LIGHT: Colors = Colors {
        high_contrast: false,
        bg: color!(0xF4F1EA),
        surface: color!(0xFFFFFF),
        surface_selected: color!(0xE3F1EA),
        text: color!(0x1A1A1A),
        muted: color!(0x45474A),
        border: color!(0x6B6F73),
        primary: color!(0x0B6B4F),
        primary_hover: color!(0x084F3A),
        on_primary: color!(0xFFFFFF),
        focus: color!(0x0B6B4F),
        sidebar: color!(0x0B5D45),
        on_sidebar: color!(0xFFFFFF),
        sidebar_hover: color!(0x0E7556),
        sidebar_selected: color!(0xFFFFFF),
        on_sidebar_selected: color!(0x0B4A37),
        danger: color!(0xB42318),
        on_danger: color!(0xFFFFFF),
        ok_bg: color!(0xE3F4EA),
        ok_fg: color!(0x0B4A37),
        error_bg: color!(0xFDECEA),
        error_fg: color!(0x8A1C12),
        info_bg: color!(0xE8EEF7),
        info_fg: color!(0x1D3557),
        warn_bg: color!(0xFFF4D6),
        warn_fg: color!(0x5C3D00),
    };

    pub const HIGH_CONTRAST: Colors = Colors {
        high_contrast: true,
        bg: color!(0x000000),
        surface: color!(0x000000),
        surface_selected: color!(0x1F1F00),
        text: color!(0xFFFFFF),
        muted: color!(0xFFFFFF),
        border: color!(0xFFFFFF),
        primary: color!(0xFFE500),
        primary_hover: color!(0xFFFFFF),
        on_primary: color!(0x000000),
        focus: color!(0xFFE500),
        sidebar: color!(0x000000),
        on_sidebar: color!(0xFFFFFF),
        sidebar_hover: color!(0x262626),
        sidebar_selected: color!(0xFFE500),
        on_sidebar_selected: color!(0x000000),
        danger: color!(0xFFFFFF),
        on_danger: color!(0x000000),
        ok_bg: color!(0x000000),
        ok_fg: color!(0xFFFFFF),
        error_bg: color!(0x000000),
        error_fg: color!(0xFFFFFF),
        info_bg: color!(0x000000),
        info_fg: color!(0xFFFFFF),
        warn_bg: color!(0x000000),
        warn_fg: color!(0xFFFFFF),
    };

    /// Border width of cards, inputs and secondary buttons.
    fn line(&self) -> f32 {
        if self.high_contrast { 2.0 } else { 1.5 }
    }

    /// The iced theme behind our custom styles (used for defaults such as
    /// text selection and scrollbars).
    pub fn theme(&self) -> Theme {
        Theme::custom(
            if self.high_contrast {
                "Avro high contrast"
            } else {
                "Avro"
            },
            iced::theme::Palette {
                background: self.bg,
                text: self.text,
                primary: self.primary,
                success: self.ok_fg,
                warning: self.warn_fg,
                danger: self.danger,
            },
        )
    }
}

pub const RADIUS: f32 = 10.0;

fn border(color: Color, width: f32, radius: f32) -> Border {
    Border {
        color,
        width,
        radius: radius.into(),
    }
}

// ---------------------------------------------------------------- containers

pub fn page(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.bg.into()),
        text_color: Some(c.text),
        ..Default::default()
    }
}

pub fn sidebar(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.sidebar.into()),
        text_color: Some(c.on_sidebar),
        border: if c.high_contrast {
            border(c.border, 0.0, 0.0)
        } else {
            Border::default()
        },
        ..Default::default()
    }
}

pub fn card(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.surface.into()),
        text_color: Some(c.text),
        border: border(
            if c.high_contrast {
                c.border
            } else {
                color!(0xD5D1C8)
            },
            c.line(),
            RADIUS,
        ),
        shadow: if c.high_contrast {
            Shadow::default()
        } else {
            Shadow {
                color: Color {
                    a: 0.06,
                    ..Color::BLACK
                },
                offset: Vector::new(0.0, 1.0),
                blur_radius: 3.0,
            }
        },
        ..Default::default()
    }
}

/// The big box that shows the Bangla result in the practice page.
pub fn output_box(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.surface.into()),
        text_color: Some(c.text),
        border: border(c.primary, if c.high_contrast { 3.0 } else { 2.0 }, RADIUS),
        ..Default::default()
    }
}

/// A mock of the suggestion window (look page preview).
pub fn candidate_window(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.surface.into()),
        text_color: Some(c.text),
        border: border(c.border, c.line(), 6.0),
        shadow: if c.high_contrast {
            Shadow::default()
        } else {
            Shadow {
                color: Color {
                    a: 0.18,
                    ..Color::BLACK
                },
                offset: Vector::new(0.0, 3.0),
                blur_radius: 10.0,
            }
        },
        ..Default::default()
    }
}

pub fn candidate_selected(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.primary.into()),
        text_color: Some(c.on_primary),
        border: border(c.primary, 0.0, 4.0),
        ..Default::default()
    }
}

/// The big status card on the home page: a thick border in the colour of
/// the status (the icon and the title say the same in words and shape).
pub fn status_card(c: Colors, kind: NoticeKind) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.surface.into()),
        text_color: Some(c.text),
        border: border(
            status_colors(c, kind).0,
            if c.high_contrast { 4.0 } else { 3.0 },
            RADIUS * 1.4,
        ),
        ..Default::default()
    }
}

/// (circle colour, glyph colour) of the round status icons.
pub fn status_colors(c: Colors, kind: NoticeKind) -> (Color, Color) {
    if c.high_contrast {
        return match kind {
            NoticeKind::Ok => (c.focus, c.on_primary),
            _ => (c.text, c.bg),
        };
    }
    match kind {
        NoticeKind::Ok => (c.primary, c.on_primary),
        NoticeKind::Warning => (color!(0xA15C00), color!(0xFFFFFF)),
        NoticeKind::Error => (c.danger, c.on_danger),
        NoticeKind::Info => (c.info_fg, color!(0xFFFFFF)),
    }
}

/// A key of the keyboard: the dark lower edge (outer box)...
pub fn keycap_edge(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(
            if c.high_contrast {
                c.text
            } else {
                color!(0x8A8E93)
            }
            .into(),
        ),
        border: border(Color::TRANSPARENT, 0.0, 9.0),
        ..Default::default()
    }
}

/// ...and its face, with the key name on it.
pub fn keycap_face(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(
            if c.high_contrast {
                c.bg
            } else {
                color!(0xFBFAF7)
            }
            .into(),
        ),
        text_color: Some(c.text),
        border: border(
            if c.high_contrast {
                c.text
            } else {
                color!(0x6B6F73)
            },
            2.0,
            9.0,
        ),
        ..Default::default()
    }
}

/// The letters to type in a lesson.
pub fn target_box(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.surface_selected.into()),
        text_color: Some(c.text),
        border: border(c.primary, if c.high_contrast { 3.0 } else { 2.0 }, RADIUS),
        ..Default::default()
    }
}

/// White frame around a keyboard picture (white in both themes, so the
/// picture's own white background looks intended).
pub fn picture_frame(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Color::WHITE.into()),
        border: border(c.border, c.line(), RADIUS),
        ..Default::default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Ok,
    Error,
    Info,
    Warning,
}

pub fn notice(c: Colors, kind: NoticeKind) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let (bg, fg) = match kind {
            NoticeKind::Ok => (c.ok_bg, c.ok_fg),
            NoticeKind::Error => (c.error_bg, c.error_fg),
            NoticeKind::Info => (c.info_bg, c.info_fg),
            NoticeKind::Warning => (c.warn_bg, c.warn_fg),
        };
        // A thick left-hand bar in the text colour makes the notice stand out
        // without relying on colour alone (the label word says what it is).
        container::Style {
            background: Some(bg.into()),
            text_color: Some(fg),
            border: border(fg, if c.high_contrast { 3.0 } else { 2.0 }, RADIUS),
            ..Default::default()
        }
    }
}

/// Round radio indicator (outer ring).
pub fn radio_ring(c: Colors, selected: bool, size: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.surface.into()),
        border: border(if selected { c.primary } else { c.border }, 3.0, size / 2.0),
        ..Default::default()
    }
}

pub fn radio_dot(c: Colors, size: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.primary.into()),
        border: border(c.primary, 0.0, size / 2.0),
        ..Default::default()
    }
}

/// On/off switch: the track.
pub fn switch_track(c: Colors, on: bool, height: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(if on { c.primary } else { c.surface }.into()),
        border: border(if on { c.primary } else { c.border }, 2.0, height / 2.0),
        ..Default::default()
    }
}

/// On/off switch: the knob.
pub fn switch_knob(c: Colors, on: bool, size: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(if on { c.on_primary } else { c.border }.into()),
        border: border(Color::TRANSPARENT, 0.0, size / 2.0),
        ..Default::default()
    }
}

// ---------------------------------------------------------------- buttons

fn hovered(status: button::Status) -> bool {
    matches!(status, button::Status::Hovered | button::Status::Pressed)
}

/// The main action on a page: filled.
pub fn primary_button(c: Colors) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let disabled = status == button::Status::Disabled;
        // Disabled: a pale button with dark text, still readable.
        let (bg, fg) = if disabled {
            if c.high_contrast {
                (color!(0x000000), c.muted)
            } else {
                (color!(0xE2DED5), c.muted)
            }
        } else if hovered(status) {
            (c.primary_hover, c.on_primary)
        } else {
            (c.primary, c.on_primary)
        };
        button::Style {
            background: Some(bg.into()),
            text_color: fg,
            border: if c.high_contrast && hovered(status) {
                border(c.focus, 4.0, RADIUS)
            } else if disabled {
                border(c.muted, 1.0, RADIUS)
            } else {
                border(bg, 0.0, RADIUS)
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// Other actions: outlined.
pub fn secondary_button(c: Colors) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let disabled = status == button::Status::Disabled;
        let hover = hovered(status);
        button::Style {
            background: Some(if hover { c.surface_selected } else { c.surface }.into()),
            text_color: if disabled { c.muted } else { c.text },
            border: if hover {
                border(c.focus, 3.0, RADIUS)
            } else {
                border(if disabled { c.muted } else { c.border }, c.line(), RADIUS)
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// Destructive actions (remove, forget).
pub fn danger_button(c: Colors) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hover = hovered(status);
        button::Style {
            background: Some(
                if hover && !c.high_contrast {
                    color!(0x8F1B12)
                } else {
                    c.danger
                }
                .into(),
            ),
            text_color: c.on_danger,
            border: if c.high_contrast && hover {
                border(c.focus, 4.0, RADIUS)
            } else {
                border(c.danger, 0.0, RADIUS)
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// Sidebar entries. The selected one is inverted *and* bold *and* has a
/// marker, so the state never depends on colour alone.
pub fn nav_button(c: Colors, selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hover = hovered(status);
        let (bg, fg) = if selected {
            (c.sidebar_selected, c.on_sidebar_selected)
        } else if hover {
            (c.sidebar_hover, c.on_sidebar)
        } else {
            (c.sidebar, c.on_sidebar)
        };
        let ring = if hover && !selected {
            border(
                if c.high_contrast {
                    c.focus
                } else {
                    c.on_sidebar
                },
                2.0,
                RADIUS,
            )
        } else if c.high_contrast && !selected {
            border(c.border, 1.0, RADIUS)
        } else {
            border(bg, 0.0, RADIUS)
        };
        button::Style {
            background: Some(bg.into()),
            text_color: fg,
            border: ring,
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// Large selectable cards (typing style, language, text size, toggles).
pub fn choice_button(
    c: Colors,
    selected: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hover = hovered(status);
        let b = if selected {
            border(c.primary, if c.high_contrast { 5.0 } else { 3.5 }, RADIUS)
        } else if hover {
            border(c.focus, 3.0, RADIUS)
        } else {
            border(
                if c.high_contrast {
                    c.border
                } else {
                    color!(0xB9B4A9)
                },
                c.line(),
                RADIUS,
            )
        };
        button::Style {
            background: Some(
                if selected || hover {
                    c.surface_selected
                } else {
                    c.surface
                }
                .into(),
            ),
            text_color: c.text,
            border: b,
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// Big buttons that work like tabs. The chosen one is filled and carries
/// a tick (see `widgets::segments`), so the state never depends on colour
/// alone.
pub fn segment_button(
    c: Colors,
    selected: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if selected {
            let mut s = primary_button(c)(theme, button::Status::Active);
            s.border = border(c.primary, 0.0, RADIUS);
            return s;
        }
        secondary_button(c)(theme, status)
    }
}

/// Example chips in the practice page.
pub fn chip_button(c: Colors) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hover = hovered(status);
        button::Style {
            background: Some(if hover { c.surface_selected } else { c.surface }.into()),
            text_color: c.text,
            border: border(
                if hover { c.focus } else { c.primary },
                if hover { 3.0 } else { 2.0 },
                24.0,
            ),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// Text-only button (links).
pub fn link_button(c: Colors) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hover = hovered(status);
        button::Style {
            background: if hover {
                Some(c.surface_selected.into())
            } else {
                None
            },
            text_color: if c.high_contrast { c.focus } else { c.primary },
            border: border(
                if hover { c.focus } else { Color::TRANSPARENT },
                2.0,
                RADIUS,
            ),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

// ---------------------------------------------------------------- inputs

pub fn input(c: Colors) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let b = match status {
            text_input::Status::Focused { .. } => {
                border(c.focus, if c.high_contrast { 4.0 } else { 3.0 }, RADIUS)
            }
            text_input::Status::Hovered => border(c.focus, 2.0, RADIUS),
            text_input::Status::Active => border(c.border, c.line(), RADIUS),
            text_input::Status::Disabled => border(c.muted, 1.0, RADIUS),
        };
        text_input::Style {
            background: Background::Color(c.surface),
            border: b,
            icon: c.muted,
            placeholder: if c.high_contrast {
                color!(0xC8C8C8)
            } else {
                color!(0x5F6368)
            },
            value: c.text,
            selection: if c.high_contrast {
                color!(0x5C5200)
            } else {
                color!(0xB7E0CC)
            },
        }
    }
}

pub fn progress(c: Colors) -> impl Fn(&Theme) -> progress_bar::Style {
    move |_| progress_bar::Style {
        background: Background::Color(if c.high_contrast {
            color!(0x333333)
        } else {
            color!(0xDDD8CE)
        }),
        bar: Background::Color(c.primary),
        border: border(c.border, 1.0, RADIUS),
    }
}

/// Wide, clearly visible scrollbars.
pub fn scrollbar(c: Colors) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
    move |theme, status| {
        let mut s = scrollable::default(theme, status);
        let active = matches!(
            status,
            scrollable::Status::Hovered {
                is_vertical_scrollbar_hovered: true,
                ..
            } | scrollable::Status::Dragged {
                is_vertical_scrollbar_dragged: true,
                ..
            }
        );
        s.vertical_rail.background = Some(Background::Color(if c.high_contrast {
            color!(0x262626)
        } else {
            color!(0xE4E0D7)
        }));
        s.vertical_rail.border = border(Color::TRANSPARENT, 0.0, 8.0);
        s.vertical_rail.scroller.background = Background::Color(if active {
            c.primary_hover
        } else if c.high_contrast {
            c.text
        } else {
            color!(0x7A7F84)
        });
        s.vertical_rail.scroller.border = border(Color::TRANSPARENT, 0.0, 8.0);
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Color) -> f32 {
        let f = |v: f32| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
    }

    fn contrast(a: Color, b: Color) -> f32 {
        let (la, lb) = (luminance(a), luminance(b));
        let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn text_contrast_is_at_least_4_5() {
        for c in [Colors::LIGHT, Colors::HIGH_CONTRAST] {
            let pairs = [
                (c.text, c.bg),
                (c.text, c.surface),
                (c.text, c.surface_selected),
                (c.muted, c.bg),
                (c.muted, c.surface),
                (c.muted, c.surface_selected),
                (c.on_primary, c.primary),
                (c.on_primary, c.primary_hover),
                (c.on_sidebar, c.sidebar),
                (c.on_sidebar, c.sidebar_hover),
                (c.on_sidebar_selected, c.sidebar_selected),
                (c.on_danger, c.danger),
                (c.ok_fg, c.ok_bg),
                (c.error_fg, c.error_bg),
                (c.info_fg, c.info_bg),
                (c.warn_fg, c.warn_bg),
                (c.primary, c.surface),
                // Lesson target box and key caps.
                (c.text, c.surface_selected),
                (
                    c.text,
                    if c.high_contrast {
                        c.bg
                    } else {
                        color!(0xFBFAF7)
                    },
                ),
                // Round status icons (glyph on circle).
                status_colors(c, NoticeKind::Ok),
                status_colors(c, NoticeKind::Warning),
                status_colors(c, NoticeKind::Error),
                status_colors(c, NoticeKind::Info),
                // Disabled primary button.
                (
                    c.muted,
                    if c.high_contrast {
                        color!(0x000000)
                    } else {
                        color!(0xE2DED5)
                    },
                ),
            ];
            for (i, (fg, bg)) in pairs.iter().enumerate() {
                let r = contrast(*fg, *bg);
                assert!(
                    r >= 4.5,
                    "pair {i} of {} has contrast {r:.2}",
                    if c.high_contrast { "HC" } else { "light" }
                );
            }
        }
    }
}
