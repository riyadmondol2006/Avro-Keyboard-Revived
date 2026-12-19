//! Small building blocks shared by all pages: text with the right font and
//! complex shaping, big buttons, switches, radio cards and notices.

use std::borrow::Cow;

use avro_shared::UiLanguage;
use iced::font::Weight;
use iced::widget::text::{IntoFragment, Shaping, Wrapping};
use iced::widget::{Text, button, column, container, row, scrollable, space, text, text_input};
use iced::{Alignment, Element, Font, Length, Padding};

use super::Message;
use super::icons::{self, Glyph};
use super::strings::{self as s, T};
use super::style::{self, Colors, NoticeKind};

/// Bundled fonts (SIL Open Font License, see `assets/fonts/OFL.txt`). The
/// Bangla font is Noto Sans Bengali 2.002 under its own family name: 3.x is
/// shaped incorrectly by the HarfRust version inside iced 0.14 (see
/// `assets/fonts/README.md`).
pub const FONT_FILES: [&[u8]; 4] = [
    include_bytes!("../../assets/fonts/NotoSans-Regular.ttf"),
    include_bytes!("../../assets/fonts/NotoSans-Bold.ttf"),
    include_bytes!("../../assets/fonts/NotoSansBengaliAvro-Regular.ttf"),
    include_bytes!("../../assets/fonts/NotoSansBengaliAvro-Bold.ttf"),
];

pub const LATIN: Font = Font::with_name("Noto Sans");
pub const BANGLA: Font = Font::with_name("Noto Sans Bengali Avro");

/// Does the text contain Bangla letters?
pub fn has_bangla(s: &str) -> bool {
    s.chars().any(|c| ('\u{0980}'..='\u{09FF}').contains(&c))
}

/// The bundled font to ask for first. Text with Bangla starts with Noto Sans
/// Bengali (its Latin letters fall back to Noto Sans); everything else uses
/// Noto Sans. Without this, the operating system's own Bangla font would be
/// picked by fallback on Windows and macOS.
pub fn font_for(s: &str, bold: bool) -> Font {
    let base = if has_bangla(s) { BANGLA } else { LATIN };
    if bold {
        Font {
            weight: Weight::Bold,
            ..base
        }
    } else {
        base
    }
}

/// Everything a view needs to know about the current look.
#[derive(Debug, Clone, Copy)]
pub struct Ui {
    pub lang: UiLanguage,
    pub scale: f32,
    pub c: Colors,
}

impl Ui {
    pub fn t(&self, t: T) -> &'static str {
        t.get(self.lang)
    }

    pub fn fill(&self, t: T, args: &[&str]) -> String {
        t.fill(self.lang, args)
    }

    pub fn num(&self, n: impl std::fmt::Display) -> String {
        s::num(self.lang, n)
    }

    /// Body text size: at least 18 px, scaled by the chosen text size.
    pub fn body(&self) -> f32 {
        18.0 * self.scale
    }
    pub fn small(&self) -> f32 {
        (16.0 * self.scale).max(16.0)
    }
    pub fn h1(&self) -> f32 {
        30.0 * self.scale
    }
    pub fn h2(&self) -> f32 {
        23.0 * self.scale
    }
    /// The very large Bangla output of the practice box.
    pub fn huge(&self) -> f32 {
        40.0 * self.scale
    }
    /// Label of the one giant button on the home page.
    pub fn big(&self) -> f32 {
        22.0 * self.scale
    }
    /// Icons next to labels.
    pub fn icon(&self) -> f32 {
        24.0 * self.scale
    }

    /// Spacing grows a little with the text, but not as fast.
    pub fn gap(&self, px: f32) -> f32 {
        px * (1.0 + (self.scale - 1.0) * 0.5)
    }

    pub fn button_padding(&self) -> Padding {
        Padding::from([self.gap(13.0), self.gap(22.0)])
    }

    pub fn sidebar_width(&self) -> f32 {
        265.0 * (1.0 + (self.scale - 1.0) * 0.6)
    }

    /// The sidebar when the window is narrow for the text size.
    pub fn compact_sidebar_width(&self) -> f32 {
        (self.small() * 6.5).max(110.0)
    }

    /// Below this width the page gets the compact sidebar.
    pub fn min_content_width(&self) -> f32 {
        600.0 * (1.0 + (self.scale - 1.0) * 0.6)
    }

    pub fn content_max_width(&self) -> f32 {
        900.0 * (1.0 + (self.scale - 1.0) * 0.6)
    }
}

