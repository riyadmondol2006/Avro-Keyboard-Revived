//! Small building blocks shared by all pages: text with the right font and
//! complex shaping, buttons, and groups of rows.
//!
//! Every page is made of the same few parts, so nothing has to be learned
//! twice: a title, then white groups. A group is a list of [`Row`]s with
//! hairlines between them; a row has its text on the left and *one* control
//! (switch, arrow, button, drop-down list) on the right.

use std::borrow::Cow;

use avro_shared::UiLanguage;
use iced::border::Radius;
use iced::font::Weight;
use iced::widget::text::{IntoFragment, Shaping, Wrapping};
use iced::widget::{
    Text, button, column, container, pick_list, row, scrollable, space, text, text_input,
};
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

    /// Body text size, scaled by the chosen text size.
    pub fn body(&self) -> f32 {
        16.0 * self.scale
    }
    pub fn small(&self) -> f32 {
        14.0 * self.scale
    }
    pub fn h1(&self) -> f32 {
        25.0 * self.scale
    }
    pub fn h2(&self) -> f32 {
        19.0 * self.scale
    }
    /// The very large Bangla output of the practice box.
    pub fn huge(&self) -> f32 {
        34.0 * self.scale
    }
    /// Icons next to labels.
    pub fn icon(&self) -> f32 {
        20.0 * self.scale
    }

    /// Spacing grows a little with the text, but not as fast.
    pub fn gap(&self, px: f32) -> f32 {
        px * (1.0 + (self.scale - 1.0) * 0.5)
    }

    pub fn button_padding(&self) -> Padding {
        Padding::from([self.gap(10.0), self.gap(18.0)])
    }

    /// Widths grow a little faster than gaps: they hold text.
    fn wide(&self, px: f32) -> f32 {
        px * (1.0 + (self.scale - 1.0) * 0.65)
    }

    pub fn sidebar_width(&self) -> f32 {
        self.wide(205.0)
    }

    /// The sidebar when the window is narrow for the text size.
    pub fn compact_sidebar_width(&self) -> f32 {
        (self.small() * 6.9).max(100.0)
    }

    /// Below this width the page gets the compact sidebar.
    pub fn min_content_width(&self) -> f32 {
        self.wide(500.0)
    }

    pub fn content_max_width(&self) -> f32 {
        self.wide(640.0)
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

/// The quiet second line of a row.
pub fn note<'a>(ui: Ui, content: impl IntoFragment<'a>) -> Text<'a> {
    txt(content, ui.small()).color(ui.c.muted)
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

/// The one very big button of a page.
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
        bold(label, ui.h2()).align_x(Alignment::Center)
    ]
    .spacing(ui.gap(12.0))
    .align_y(Alignment::Center);
    button(container(content).center_x(Length::Fill))
        .width(Length::Fill)
        .padding([ui.gap(15.0), ui.gap(24.0)])
        .style(style::primary_button(ui.c))
        .on_press_maybe(on_press)
        .into()
}

/// A few choices side by side, one of them on (like the switch on the
/// floating bar).
pub fn segments<'a>(
    ui: Ui,
    items: impl IntoIterator<Item = (&'a str, bool, Message)>,
) -> Element<'a, Message> {
    let choices = items.into_iter().map(|(label, selected, msg)| {
        let label = if selected {
            bold(label, ui.body())
        } else {
            txt(label, ui.body())
        };
        button(label)
            .padding([ui.gap(8.0), ui.gap(16.0)])
            .style(style::segment_button(ui.c, selected))
            .on_press(msg)
            .into()
    });
    container(row(choices).spacing(2).wrap())
        .padding(3)
        .style(style::segments(ui.c))
        .into()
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
        .padding([ui.gap(8.0), ui.gap(6.0)])
        .style(style::link_button(ui.c))
        .on_press(on_press)
        .into()
}

/// One line of a [`group`].
pub struct Row<'a> {
    content: Element<'a, Message>,
    on_press: Option<Message>,
}

/// Title, an optional quiet line, and one control on the right.
fn row_content<'a>(
    ui: Ui,
    title: Cow<'a, str>,
    desc: Option<Cow<'a, str>>,
    before: Option<Element<'a, Message>>,
    after: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let mut texts = column![body(ui, title)]
        .spacing(ui.gap(2.0))
        .width(Length::Fill);
    if let Some(d) = desc {
        texts = texts.push(note(ui, d));
    }
    row![before, texts, after]
        .spacing(ui.gap(14.0))
        .align_y(Alignment::Center)
        .into()
}

