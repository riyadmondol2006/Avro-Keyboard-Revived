//! "Learn to type" page: guided lessons, or a free practice box (type
//! English letters, see Bangla, copy it).

use avro_core::PHONETIC_LAYOUT_ID;
use iced::widget::{button, column, container, row, text_input};
use iced::{Alignment, Element, Length};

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
    let tabs = w::segments(
        ui,
        vec![
            (
                s::LEARN_LESSONS,
                mode == LearnMode::Lessons,
                Message::LearnMode(LearnMode::Lessons),
            ),
            (
                s::LEARN_FREE,
                mode == LearnMode::Free,
                Message::LearnMode(LearnMode::Free),
            ),
        ],
    );
    let mut col = column![w::h1(ui, ui.t(s::NAV_PRACTICE)), tabs].spacing(ui.gap(18.0));
    match mode {
        LearnMode::Lessons => {
            if let Some(name) = fixed_layout_name(app, ui) {
                col = col.push(w::notice(
                    ui,
                    NoticeKind::Info,
                    ui.fill(s::LESSON_PHONETIC_ONLY, &[&name]),
                    None,
                ));
            }
            col.push(lessons::view(app, ui)).into()
        }
        LearnMode::Free => free(app, ui, col),
    }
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

fn free<'a>(
    app: &'a App,
    ui: Ui,
    mut col: iced::widget::Column<'a, Message>,
) -> Element<'a, Message> {
    col = col.push(w::muted(ui, ui.t(s::PRACTICE_INTRO)));
    if let Some(note) = layout_note(app, ui) {
        col = col.push(note);
    }
    col = col.push(practice_box(app, ui));

    let chips = EXAMPLES.iter().fold(row![].spacing(ui.gap(12.0)), |r, ex| {
        r.push(
            button(w::bold(*ex, ui.body()))
                .padding([ui.gap(10.0), ui.gap(20.0)])
                .style(style::chip_button(ui.c))
                .on_press(Message::PracticeExample(ex)),
        )
    });
    col = col.push(
        column![
            w::bold(ui.t(s::PRACTICE_EXAMPLES), ui.body()).color(ui.c.text),
            chips.wrap().vertical_spacing(ui.gap(12.0))
        ]
        .spacing(ui.gap(10.0)),
    );
    col = col.push(w::link(
        ui,
        ui.t(s::PRACTICE_SEE_RULES),
        Message::Nav(super::Page::Help),
    ));
    col.into()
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
    let input = column![
        w::bold(ui.t(s::PRACTICE_INPUT_LABEL), ui.body()).color(ui.c.text),
        text_input(ui.t(s::PRACTICE_PLACEHOLDER), &p.input)
            .id(PRACTICE_INPUT)
            .on_input(Message::PracticeInput)
            .size(ui.body() * 1.3)
            .font(w::font_for(
                if p.input.is_empty() {
                    ui.t(s::PRACTICE_PLACEHOLDER)
                } else {
                    &p.input
                },
                false,
            ))
            .padding(ui.gap(14.0))
            .style(style::input(ui.c)),
    ]
    .spacing(ui.gap(8.0));
    let output_text = if p.output.trim().is_empty() {
        w::txt(ui.t(s::PRACTICE_OUTPUT_EMPTY), ui.body()).color(ui.c.muted)
    } else {
        w::txt(p.output.as_str(), ui.huge()).color(ui.c.text)
    };
    let output = container(output_text)
        .padding(ui.gap(20.0))
        .width(Length::Fill)
        .height(Length::Shrink)
        .align_y(Alignment::Center)
        .style(style::output_box(ui.c));
    let has_output = !p.output.trim().is_empty();
    let buttons = row![
        w::primary(
            ui,
            ui.t(s::PRACTICE_COPY),
            has_output.then_some(Message::PracticeCopy)
        ),
        w::secondary(
            ui,
            ui.t(s::PRACTICE_CLEAR),
            (!p.input.is_empty()).then_some(Message::PracticeClear)
        ),
    ]
    .spacing(ui.gap(14.0))
    .wrap()
    .vertical_spacing(ui.gap(12.0));
    let mut col = column![
        input,
        column![
            w::bold(ui.t(s::PRACTICE_OUTPUT_LABEL), ui.body()).color(ui.c.text),
            output
        ]
        .spacing(ui.gap(8.0)),
        buttons,
    ]
    .spacing(ui.gap(16.0));
    if p.copied {
        let msg = if cfg!(target_os = "macos") {
            s::PRACTICE_COPIED_MAC
        } else {
            s::PRACTICE_COPIED
        };
        col = col.push(w::notice(ui, NoticeKind::Ok, ui.t(msg), None));
    }
    col.into()
}