/// Text that may contain Bangla: bundled font + complex shaping.
pub fn txt<'a>(content: impl IntoFragment<'a>, size: f32) -> Text<'a> {
    let content: Cow<'a, str> = content.into_fragment();
    let font = font_for(&content, false);
    text(content)
        .size(size)
        .font(font)
        .shaping(Shaping::Advanced)
        .wrapping(Wrapping::WordOrGlyph)
}

pub fn bold<'a>(content: impl IntoFragment<'a>, size: f32) -> Text<'a> {
    let content: Cow<'a, str> = content.into_fragment();
    let font = font_for(&content, true);
    text(content)
        .size(size)
        .font(font)
        .shaping(Shaping::Advanced)
        .wrapping(Wrapping::WordOrGlyph)
}

pub fn body<'a>(ui: Ui, content: impl IntoFragment<'a>) -> Text<'a> {
    txt(content, ui.body()).color(ui.c.text)
}

pub fn muted<'a>(ui: Ui, content: impl IntoFragment<'a>) -> Text<'a> {
    txt(content, ui.body()).color(ui.c.muted)
}

pub fn h1<'a>(ui: Ui, content: impl IntoFragment<'a>) -> Text<'a> {
    bold(content, ui.h1()).color(ui.c.text)
}

pub fn h2<'a>(ui: Ui, content: impl IntoFragment<'a>) -> Text<'a> {
    bold(content, ui.h2()).color(ui.c.text)
}

fn button_label<'a>(ui: Ui, label: impl IntoFragment<'a>) -> Text<'a> {
    bold(label, ui.body()).align_x(Alignment::Center)
}

/// Filled main-action button. `on_press = None` shows it disabled.
pub fn primary<'a>(
    ui: Ui,
    label: impl IntoFragment<'a>,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    button(button_label(ui, label))
        .padding(ui.button_padding())
        .style(style::primary_button(ui.c))
        .on_press_maybe(on_press)
        .into()
}

pub fn secondary<'a>(
    ui: Ui,
    label: impl IntoFragment<'a>,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    button(button_label(ui, label))
        .padding(ui.button_padding())
        .style(style::secondary_button(ui.c))
        .on_press_maybe(on_press)
        .into()
}

/// A button with an icon in front of (or, for "next", after) its label.
pub fn icon_button<'a>(
    ui: Ui,
    glyph: Glyph,
    label: impl IntoFragment<'a>,
    primary: bool,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    let enabled = on_press.is_some();
    let fg = match (primary, enabled) {
        (_, false) => ui.c.muted,
        (true, true) => ui.c.on_primary,
        (false, true) => ui.c.text,
    };
    let icon = icons::line(glyph, fg, ui.icon());
    let text = button_label(ui, label);
    let content = if glyph == Glyph::ArrowRight {
        row![text, icon]
    } else {
        row![icon, text]
    };
    let b = button(content.spacing(ui.gap(10.0)).align_y(Alignment::Center))
        .padding(ui.button_padding())
        .on_press_maybe(on_press);
    if primary {
        b.style(style::primary_button(ui.c)).into()
    } else {
        b.style(style::secondary_button(ui.c)).into()
    }
}

/// The one very big button of a page (at least 72 px high).
pub fn giant<'a>(
    ui: Ui,
    glyph: Glyph,
    label: impl IntoFragment<'a>,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    let fg = if on_press.is_some() {
        ui.c.on_primary
    } else {
        ui.c.muted
    };
    let content = row![
        icons::line(glyph, fg, ui.icon() * 1.2),
        bold(label, ui.big()).align_x(Alignment::Center)
    ]
    .spacing(ui.gap(14.0))
    .align_y(Alignment::Center);
    button(container(content).center_x(Length::Fill))
        .width(Length::Fill)
        .padding([ui.gap(20.0), ui.gap(28.0)])
        .style(style::primary_button(ui.c))
        .on_press_maybe(on_press)
        .into()
}