impl<'a> Row<'a> {
    /// Anything, not clickable as a whole.
    pub fn plain(content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
            on_press: None,
        }
    }

    /// Opens something: an arrow on the right.
    pub fn nav(
        ui: Ui,
        glyph: Option<Glyph>,
        title: impl IntoFragment<'a>,
        desc: Option<&'a str>,
        msg: Message,
    ) -> Self {
        Self {
            content: row_content(
                ui,
                title.into_fragment(),
                desc.map(Cow::from),
                glyph.map(|g| icons::line(g, ui.c.focus, ui.icon() * 1.1)),
                Some(icons::line(
                    Glyph::ChevronRight,
                    ui.c.muted,
                    ui.icon() * 0.8,
                )),
            ),
            on_press: Some(msg),
        }
    }

    /// Shows more rows here.
    pub fn expand(
        ui: Ui,
        title: impl IntoFragment<'a>,
        desc: Option<&'a str>,
        msg: Message,
    ) -> Self {
        Self {
            content: row_content(
                ui,
                title.into_fragment(),
                desc.map(Cow::from),
                None,
                Some(icons::line(Glyph::ChevronDown, ui.c.muted, ui.icon() * 0.8)),
            ),
            on_press: Some(msg),
        }
    }

    /// An on/off switch; the whole row is the click target.
    pub fn toggle(ui: Ui, title: T, desc: Option<T>, on: bool, msg: Message) -> Self {
        Self {
            content: row_content(
                ui,
                ui.t(title).into(),
                desc.map(|d| ui.t(d).into()),
                None,
                Some(switch(ui, on)),
            ),
            on_press: Some(msg),
        }
    }

    /// One of several choices.
    pub fn radio(
        ui: Ui,
        selected: bool,
        title: impl IntoFragment<'a>,
        desc: Option<&'a str>,
        msg: Message,
    ) -> Self {
        Self {
            content: row_content(
                ui,
                title.into_fragment(),
                desc.map(Cow::from),
                Some(radio_mark(ui, selected)),
                None,
            ),
            on_press: Some(msg),
        }
    }

    /// Text with a button (or another control) on the right.
    pub fn with(
        ui: Ui,
        title: impl IntoFragment<'a>,
        desc: Option<Cow<'a, str>>,
        control: Element<'a, Message>,
    ) -> Self {
        Self {
            content: row_content(ui, title.into_fragment(), desc, None, Some(control)),
            on_press: None,
        }
    }
}

/// The way out of a page that was opened from another one.
pub fn back<'a>(ui: Ui, on_press: Message) -> Element<'a, Message> {
    let content = row![
        icons::line(Glyph::ChevronLeft, ui.c.focus, ui.icon() * 0.8),
        bold(ui.t(s::BACK), ui.body())
    ]
    .spacing(ui.gap(6.0))
    .align_y(Alignment::Center);
    button(content)
        .padding([ui.gap(6.0), ui.gap(10.0)])
        .style(style::link_button(ui.c))
        .on_press(on_press)
        .into()
}

/// A white group of rows with hairlines between them.
pub fn group<'a>(ui: Ui, rows: Vec<Row<'a>>) -> Element<'a, Message> {
    let last = rows.len().saturating_sub(1);
    let line = ui.c.hairline();
    let pad = Padding::from([ui.gap(13.0), ui.gap(18.0)]);
    let mut col = column![];
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            col = col.push(
                container(
                    container(space())
                        .width(Length::Fill)
                        .height(line)
                        .style(style::fill(ui.c.line)),
                )
                .padding([0.0, ui.gap(18.0)]),
            );
        }
        col = col.push(match r.on_press {
            Some(msg) => {
                // The first and last row follow the group's round corners.
                let round = style::GROUP_RADIUS - line;
                let corners = Radius {
                    top_left: if i == 0 { round } else { 0.0 },
                    top_right: if i == 0 { round } else { 0.0 },
                    bottom_left: if i == last { round } else { 0.0 },
                    bottom_right: if i == last { round } else { 0.0 },
                };
                Element::from(
                    button(r.content)
                        .width(Length::Fill)
                        .padding(pad)
                        .style(style::row_button(ui.c, corners))
                        .on_press(msg),
                )
            }
            None => container(r.content).width(Length::Fill).padding(pad).into(),
        });
    }
    container(col)
        .padding(line)
        .width(Length::Fill)
        .style(style::group(ui.c))
        .into()
}

/// A group with only one thing in it, and more room around it.
pub fn card<'a>(ui: Ui, content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .padding(ui.gap(20.0))
        .width(Length::Fill)
        .style(style::group(ui.c))
        .into()
}

