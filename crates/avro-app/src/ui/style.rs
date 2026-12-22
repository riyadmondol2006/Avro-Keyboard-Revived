//! Colours and widget styles.
//!
//! Two palettes: a quiet light one (white groups on a pale page, green from
//! the logo only for what is chosen and for the main action) and a high
//! contrast one (white on black, yellow for focus and selection). All text
//! colours have a contrast ratio of at least 4.5:1 against their background
//! (see the test at the bottom).

use iced::border::Radius;
use iced::widget::{
    button, container, pick_list, progress_bar, scrollable, text_editor, text_input,
};
use iced::{Background, Border, Color, Shadow, Theme, color, overlay};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colors {
    pub high_contrast: bool,
    /// Window background.
    pub bg: Color,
    /// Groups, inputs, secondary buttons.
    pub surface: Color,
    /// A row or button under the mouse.
    pub hover: Color,
    /// Quiet fill: the track of a segmented control, disabled buttons.
    pub soft: Color,
    pub text: Color,
    /// Secondary text (descriptions).
    pub muted: Color,
    /// Hairlines around and inside groups.
    pub line: Color,
    /// Borders that show where to type or click.
    pub border: Color,
    pub primary: Color,
    pub primary_hover: Color,
    pub on_primary: Color,
    /// Focus ring; green or yellow text.
    pub focus: Color,
    /// Pale green behind something to look at.
    pub tint: Color,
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
        bg: color!(0xF6F8F7),
        surface: color!(0xFFFFFF),
        hover: color!(0xF0F5F2),
        soft: color!(0xE9EEEB),
        text: color!(0x1C2522),
        muted: color!(0x56635E),
        line: color!(0xE0E6E3),
        border: color!(0x8B9792),
        primary: color!(0x0B7A55),
        primary_hover: color!(0x096547),
        on_primary: color!(0xFFFFFF),
        focus: color!(0x0B7A55),
        tint: color!(0xE6F2EC),
        sidebar: color!(0xEDF1EF),
        on_sidebar: color!(0x2C3834),
        sidebar_hover: color!(0xE2E9E5),
        sidebar_selected: color!(0xD2E7DD),
        on_sidebar_selected: color!(0x07452F),
        danger: color!(0xB42318),
        on_danger: color!(0xFFFFFF),
        ok_bg: color!(0xE6F2EC),
        ok_fg: color!(0x07573C),
        error_bg: color!(0xFCEBE9),
        error_fg: color!(0x8A1C12),
        info_bg: color!(0xE9EEEB),
        info_fg: color!(0x2C3834),
        warn_bg: color!(0xFFF3D6),
        warn_fg: color!(0x6B4100),
    };

    pub const HIGH_CONTRAST: Colors = Colors {
        high_contrast: true,
        bg: color!(0x000000),
        surface: color!(0x000000),
        hover: color!(0x262626),
        soft: color!(0x000000),
        text: color!(0xFFFFFF),
        muted: color!(0xFFFFFF),
        line: color!(0xFFFFFF),
        border: color!(0xFFFFFF),
        primary: color!(0xFFE500),
        primary_hover: color!(0xFFFFFF),
        on_primary: color!(0x000000),
        focus: color!(0xFFE500),
        tint: color!(0x000000),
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

    /// Width of the thinnest line.
    pub fn hairline(&self) -> f32 {
        if self.high_contrast { 2.0 } else { 1.0 }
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

/// Corners of buttons and inputs, and of groups.
pub const RADIUS: f32 = 9.0;
pub const GROUP_RADIUS: f32 = 12.0;

fn border(color: Color, width: f32, radius: impl Into<Radius>) -> Border {
    Border {
        color,
        width,
        radius: radius.into(),
    }
}

fn no_border(radius: impl Into<Radius>) -> Border {
    border(Color::TRANSPARENT, 0.0, radius)
}

// ---------------------------------------------------------------- containers

pub fn page(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.bg.into()),
        text_color: Some(c.text),
        ..Default::default()
    }
}

/// A plain area in one colour: hairlines, the sidebar, bars.
pub fn fill(color: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(color.into()),
        ..Default::default()
    }
}

/// The one kind of box: a white group of rows.
pub fn group(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.surface.into()),
        text_color: Some(c.text),
        border: border(c.line, c.hairline(), GROUP_RADIUS),
        ..Default::default()
    }
}

/// Something to look at: the letters to type, the Bangla result.
pub fn tint(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.tint.into()),
        text_color: Some(c.text),
        border: if c.high_contrast {
            border(c.line, 2.0, RADIUS)
        } else {
            no_border(RADIUS)
        },
        ..Default::default()
    }
}

/// The chosen word of the suggestion list, and the chosen half of the
/// floating bar's picture.
pub fn chosen(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.primary.into()),
        text_color: Some(c.on_primary),
        border: no_border(6.0),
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
        NoticeKind::Info => (c.muted, color!(0xFFFFFF)),
    }
}

