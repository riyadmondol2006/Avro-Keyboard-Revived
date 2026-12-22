//! "Learn to type" page: guided lessons, or a free practice box (type
//! English letters, see Bangla, copy it).

use avro_core::PHONETIC_LAYOUT_ID;
use iced::widget::{column, container, text_input};
use iced::{Element, Length};

use super::strings as s;
use super::style::{self, NoticeKind};
use super::widgets::{self as w, Ui};
use super::{App, LearnMode, Message, PRACTICE_INPUT, lessons, typing};

/// Example sentences (spelled so that the plain conversion is correct Bangla).
pub const EXAMPLES: [&str; 4] = [
    "ami tOmake bhalObasi",
    "kemon achen?",
    "amar sOnar bangla",
    "bangladesh",
];

pub fn view(app: &App, ui: Ui) -> Element<'_, Message> {
    let mode = app.learn_mode;
    let tab = |label, m| (ui.t(label), mode == m, Message::LearnMode(m));
    let tabs = w::segments(
        ui,
        [
            tab(s::LEARN_LESSONS, LearnMode::Lessons),
            tab(s::LEARN_FREE, LearnMode::Free),
        ],
    );
    let mut parts = vec![tabs];
    match mode {
        LearnMode::Lessons => {
            if let Some(name) = fixed_layout_name(app, ui) {
                parts.push(w::notice(
                    ui,
                    NoticeKind::Info,
                    ui.fill(s::LESSON_PHONETIC_ONLY, &[&name]),
                    None,
                ));
            }
            parts.push(lessons::view(app, ui));
        }
        LearnMode::Free => free(app, ui, &mut parts),
    }
    w::page(ui, s::NAV_PRACTICE, parts)
}

/// Name of the fixed keyboard in use, if not Avro Phonetic.
fn fixed_layout_name(app: &App, ui: Ui) -> Option<String> {
    let id = app.config.typing.layout.as_str();
    if id == PHONETIC_LAYOUT_ID {
        return None;
    }
    app.layouts
        .iter()
        .find(|l| l.id == id)
        .map(|l| typing::display_name(ui, l))
}

fn free<'a>(app: &'a App, ui: Ui, parts: &mut Vec<Element<'a, Message>>) {
    parts.extend(layout_note(app, ui));
    parts.push(practice_box(app, ui));
    let examples = EXAMPLES
        .iter()
        .map(|ex| w::secondary(ui, *ex, Some(Message::PracticeExample(ex))))
        .collect();
    parts.push(w::section(
        ui,
        ui.t(s::PRACTICE_EXAMPLES),
        w::buttons(ui, examples),
    ));
    parts.push(w::link(
        ui,
        ui.t(s::PRACTICE_SEE_RULES),
        Message::Nav(super::Page::Rules),
    ));
}

/// Notes about the current typing style, if it is not plain phonetic.
fn layout_note<'a>(app: &'a App, ui: Ui) -> Option<Element<'a, Message>> {
    let typing = &app.config.typing;
    if typing.output_bijoy {
        return Some(w::notice(
            ui,
            NoticeKind::Info,
            ui.t(s::PRACTICE_BIJOY_NOTE),
            None,
        ));
    }
    if typing.layout != PHONETIC_LAYOUT_ID
        && let Some(layout) = app.layouts.iter().find(|l| l.id == typing.layout)
    {
        return Some(w::notice(
            ui,
            NoticeKind::Info,
            ui.fill(s::PRACTICE_FIXED_NOTE, &[&typing::display_name(ui, layout)]),
            None,
        ));
    }
    None
}

/// Input box, big Bangla output, copy and clear buttons. Shared with the
/// welcome guide.
pub fn practice_box(app: &App, ui: Ui) -> Element<'_, Message> {
    let p = &app.practice;
    let shown = if p.input.is_empty() {
        ui.t(s::PRACTICE_PLACEHOLDER)
    } else {
        &p.input
    };
    let input = column![
        w::body(ui, ui.t(s::PRACTICE_INPUT_LABEL)),
        text_input(ui.t(s::PRACTICE_PLACEHOLDER), &p.input)
            .id(PRACTICE_INPUT)
            .on_input(Message::PracticeInput)
            .size(ui.body() * 1.2)
            .font(w::font_for(shown, false))
            .padding([ui.gap(11.0), ui.gap(14.0)])
            .style(style::input(ui.c)),
    ]
    .spacing(ui.gap(6.0));
    let output_text = if p.output.trim().is_empty() {
        w::muted(ui, ui.t(s::PRACTICE_OUTPUT_EMPTY))
    } else {
        w::txt(p.output.as_str(), ui.huge()).color(ui.c.text)
    };
    let output = container(output_text)
        .padding([ui.gap(14.0), ui.gap(18.0)])
        .width(Length::Fill)
        .style(style::tint(ui.c));
    let has_output = !p.output.trim().is_empty();
    let buttons = w::buttons(
        ui,
        vec![
            w::primary(
                ui,
                ui.t(s::PRACTICE_COPY),
                has_output.then_some(Message::PracticeCopy),
            ),
            w::secondary(
                ui,
                ui.t(s::PRACTICE_CLEAR),
                (!p.input.is_empty()).then_some(Message::PracticeClear),
            ),
        ],
    );
    let mut col = column![input, output, buttons].spacing(ui.gap(14.0));
    if p.copied {
        let msg = if cfg!(target_os = "macos") {
            s::PRACTICE_COPIED_MAC
        } else {
            s::PRACTICE_COPIED
        };
        col = col.push(w::notice(ui, NoticeKind::Ok, ui.t(msg), None));
    }
    w::card(ui, col)
}
