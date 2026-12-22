//! The welcome guide: one question per screen, big Back/Next buttons.
//!
//! 1. interface language  2. text size  3. typing style
//! 4. turn on the keyboard  5. practice, then Finish

use avro_shared::UiLanguage;
use iced::widget::{column, container, progress_bar, row, space};
use iced::{Alignment, Element, Length, Padding};

use super::strings as s;
use super::style;
use super::widgets::{self as w, Row, Ui};
use super::{App, Message, WELCOME_SENTENCE, Welcome, home, look, practice, switching, typing};

pub fn view(app: &App, welcome: Welcome, ui: Ui) -> Element<'_, Message> {
    let step = welcome.step.min(Welcome::STEPS - 1);
    let step_text = ui.fill(
        s::WELCOME_STEP,
        &[&ui.num(step + 1), &ui.num(Welcome::STEPS)],
    );
    let close_label = if welcome.from_help {
        s::WELCOME_CLOSE
    } else {
        s::WELCOME_SKIP
    };
    let header = row![
        app.logo(ui.gap(38.0)),
        column![
            w::bold(ui.t(s::APP_NAME), ui.body()).color(ui.c.text),
            w::note(ui, step_text),
        ]
        .width(Length::Fill),
        w::link(ui, ui.t(close_label), Message::WelcomeFinish),
    ]
    .spacing(ui.gap(12.0))
    .align_y(Alignment::Center);
    let progress = progress_bar(0.0..=Welcome::STEPS as f32, (step + 1) as f32)
        .length(Length::Fill)
        .girth(5)
        .style(style::progress(ui.c));

    let (question, desc) = match step {
        0 => (
            s::WELCOME_LANGUAGE_Q,
            ui.t(s::WELCOME_LANGUAGE_DESC).to_string(),
        ),
        1 => (s::WELCOME_SIZE_Q, ui.t(s::WELCOME_SIZE_DESC).to_string()),
        2 => (
            s::WELCOME_TYPING_Q,
            ui.t(s::WELCOME_TYPING_DESC).to_string(),
        ),
        3 => (
            s::WELCOME_ENABLE_Q,
            ui.t(s::WELCOME_ENABLE_DESC).to_string(),
        ),
        _ => (
            s::WELCOME_PRACTICE_Q,
            ui.fill(s::WELCOME_PRACTICE_DESC, &[WELCOME_SENTENCE]),
        ),
    };
    let body: Element<'_, Message> = match step {
        0 => language(app, ui),
        1 => look::text_size_choices(app, ui),
        2 => typing::layout_choices(app, ui),
        // One thing at a time: how to switch only once typing is ready, so
        // the fix-it buttons stay in view until then.
        3 if matches!(app.im.status, Some(crate::platform::ImStatus::Ready)) => column![
            home::status_card(app, ui),
            w::section(ui, ui.t(s::SWITCH_TITLE), switching::view(app, ui))
        ]
        .spacing(ui.gap(20.0))
        .into(),
        3 => home::status_card(app, ui),
        _ => column![
            practice::practice_box(app, ui),
            w::link(ui, ui.t(s::WELCOME_FILL_IN), Message::WelcomeFill),
        ]
        .spacing(ui.gap(12.0))
        .into(),
    };
    let mut page = column![w::h1(ui, ui.t(question)), w::muted(ui, desc)].spacing(ui.gap(10.0));
    if let Some(e) = &app.save_error {
        page = page.push(super::Notice::error(s::SAVE_FAILED, e.clone()).view(ui));
    }
    page = page.push(container(body).padding(Padding {
        top: ui.gap(8.0),
        ..Padding::ZERO
    }));
    let content = w::scroll(ui, centred(ui, page, ui.gap(16.0), ui.gap(24.0)));

    let back: Element<'_, Message> = if step > 0 {
        w::secondary(ui, ui.t(s::WELCOME_BACK), Some(Message::WelcomeBack))
    } else {
        space().into()
    };
    let next = if step + 1 < Welcome::STEPS {
        w::primary(ui, ui.t(s::WELCOME_NEXT), Some(Message::WelcomeNext))
    } else {
        w::primary(ui, ui.t(s::WELCOME_FINISH), Some(Message::WelcomeFinish))
    };
    let footer = row![back, space().width(Length::Fill), next].align_y(Alignment::Center);

    column![
        centred(
            ui,
            column![header, progress].spacing(ui.gap(12.0)),
            ui.gap(18.0),
            ui.gap(10.0)
        ),
        content,
        container(space())
            .width(Length::Fill)
            .height(ui.c.hairline())
            .style(style::fill(ui.c.line)),
        centred(ui, footer, ui.gap(14.0), ui.gap(14.0)).style(style::fill(ui.c.surface)),
    ]
    .into()
}

/// As wide as a page may be, in the middle of the window.
fn centred<'a>(
    ui: Ui,
    content: impl Into<Element<'a, Message>>,
    top: f32,
    bottom: f32,
) -> iced::widget::Container<'a, Message> {
    let side = ui.gap(28.0);
    container(container(content).max_width(ui.content_max_width()))
        .center_x(Length::Fill)
        .padding(Padding {
            top,
            bottom,
            left: side,
            right: side,
        })
}

/// Two rows, each language written in its own script.
fn language(app: &App, ui: Ui) -> Element<'_, Message> {
    let choice = |lang, name| {
        Row::radio(
            ui,
            app.config.ui.language == lang,
            name,
            None,
            Message::SetLanguage(lang),
        )
    };
    w::group(
        ui,
        vec![
            choice(UiLanguage::Bangla, "বাংলা"),
            choice(UiLanguage::English, "English"),
        ],
    )
}
