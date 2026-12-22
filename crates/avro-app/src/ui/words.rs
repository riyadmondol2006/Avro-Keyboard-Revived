//! My words page: the user's own autocorrect list and "forget the
//! suggestions I picked".

use avro_core::phonetic::{self, ParserOptions};
use iced::widget::{column, container, row, text_input};
use iced::{Alignment, Element, Length};

use super::strings as s;
use super::style;
use super::widgets::{self as w, Row, Ui};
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
    let mut parts = vec![w::muted(ui, ui.t(s::WORDS_INTRO)).into()];
    // Words from the original Avro Keyboard on this computer, if any.
    if app.original_avro.is_some() {
        parts.push(import(app, ui));
    }
    parts.push(w::section(ui, ui.t(s::WORDS_ADD_HEADING), add(app, ui)));
    let count = ui.num(app.words.entries.len());
    parts.push(w::section(
        ui,
        ui.fill(s::WORDS_LIST_HEADING, &[&count]),
        list(app, ui),
    ));
    if !app.words.choices.is_empty() || app.words.forget_notice.is_some() {
        parts.push(forget(app, ui));
    }
    w::page(ui, s::NAV_WORDS, parts)
}

fn import(app: &App, ui: Ui) -> Element<'_, Message> {
    let label = if app.importing {
        s::IMPORT_BUSY
    } else {
        s::IMPORT_BUTTON
    };
    let ready = !app.importing && app.words.loaded;
    let mut rows = vec![Row::with(
        ui,
        ui.t(s::IMPORT_TITLE),
        Some(ui.t(s::IMPORT_DESC).into()),
        w::primary(ui, ui.t(label), ready.then_some(Message::ImportAvro)),
    )];
    if let Some(n) = &app.import_notice {
        rows.push(Row::plain(n.view(ui)));
    }
    w::group(ui, rows)
}

fn add(app: &App, ui: Ui) -> Element<'_, Message> {
    let words = &app.words;
    let opts = parser_options(&app.config.typing);
    let from = w::labelled_input(
        ui,
        ui.t(s::WORDS_FROM_LABEL),
        ui.t(s::WORDS_FROM_PLACEHOLDER),
        &words.from,
        Message::WordFrom,
        Some(Message::WordAdd),
        ui.body(),
    );
    let to = w::labelled_input(
        ui,
        ui.t(s::WORDS_TO_LABEL),
        ui.t(s::WORDS_TO_PLACEHOLDER),
        &words.to,
        Message::WordTo,
        Some(Message::WordAdd),
        ui.body(),
    );
    let boxes = row![
        container(from).width(Length::FillPortion(2)),
        container(to).width(Length::FillPortion(3)),
    ]
    .spacing(ui.gap(14.0));
    // The second box needs English letters too; the Bangla it gives shows
    // right away.
    let preview: Element<'_, Message> = if words.to.trim().is_empty() {
        w::note(ui, ui.t(s::WORDS_TO_HINT))
            .width(Length::Fill)
            .into()
    } else {
        row![
            w::muted(ui, ui.t(s::WORDS_PREVIEW)),
            w::txt(bangla_preview(&words.to, opts), ui.h2()).color(ui.c.text),
        ]
        .spacing(ui.gap(10.0))
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
    };
    let button = w::primary(
        ui,
        ui.t(s::WORDS_ADD),
        words.loaded.then_some(Message::WordAdd),
    );
    let mut col = column![
        boxes,
        row![preview, button]
            .spacing(ui.gap(14.0))
            .align_y(Alignment::Center),
    ]
    .spacing(ui.gap(14.0));
    if let Some(n) = &words.notice {
        col = col.push(n.view(ui));
        if words.undo.is_some() {
            col = col.push(w::secondary(
                ui,
                ui.t(s::WORDS_UNDO),
                Some(Message::WordUndo),
            ));
        }
    }
    w::card(ui, col)
}

fn list(app: &App, ui: Ui) -> Element<'_, Message> {
    let words = &app.words;
    let opts = parser_options(&app.config.typing);
    let mut rows = Vec::new();
    if words.entries.len() > SEARCH_FROM || !words.search.is_empty() {
        rows.push(Row::plain(
            text_input(ui.t(s::WORDS_SEARCH), &words.search)
                .on_input(Message::WordSearch)
                .size(ui.body())
                .font(w::font_for(
                    if words.search.is_empty() {
                        ui.t(s::WORDS_SEARCH)
                    } else {
                        &words.search
                    },
                    false,
                ))
                .padding([ui.gap(9.0), ui.gap(14.0)])
                .style(style::input(ui.c)),
        ));
    }
    let mut shown = 0;
    for (from, to) in &words.entries {
        let bangla = bangla_preview(to, opts);
        if !matches(&words.search, from, to, &bangla) {
            continue;
        }
        shown += 1;
        rows.push(Row::plain(
            row![
                w::body(ui, from.as_str()).width(Length::FillPortion(2)),
                w::txt(bangla, ui.body() * 1.1)
                    .color(ui.c.text)
                    .width(Length::FillPortion(3)),
                w::link(ui, ui.t(s::WORDS_REMOVE), Message::WordRemove(from.clone())),
            ]
            .spacing(ui.gap(14.0))
            .align_y(Alignment::Center),
        ));
    }
    if words.entries.is_empty() {
        rows.push(Row::plain(w::muted(ui, ui.t(s::WORDS_EMPTY))));
    } else if shown == 0 {
        rows.push(Row::plain(w::muted(ui, ui.t(s::WORDS_NO_MATCH))));
    }
    w::group(ui, rows)
}

/// Lists longer than this can be searched.
const SEARCH_FROM: usize = 8;

/// Forget the suggestions the user picked.
fn forget(app: &App, ui: Ui) -> Element<'_, Message> {
    let words = &app.words;
    let remembered = ui.num(words.choices.len());
    let can = words.loaded && !words.choices.is_empty() && !words.confirm_forget;
    let mut rows = vec![Row::with(
        ui,
        ui.t(s::FORGET_HEADING),
        Some(ui.fill(s::FORGET_DESC, &[&remembered]).into()),
        w::secondary(
            ui,
            ui.t(s::FORGET_BUTTON),
            can.then_some(Message::ForgetAsk),
        ),
    )];
    if words.confirm_forget {
        rows.push(Row::plain(w::question(
            ui,
            s::FORGET_CONFIRM,
            (s::FORGET_YES, Message::ForgetConfirm),
            (s::FORGET_NO, Message::ForgetCancel),
        )));
    }
    if let Some(n) = &words.forget_notice {
        rows.push(Row::plain(n.view(ui)));
    }
    w::group(ui, rows)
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
