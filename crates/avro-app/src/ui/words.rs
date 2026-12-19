//! My words page: the user's own autocorrect list and "forget the
//! suggestions I picked".

use avro_core::phonetic::{self, ParserOptions};
use iced::widget::{column, container, row, text_input};
use iced::{Alignment, Element, Length};

use super::strings as s;
use super::style;
use super::widgets::{self as w, Ui};
use super::{App, Message, parser_options};

/// What a replacement will look like in Bangla (the engine stores the
/// replacement in phonetic spelling and converts it letter by letter).
pub fn bangla_preview(replacement: &str, opts: ParserOptions) -> String {
    phonetic::parse(&phonetic::correct_case(replacement.trim(), opts), opts)
}

/// Does an entry match the search text (typed letters, replacement or its
/// Bangla form)?
pub fn matches(search: &str, from: &str, to: &str, bangla: &str) -> bool {
    let q = search.trim().to_lowercase();
    q.is_empty()
        || from.to_lowercase().contains(&q)
        || to.to_lowercase().contains(&q)
        || bangla.contains(search.trim())
}

pub fn view(app: &App, ui: Ui) -> Element<'_, Message> {
    let words = &app.words;
    let opts = parser_options(&app.config.typing);

    // --- add a word
    let mut add = column![w::h2(ui, ui.t(s::WORDS_ADD_HEADING))].spacing(ui.gap(14.0));
    add = add.push(w::labelled_input(
        ui,
        ui.t(s::WORDS_FROM_LABEL),
        ui.t(s::WORDS_FROM_PLACEHOLDER),
        &words.from,
        Message::WordFrom,
        Some(Message::WordAdd),
        ui.body() * 1.15,
    ));
    // The hint comes before the box: it needs English letters.
    add = add.push(w::muted(ui, ui.t(s::WORDS_TO_HINT)));
    add = add.push(w::labelled_input(
        ui,
        ui.t(s::WORDS_TO_LABEL),
        ui.t(s::WORDS_TO_PLACEHOLDER),
        &words.to,
        Message::WordTo,
        Some(Message::WordAdd),
        ui.body() * 1.15,
    ));
    if !words.to.trim().is_empty() {
        add = add.push(
            row![
                w::bold(ui.t(s::WORDS_PREVIEW), ui.body()).color(ui.c.text),
                w::txt(bangla_preview(&words.to, opts), ui.h1()).color(ui.c.text),
            ]
            .spacing(ui.gap(14.0))
            .align_y(Alignment::Center),
        );
    }
    add = add.push(w::primary(
        ui,
        ui.t(s::WORDS_ADD),
        words.loaded.then_some(Message::WordAdd),
    ));
    if let Some(n) = &words.notice {
        add = add.push(n.view(ui));
        if words.undo.is_some() {
            add = add.push(w::secondary(
                ui,
                ui.t(s::WORDS_UNDO),
                Some(Message::WordUndo),
            ));
        }
    }

    // --- the list
    let count = ui.num(words.entries.len());
    let mut list =
        column![w::h2(ui, ui.fill(s::WORDS_LIST_HEADING, &[&count]))].spacing(ui.gap(14.0));
    if !words.entries.is_empty() {
        list = list.push(
            text_input(ui.t(s::WORDS_SEARCH), &words.search)
                .on_input(Message::WordSearch)
                .size(ui.body())
                .font(w::font_for(&words.search, false))
                .padding(ui.gap(12.0))
                .style(style::input(ui.c)),
        );
    }
    let mut shown = 0;
    for (from, to) in &words.entries {
        let bangla = bangla_preview(to, opts);
        if !matches(&words.search, from, to, &bangla) {
            continue;
        }
        shown += 1;
        let texts = column![
            w::bold(from.as_str(), ui.body() * 1.1).color(ui.c.text),
            w::muted(ui, to.as_str()),
        ]
        .spacing(ui.gap(2.0))
        .width(Length::Fill);
        let line = row![
            texts,
            w::txt(bangla, ui.h2()).color(ui.c.text),
            w::danger(ui, ui.t(s::WORDS_REMOVE), Message::WordRemove(from.clone())),
        ]
        .spacing(ui.gap(16.0))
        .align_y(Alignment::Center);
        list = list.push(container(line).padding([ui.gap(6.0), 0.0]));
    }
    if words.entries.is_empty() {
        list = list.push(w::muted(ui, ui.t(s::WORDS_EMPTY)));
    } else if shown == 0 {
        list = list.push(w::muted(ui, ui.t(s::WORDS_NO_MATCH)));
    }

    // --- forget remembered choices
    let remembered = ui.num(words.choices.len());
    let mut forget = column![
        w::h2(ui, ui.t(s::FORGET_HEADING)),
        w::muted(ui, ui.fill(s::FORGET_DESC, &[&remembered])),
    ]
    .spacing(ui.gap(14.0));
    if words.confirm_forget {
        forget = forget.push(w::bold(ui.t(s::FORGET_CONFIRM), ui.body()).color(ui.c.text));
        forget = forget.push(
            row![
                w::danger(ui, ui.t(s::FORGET_YES), Message::ForgetConfirm),
                w::secondary(ui, ui.t(s::FORGET_NO), Some(Message::ForgetCancel)),
            ]
            .spacing(ui.gap(14.0))
            .wrap()
            .vertical_spacing(ui.gap(12.0)),
        );
    } else {
        forget = forget.push(w::secondary(
            ui,
            ui.t(s::FORGET_BUTTON),
            (words.loaded && !words.choices.is_empty()).then_some(Message::ForgetAsk),
        ));
    }
    if let Some(n) = &words.forget_notice {
        forget = forget.push(n.view(ui));
    }

    let mut page = column![
        w::h1(ui, ui.t(s::NAV_WORDS)),
        w::muted(ui, ui.t(s::WORDS_INTRO)),
    ]
    .spacing(ui.gap(20.0));
    // Words from the original Avro Keyboard on this computer, if any.
    if app.original_avro.is_some() {
        let mut import = column![
            w::h2(ui, ui.t(s::IMPORT_TITLE)),
            w::muted(ui, ui.t(s::IMPORT_DESC)),
            w::primary(
                ui,
                ui.t(if app.importing {
                    s::IMPORT_BUSY
                } else {
                    s::IMPORT_BUTTON
                }),
                (!app.importing && words.loaded).then_some(Message::ImportAvro),
            ),
        ]
        .spacing(ui.gap(14.0));
        if let Some(n) = &app.import_notice {
            import = import.push(n.view(ui));
        }
        page = page.push(w::card(ui, import));
    }
    page.push(w::card(ui, add))
        .push(w::card(ui, list))
        .push(w::card(ui, forget))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_matches_engine_spelling() {
        let o = ParserOptions::default();
        assert_eq!(bangla_preview("bangladesh", o), "বাংলাদেশ");
        assert_eq!(bangla_preview("Bangladesh", o), "বাংলাদেশ");
        assert_eq!(bangla_preview(" Dhaka ", o), "ঢাকা");
    }

    #[test]
    fn search_matches_any_column() {
        assert!(matches("", "bd", "bangladesh", "বাংলাদেশ"));
        assert!(matches("BD", "bd", "bangladesh", "বাংলাদেশ"));
        assert!(matches("glad", "bd", "bangladesh", "বাংলাদেশ"));
        assert!(matches("বাংলা", "bd", "bangladesh", "বাংলাদেশ"));
        assert!(!matches("xyz", "bd", "bangladesh", "বাংলাদেশ"));
    }
}