/// Big buttons that work like tabs; the chosen one is filled and ticked.
pub fn segments<'a>(ui: Ui, items: Vec<(T, bool, Message)>) -> Element<'a, Message> {
    let mut r = row![].spacing(ui.gap(12.0));
    for (label, selected, msg) in items {
        let fg = if selected { ui.c.on_primary } else { ui.c.text };
        let mut content = row![].spacing(ui.gap(10.0)).align_y(Alignment::Center);
        if selected {
            content = content.push(icons::line(Glyph::Check, fg, ui.icon()));
        }
        content = content.push(button_label(ui, ui.t(label)));
        r = r.push(
            button(content)
                .padding(ui.button_padding())
                .style(style::segment_button(ui.c, selected))
                .on_press(msg),
        );
    }
    r.wrap().vertical_spacing(ui.gap(12.0)).into()
}

/// The round status icon for a kind of message.
pub fn status_icon<'a>(ui: Ui, kind: NoticeKind, size: f32) -> Element<'a, Message> {
    let glyph = match kind {
        NoticeKind::Ok => Glyph::Check,
        NoticeKind::Error => Glyph::Cross,
        NoticeKind::Info => Glyph::Info,
        NoticeKind::Warning => Glyph::Exclamation,
    };
    let (bg, fg) = style::status_colors(ui.c, kind);
    icons::badge(glyph, bg, fg, size)
}

pub fn danger<'a>(ui: Ui, label: impl IntoFragment<'a>, on_press: Message) -> Element<'a, Message> {
    button(button_label(ui, label))
        .padding(ui.button_padding())
        .style(style::danger_button(ui.c))
        .on_press(on_press)
        .into()
}

pub fn link<'a>(ui: Ui, label: impl IntoFragment<'a>, on_press: Message) -> Element<'a, Message> {
    button(bold(label, ui.body()))
        .padding(ui.button_padding())
        .style(style::link_button(ui.c))
        .on_press(on_press)
        .into()
}

/// A white card around a group of controls.
pub fn card<'a>(ui: Ui, content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .padding(ui.gap(22.0))
        .width(Length::Fill)
        .style(style::card(ui.c))
        .into()
}

/// A labelled message: the bold label word says what kind of message it is
/// (so the meaning never depends on colour alone).
pub fn notice<'a>(
    ui: Ui,
    kind: NoticeKind,
    message: impl IntoFragment<'a>,
    details: Option<String>,
) -> Element<'a, Message> {
    let label = match kind {
        NoticeKind::Ok => s::LABEL_DONE,
        NoticeKind::Error => s::LABEL_PROBLEM,
        NoticeKind::Info => s::LABEL_NOTE,
        NoticeKind::Warning => s::LABEL_WARNING,
    };
    let mut col = column![
        bold(format!("{}:", ui.t(label)), ui.body()),
        txt(message, ui.body())
    ]
    .spacing(ui.gap(4.0))
    .width(Length::Fill);
    if let Some(d) = details {
        col = col.push(txt(ui.fill(s::DETAILS, &[&d]), ui.small()));
    }
    let content = row![status_icon(ui, kind, ui.icon() * 1.2), col]
        .spacing(ui.gap(14.0))
        .align_y(Alignment::Start);
    container(content)
        .padding(ui.gap(16.0))
        .width(Length::Fill)
        .style(style::notice(ui.c, kind))
        .into()
}

/// On/off switch drawn with containers, followed by the word "On"/"Off".
fn switch<'a>(ui: Ui, on: bool) -> Element<'a, Message> {
    let h = ui.gap(32.0);
    let w = h * 1.9;
    let knob = h - 8.0;
    let knob_el = container(space())
        .width(knob)
        .height(knob)
        .style(style::switch_knob(ui.c, on, knob));
    let track = container(knob_el)
        .width(w)
        .height(h)
        .padding(Padding::from([4.0, 4.0]))
        .align_x(if on { Alignment::End } else { Alignment::Start })
        .align_y(Alignment::Center)
        .style(style::switch_track(ui.c, on, h));
    let word = bold(ui.t(if on { s::ON } else { s::OFF }), ui.body()).width(Length::Shrink);
    row![track, word]
        .spacing(ui.gap(10.0))
        .align_y(Alignment::Center)
        .into()
}