/// A titled part of a page.
pub fn section<'a>(
    ui: Ui,
    title: impl IntoFragment<'a>,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    column![bold(title, ui.body()).color(ui.c.text), content.into()]
        .spacing(ui.gap(9.0))
        .into()
}

/// The parts of a page, evenly spaced.
pub fn page<'a>(ui: Ui, title: T, parts: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    let mut col = column![h1(ui, ui.t(title))].spacing(ui.gap(22.0));
    for p in parts {
        col = col.push(p);
    }
    col.into()
}

/// Buttons side by side, wrapping when there is no room.
pub fn buttons<'a>(ui: Ui, items: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    row(items)
        .spacing(ui.gap(10.0))
        .align_y(Alignment::Center)
        .wrap()
        .vertical_spacing(ui.gap(10.0))
        .into()
}

/// A question before something that is hard to undo.
pub fn question<'a>(
    ui: Ui,
    text: T,
    (yes, yes_msg): (T, Message),
    (no, no_msg): (T, Message),
) -> Element<'a, Message> {
    column![
        bold(ui.t(text), ui.body()).color(ui.c.text),
        buttons(
            ui,
            vec![
                danger(ui, ui.t(yes), yes_msg),
                secondary(ui, ui.t(no), Some(no_msg)),
            ]
        )
    ]
    .spacing(ui.gap(12.0))
    .into()
}

/// One entry of a drop-down list: a value and what it is called.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub value: String,
    pub label: String,
}

impl std::fmt::Display for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

/// A drop-down list, for choices that are rarely changed.
pub fn dropdown<'a>(
    ui: Ui,
    entries: Vec<Entry>,
    value: &str,
    on_select: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    let selected = entries
        .iter()
        .find(|e| e.value.eq_ignore_ascii_case(value))
        .cloned();
    pick_list(entries, selected, move |e: Entry| on_select(e.value))
        .text_size(ui.body())
        .text_shaping(Shaping::Advanced)
        // Has Latin letters by fallback, so it fits every entry.
        .font(BANGLA)
        .padding([ui.gap(9.0), ui.gap(14.0)])
        .style(style::dropdown(ui.c))
        .menu_style(style::dropdown_menu(ui.c))
        .into()
}

/// A short message with an icon whose shape says what kind it is.
pub fn notice<'a>(
    ui: Ui,
    kind: NoticeKind,
    message: impl IntoFragment<'a>,
    details: Option<String>,
) -> Element<'a, Message> {
    let mut col = column![txt(message, ui.body())]
        .spacing(ui.gap(4.0))
        .width(Length::Fill);
    if let Some(d) = details {
        col = col.push(txt(ui.fill(s::DETAILS, &[&d]), ui.small()));
    }
    let content = row![status_icon(ui, kind, ui.icon() * 1.1), col]
        .spacing(ui.gap(12.0))
        .align_y(Alignment::Center);
    container(content)
        .padding([ui.gap(12.0), ui.gap(16.0)])
        .width(Length::Fill)
        .style(style::notice(ui.c, kind))
        .into()
}

/// On/off switch. Where the knob is says it, not only the colour.
fn switch<'a>(ui: Ui, on: bool) -> Element<'a, Message> {
    let h = ui.gap(26.0).round();
    let knob = h - 8.0;
    let knob_el = container(space())
        .width(knob)
        .height(knob)
        .style(style::switch_knob(ui.c, on, knob));
    container(knob_el)
        .width(h * 1.8)
        .height(h)
        .padding(4.0)
        .align_x(if on { Alignment::End } else { Alignment::Start })
        .align_y(Alignment::Center)
        .style(style::switch_track(ui.c, on, h))
        .into()
}

fn radio_mark<'a>(ui: Ui, selected: bool) -> Element<'a, Message> {
    let size = ui.gap(22.0).round();
    let dot = (size * 0.4).round();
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
        .center(size)
        .style(style::radio_ring(ui.c, selected, size))
        .into()
}

/// A text input with a label above it.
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
        .padding([ui.gap(10.0), ui.gap(14.0)])
        .style(style::input(ui.c));
    column![body(ui, label), input].spacing(ui.gap(6.0)).into()
}

/// Vertical scrolling area with a scrollbar that is easy to grab.
pub fn scroll<'a>(ui: Ui, content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    scroll_with(ui, content, 12)
}

pub fn scroll_with<'a>(
    ui: Ui,
    content: impl Into<Element<'a, Message>>,
    bar: u32,
) -> Element<'a, Message> {
    let bar = scrollable::Scrollbar::new()
        .width(bar)
        .scroller_width(bar)
        .margin(bar / 4);
    scrollable(content)
        .direction(scrollable::Direction::Vertical(bar))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(style::scrollbar(ui.c))
        .into()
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
