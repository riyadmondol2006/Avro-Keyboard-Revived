//! Look page: interface language, text size (with a live preview of the
//! suggestion list), high contrast, the floating bar.

use avro_shared::{TextSize, UiLanguage};
use iced::widget::{column, container};
use iced::{Element, Length};

use super::strings as s;
use super::style;
use super::widgets::{self as w, Row, Ui};
use super::{App, Flag, Message, text_size_name};

pub fn view(app: &App, ui: Ui) -> Element<'_, Message> {
    let toggle = |flag: Flag| {
        let (title, desc) = flag.texts();
        Row::toggle(
            ui,
            title,
            desc,
            flag.get(&app.config),
            Message::Toggle(flag),
        )
    };
    let mut parts = vec![
        w::section(ui, ui.t(s::LOOK_LANGUAGE), language_choices(app, ui)),
        w::section(ui, ui.t(s::LOOK_TEXT_SIZE), text_size_choices(app, ui)),
    ];
    if app.windows {
        parts.push(w::section(
            ui,
            ui.t(s::LOOK_BAR),
            w::group(
                ui,
                vec![toggle(Flag::TopBar), toggle(Flag::StartWithWindows)],
            ),
        ));
    }
    parts.push(w::section(
        ui,
        ui.t(s::LOOK_SCREEN),
        w::group(
            ui,
            vec![
                toggle(Flag::HighContrast),
                toggle(Flag::ModeBanner),
                toggle(Flag::TypedLetters),
            ],
        ),
    ));
    w::page(ui, s::NAV_LOOK, parts)
}

/// Each language written in its own script.
pub fn language_choices(app: &App, ui: Ui) -> Element<'_, Message> {
    let current = app.config.ui.language;
    let choice = |lang, name| (name, current == lang, Message::SetLanguage(lang));
    w::segments(
        ui,
        [
            choice(UiLanguage::Bangla, "বাংলা"),
            choice(UiLanguage::English, "English"),
        ],
    )
}

/// The four sizes, then the suggestion list at the chosen one.
pub fn text_size_choices(app: &App, ui: Ui) -> Element<'_, Message> {
    let current = app.config.ui.text_size;
    let sizes = w::segments(
        ui,
        TextSize::ALL.map(|size| {
            (
                ui.t(text_size_name(size)),
                current == size,
                Message::SetTextSize(size),
            )
        }),
    );
    let preview = column![
        w::note(ui, ui.t(s::PREVIEW_HEADING)),
        candidate_preview(app, ui)
    ]
    .spacing(ui.gap(10.0));
    column![sizes, w::card(ui, preview)]
        .spacing(ui.gap(12.0))
        .into()
}

/// A picture of the suggestion list at the chosen size (drawn like the real
/// one, see `avro-tsf/src/candidate.rs`).
fn candidate_preview(app: &App, ui: Ui) -> Element<'_, Message> {
    // Points to pixels.
    let size = app.config.ui.text_size.candidate_points() * 4.0 / 3.0;
    let pad = [size * 0.18, size * 0.5];
    let mut list = column![];
    if app.config.ui.show_typed_letters {
        list = list.push(container(w::txt("ami", size * 0.62).color(ui.c.muted)).padding(pad));
    }
    for (i, word) in app.preview_candidates.iter().enumerate() {
        list = list.push(if i == 0 {
            container(w::bold(word.as_str(), size))
                .padding(pad)
                .width(Length::Fill)
                .style(style::chosen(ui.c))
        } else {
            container(w::txt(word.as_str(), size).color(ui.c.text)).padding(pad)
        });
    }
    container(list)
        .padding(5)
        .width(size * 7.0)
        .style(style::group(ui.c))
        .into()
}