/// A whole-row toggle: title, explanation and an on/off switch. The entire
/// row is one big click target.
pub fn toggle<'a>(ui: Ui, title: T, desc: T, on: bool, msg: Message) -> Element<'a, Message> {
    toggle_with(ui, title, desc, on, msg, None)
}

pub fn toggle_with<'a>(
    ui: Ui,
    title: T,
    desc: T,
    on: bool,
    msg: Message,
    extra: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let mut texts = column![
        bold(ui.t(title), ui.body()).color(ui.c.text),
        muted(ui, ui.t(desc))
    ]
    .spacing(ui.gap(4.0));
    if let Some(e) = extra {
        texts = texts.push(e);
    }
    let content = row![texts.width(Length::Fill), switch(ui, on)]
        .spacing(ui.gap(16.0))
        .align_y(Alignment::Center);
    button(content)
        .width(Length::Fill)
        .padding(ui.gap(16.0))
        .style(style::choice_button(ui.c, false))
        .on_press(msg)
        .into()
}

/// Round radio indicator plus "Selected" text when chosen.
fn radio_mark<'a>(ui: Ui, selected: bool) -> Element<'a, Message> {
    let size = ui.gap(30.0);
    let dot = size * 0.5;
    let inner: Element<'a, Message> = if selected {
        container(space())
            .width(dot)
            .height(dot)
            .style(style::radio_dot(ui.c, dot))
            .into()
    } else {
        space().into()
    };
    container(inner)
        .width(size)
        .height(size)
        .center(size)
        .style(style::radio_ring(ui.c, selected, size))
        .into()
}

/// A big selectable card with a radio mark, a title and optional lines.
pub fn choice<'a>(
    ui: Ui,
    selected: bool,
    title: impl IntoFragment<'a>,
    lines: Vec<Element<'a, Message>>,
    msg: Message,
) -> Element<'a, Message> {
    let mut texts = column![bold(title, ui.body() * 1.1).color(ui.c.text)].spacing(ui.gap(4.0));
    for l in lines {
        texts = texts.push(l);
    }
    if selected {
        texts = texts.push(bold(ui.t(s::SELECTED), ui.small()).color(ui.c.primary_text()));
    }
    let content = row![radio_mark(ui, selected), texts.width(Length::Fill)]
        .spacing(ui.gap(16.0))
        .align_y(Alignment::Center);
    button(content)
        .width(Length::Fill)
        .padding(ui.gap(18.0))
        .style(style::choice_button(ui.c, selected))
        .on_press(msg)
        .into()
}

/// A big text input with a label above it.
pub fn labelled_input<'a>(
    ui: Ui,
    label: &'a str,
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> Message + 'a,
    on_submit: Option<Message>,
    size: f32,
) -> Element<'a, Message> {
    let input = text_input(placeholder, value)
        .on_input(on_input)
        .on_submit_maybe(on_submit)
        .size(size)
        .font(font_for(
            if value.is_empty() { placeholder } else { value },
            false,
        ))
        .padding(ui.gap(14.0))
        .style(style::input(ui.c));
    column![bold(label, ui.body()).color(ui.c.text), input]
        .spacing(ui.gap(8.0))
        .into()
}

/// Vertical scrolling area with a wide scrollbar.
pub fn scroll<'a>(ui: Ui, content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let bar = scrollable::Scrollbar::new()
        .width(14)
        .scroller_width(14)
        .spacing(ui.gap(10.0));
    scrollable(content)
        .direction(scrollable::Direction::Vertical(bar))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(style::scrollbar(ui.c))
        .into()
}

impl Colors {
    /// Colour for small coloured text such as "Selected" (readable on
    /// surfaces in both themes).
    pub fn primary_text(&self) -> iced::Color {
        if self.high_contrast {
            self.focus
        } else {
            self.primary
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_bangla_font_for_bangla_text() {
        assert_eq!(font_for("আমি", false), BANGLA);
        assert_eq!(font_for("ami → আমি", false), BANGLA);
        assert_eq!(font_for("ami", false), LATIN);
        assert_eq!(font_for("ami", true).weight, Weight::Bold);
    }
}