/// A key of the keyboard: the darker lower edge (outer box)...
pub fn keycap_edge(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(if c.high_contrast { c.text } else { c.border }.into()),
        border: no_border(7.0),
        ..Default::default()
    }
}

/// ...and its face, with the key name on it.
pub fn keycap_face(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.surface.into()),
        text_color: Some(c.text),
        border: border(
            if c.high_contrast { c.text } else { c.border },
            c.hairline(),
            7.0,
        ),
        ..Default::default()
    }
}

/// White frame around a keyboard picture (white in both themes, so the
/// picture's own white background looks intended).
pub fn picture_frame(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Color::WHITE.into()),
        border: border(c.line, c.hairline(), GROUP_RADIUS),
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

/// The icon's shape says what kind of message it is, not only the colour.
pub fn notice(c: Colors, kind: NoticeKind) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let (bg, fg) = match kind {
            NoticeKind::Ok => (c.ok_bg, c.ok_fg),
            NoticeKind::Error => (c.error_bg, c.error_fg),
            NoticeKind::Info => (c.info_bg, c.info_fg),
            NoticeKind::Warning => (c.warn_bg, c.warn_fg),
        };
        container::Style {
            background: Some(bg.into()),
            text_color: Some(fg),
            border: if c.high_contrast {
                border(fg, 2.0, RADIUS)
            } else {
                no_border(RADIUS)
            },
            ..Default::default()
        }
    }
}

/// Round radio indicator (outer ring).
pub fn radio_ring(c: Colors, selected: bool, size: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(if selected { c.primary } else { c.surface }.into()),
        border: border(
            if selected { c.primary } else { c.border },
            if c.high_contrast { 2.5 } else { 1.5 },
            size / 2.0,
        ),
        ..Default::default()
    }
}

pub fn radio_dot(c: Colors, size: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.on_primary.into()),
        border: no_border(size / 2.0),
        ..Default::default()
    }
}

/// On/off switch: the track.
pub fn switch_track(c: Colors, on: bool, height: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(if on { c.primary } else { c.surface }.into()),
        border: border(
            if on { c.primary } else { c.border },
            if c.high_contrast { 2.0 } else { 1.5 },
            height / 2.0,
        ),
        ..Default::default()
    }
}

/// On/off switch: the knob.
pub fn switch_knob(c: Colors, on: bool, size: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(if on { c.on_primary } else { c.border }.into()),
        border: no_border(size / 2.0),
        ..Default::default()
    }
}

// ---------------------------------------------------------------- buttons

fn hovered(status: button::Status) -> bool {
    matches!(status, button::Status::Hovered | button::Status::Pressed)
}

fn plain_button(background: Option<Color>, text_color: Color, border: Border) -> button::Style {
    button::Style {
        background: background.map(Background::Color),
        text_color,
        border,
        shadow: Shadow::default(),
        snap: true,
    }
}

/// The main action on a page: filled.
pub fn primary_button(c: Colors) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        if status == button::Status::Disabled {
            let edge = if c.high_contrast {
                border(c.muted, 1.0, RADIUS)
            } else {
                no_border(RADIUS)
            };
            return plain_button(Some(c.soft), c.muted, edge);
        }
        let bg = if hovered(status) {
            c.primary_hover
        } else {
            c.primary
        };
        plain_button(Some(bg), c.on_primary, no_border(RADIUS))
    }
}

/// Other actions: outlined.
pub fn secondary_button(c: Colors) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let disabled = status == button::Status::Disabled;
        let bg = if hovered(status) { c.hover } else { c.surface };
        let edge = if disabled { c.line } else { c.border };
        plain_button(
            Some(bg),
            if disabled { c.muted } else { c.text },
            border(edge, c.hairline(), RADIUS),
        )
    }
}

/// Destructive actions, after the question "are you sure?".
pub fn danger_button(c: Colors) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = if hovered(status) && !c.high_contrast {
            color!(0x8F1B12)
        } else {
            c.danger
        };
        plain_button(Some(bg), c.on_danger, no_border(RADIUS))
    }
}

/// Sidebar entries. The selected one has a filled shape, bold text and a
/// marker, so the state never depends on colour alone.
pub fn nav_button(c: Colors, selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let (bg, fg) = if selected {
            (Some(c.sidebar_selected), c.on_sidebar_selected)
        } else if hovered(status) {
            (Some(c.sidebar_hover), c.on_sidebar)
        } else {
            (None, c.on_sidebar)
        };
        plain_button(bg, fg, no_border(RADIUS))
    }
}

/// A row of a group that can be clicked. `corners` follow the group's.
pub fn row_button(c: Colors, corners: Radius) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        plain_button(
            hovered(status).then_some(c.hover),
            c.text,
            no_border(corners),
        )
    }
}

