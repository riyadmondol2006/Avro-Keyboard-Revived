//! Look page: interface language, text size (with a live preview of the
//! suggestion list), high contrast and the typing-window options.

use avro_shared::{TextSize, UiLanguage};
use iced::widget::{column, container, row};
use iced::{Element, Length};

use super::strings as s;
use super::style;
use super::widgets::{self as w, Ui};
use super::{App, Flag, Message, text_size_name};

pub fn view(app: &App, ui: Ui) -> Element<'_, Message> {
    let c = &app.config;
    let mut col = column![
        w::h1(ui, ui.t(s::NAV_LOOK)),
        w::h2(ui, ui.t(s::LOOK_LANGUAGE)),
        language_choices(app, ui),
        w::h2(ui, ui.t(s::LOOK_TEXT_SIZE)),
        w::muted(ui, ui.t(s::LOOK_TEXT_SIZE_DESC)),
        text_size_choices(app, ui),
    ]
    .spacing(ui.gap(18.0));
    let mut flags = vec![Flag::HighContrast, Flag::ModeBanner, Flag::TypedLetters];
    if crate::platform::HAS_TOP_BAR {
        flags.insert(0, Flag::TopBar);
        if c.ui.show_top_bar {
            flags.insert(1, Flag::StartWithWindows);
        }
    }
    for flag in flags {
        let (title, desc) = flag.texts();
        col = col.push(w::toggle(
            ui,
            title,
            desc,
            flag.get(c),
            Message::Toggle(flag),
        ));
    }
    col.push(w::muted(ui, ui.t(s::SAVED_AUTOMATICALLY))).into()
}

/// Two big cards, each language written in its own script.
pub fn language_choices(app: &App, ui: Ui) -> Element<'_, Message> {
    let current = app.config.ui.language;
    let card = |lang: UiLanguage, name: &'static str, line: &'static str| {
        w::choice(
            ui,
            current == lang,
            name,
            vec![w::muted(ui, line).into()],
            Message::SetLanguage(lang),
        )
    };
    column![
        card(UiLanguage::Bangla, "বাংলা", "সব লেখা বাংলায় দেখাবে"),
        card(
            UiLanguage::English,
            "English",
            "Everything is shown in English"
        ),
    ]
    .spacing(ui.gap(14.0))
    .into()
}

/// The four sizes, each with a sample in that size, then the preview.
pub fn text_size_choices(app: &App, ui: Ui) -> Element<'_, Message> {
    let current = app.config.ui.text_size;
    let mut col = column![].spacing(ui.gap(14.0));
    for size in TextSize::ALL {
        let sample = w::txt("আমি বাংলায় লিখি  Aa", 18.0 * size.scale()).color(ui.c.text);
        col = col.push(w::choice(
            ui,
            current == size,
            ui.t(text_size_name(size)),
            vec![sample.into()],
            Message::SetTextSize(size),
        ));
    }
    col.push(w::bold(ui.t(s::PREVIEW_HEADING), ui.body()).color(ui.c.text))
        .push(candidate_preview(app, ui))
        .into()
}

/// A mock of the suggestion window at the chosen size.
fn candidate_preview(app: &App, ui: Ui) -> Element<'_, Message> {
    // Points to pixels.
    let size = app.config.ui.text_size.candidate_points() * 4.0 / 3.0;
    let mut list = column![].spacing(2.0);
    if app.config.ui.show_typed_letters {
        list =
            list.push(container(w::txt("ami", size * 0.8).color(ui.c.muted)).padding([2.0, 10.0]));
    }
    for (i, word) in app.preview_candidates.iter().enumerate() {
        let label = w::txt(format!("{}. {word}", ui.num(i + 1)), size);
        let item = container(label).padding([4.0, 10.0]).width(Length::Fill);
        list = list.push(if i == 0 {
            item.style(style::candidate_selected(ui.c))
        } else {
            item.style(move |_: &iced::Theme| iced::widget::container::Style {
                text_color: Some(ui.c.text),
                ..Default::default()
            })
        });
    }
    row![
        container(list)
            .padding(6.0)
            .width(size * 8.0)
            .style(style::candidate_window(ui.c))
    ]
    .into()
}
