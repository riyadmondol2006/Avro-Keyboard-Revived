//! The welcome guide: one question per screen, big Back/Next buttons.
//!
//! 1. interface language  2. text size  3. typing style
//! 4. turn on the keyboard  5. practice, then Finish

use iced::widget::{column, container, progress_bar, row, space};
use iced::{Alignment, Element, Length};

use super::strings as s;
use super::style::{self, NoticeKind};
use super::widgets::{self as w, Ui};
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
        app.logo(ui.gap(56.0)),
        column![
            w::bold(ui.t(s::WELCOME_TITLE), ui.body() * 1.15).color(ui.c.text),
            w::bold(step_text, ui.body()).color(ui.c.primary_text()),
        ]
        .spacing(ui.gap(2.0))
        .width(Length::Fill),
        w::secondary(ui, ui.t(close_label), Some(Message::WelcomeFinish)),
    ]
    .spacing(ui.gap(16.0))
    .align_y(Alignment::Center);
    let progress = progress_bar(0.0..=Welcome::STEPS as f32, (step + 1) as f32)
        .length(Length::Fill)
        .girth(ui.gap(10.0))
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
        0 => look::language_choices(app, ui),
        1 => look::text_size_choices(app, ui),
        2 => typing::layout_choices(app, ui),
        3 => column![
            home::status_card(app, ui),
            w::card(ui, switching::view(app, ui))
        ]
        .spacing(ui.gap(20.0))
        .into(),
        // The note about updates comes first so it is seen before "Finish".
        _ => column![
            w::secondary(ui, ui.t(s::WELCOME_FILL_IN), Some(Message::WelcomeFill)),
            practice::practice_box(app, ui),
        ]
        .spacing(ui.gap(18.0))
        .into(),
    };
    let mut page = column![w::h1(ui, ui.t(question)), w::muted(ui, desc)].spacing(ui.gap(18.0));
    if step + 1 == Welcome::STEPS {
        page = page.push(w::notice(
            ui,
            NoticeKind::Info,
            ui.t(s::WELCOME_UPDATES_NOTE),
            None,
        ));
    }
    if let Some(e) = &app.save_error {
        page = page.push(super::Notice::error(s::SAVE_FAILED, e.clone()).view(ui));
    }
    page = page.push(body);
    let content = w::scroll(
        ui,
        container(container(page).max_width(ui.content_max_width()))
            .center_x(Length::Fill)
            .padding([ui.gap(8.0), ui.gap(32.0)]),
    );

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
        container(column![header, progress].spacing(ui.gap(14.0)))
            .padding([ui.gap(20.0), ui.gap(32.0)]),
        content,
        container(footer)
            .padding([ui.gap(16.0), ui.gap(32.0)])
            .style(style::card(ui.c))
            .width(Length::Fill),
    ]
    .into()
}