/// The track behind a segmented control.
pub fn segments(c: Colors) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(c.soft.into()),
        border: if c.high_contrast {
            border(c.line, 2.0, RADIUS + 2.0)
        } else {
            no_border(RADIUS + 2.0)
        },
        ..Default::default()
    }
}

/// One choice of a segmented control.
pub fn segment_button(
    c: Colors,
    selected: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        if selected {
            return plain_button(Some(c.primary), c.on_primary, no_border(RADIUS));
        }
        let bg = hovered(status).then_some(if c.high_contrast { c.hover } else { c.line });
        plain_button(bg, c.text, no_border(RADIUS))
    }
}

/// Text-only button (links).
pub fn link_button(c: Colors) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        plain_button(
            hovered(status).then_some(if c.high_contrast { c.hover } else { c.tint }),
            c.focus,
            no_border(RADIUS),
        )
    }
}

// ---------------------------------------------------------------- inputs

fn input_border(c: Colors, focused: bool, hovered: bool) -> Border {
    let width = if focused { 2.0 } else { c.hairline() };
    border(
        if focused || hovered {
            c.focus
        } else {
            c.border
        },
        width,
        RADIUS,
    )
}

fn placeholder(c: Colors) -> Color {
    if c.high_contrast {
        color!(0xC8C8C8)
    } else {
        color!(0x68756F)
    }
}

fn selection(c: Colors) -> Color {
    if c.high_contrast {
        color!(0x5C5200)
    } else {
        color!(0xB7E0CC)
    }
}

pub fn input(c: Colors) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, status| text_input::Style {
        background: Background::Color(c.surface),
        border: input_border(
            c,
            matches!(status, text_input::Status::Focused { .. }),
            status == text_input::Status::Hovered,
        ),
        icon: c.muted,
        placeholder: placeholder(c),
        value: c.text,
        selection: selection(c),
    }
}

pub fn editor(c: Colors) -> impl Fn(&Theme, text_editor::Status) -> text_editor::Style {
    move |_, status| text_editor::Style {
        background: Background::Color(c.surface),
        border: input_border(
            c,
            matches!(status, text_editor::Status::Focused { .. }),
            status == text_editor::Status::Hovered,
        ),
        placeholder: placeholder(c),
        value: c.text,
        selection: selection(c),
    }
}

/// A closed drop-down list...
pub fn dropdown(c: Colors) -> impl Fn(&Theme, pick_list::Status) -> pick_list::Style {
    move |_, status| pick_list::Style {
        text_color: c.text,
        placeholder_color: c.muted,
        handle_color: c.muted,
        background: Background::Color(if status == pick_list::Status::Hovered {
            c.hover
        } else {
            c.surface
        }),
        border: border(c.border, c.hairline(), RADIUS),
    }
}

/// ...and an open one.
pub fn dropdown_menu(c: Colors) -> impl Fn(&Theme) -> overlay::menu::Style {
    move |_| overlay::menu::Style {
        background: Background::Color(c.surface),
        border: border(c.border, c.hairline(), RADIUS),
        text_color: c.text,
        selected_text_color: c.on_primary,
        selected_background: Background::Color(c.primary),
        shadow: Shadow::default(),
    }
}

pub fn progress(c: Colors) -> impl Fn(&Theme) -> progress_bar::Style {
    move |_| progress_bar::Style {
        background: Background::Color(if c.high_contrast {
            color!(0x333333)
        } else {
            c.line
        }),
        bar: Background::Color(c.primary),
        border: no_border(RADIUS),
    }
}

/// Scrollbars that are easy to see and to grab.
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
        s.vertical_rail.background = c.high_contrast.then_some(Background::Color(c.hover));
        s.vertical_rail.border = no_border(8.0);
        s.vertical_rail.scroller.background = Background::Color(if c.high_contrast {
            c.text
        } else if active {
            c.muted
        } else {
            color!(0xB4BEBA)
        });
        s.vertical_rail.scroller.border = no_border(8.0);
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
                (c.text, c.hover),
                (c.text, c.soft),
                (c.text, c.tint),
                (c.muted, c.bg),
                (c.muted, c.surface),
                (c.muted, c.hover),
                // Disabled primary button.
                (c.muted, c.soft),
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
                // Links.
                (c.focus, c.bg),
                (c.focus, c.surface),
                (c.focus, c.tint),
                (placeholder(c), c.surface),
                // Round status icons (glyph on circle).
                status_colors(c, NoticeKind::Ok),
                status_colors(c, NoticeKind::Warning),
                status_colors(c, NoticeKind::Error),
                status_colors(c, NoticeKind::Info),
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

    /// Outlines that show where a control is.
    #[test]
    fn control_borders_are_visible() {
        for c in [Colors::LIGHT, Colors::HIGH_CONTRAST] {
            assert!(contrast(c.border, c.surface) >= 3.0);
        }
    }
}
