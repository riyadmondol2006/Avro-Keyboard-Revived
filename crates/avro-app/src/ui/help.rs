//! Help page: switching languages, turning the keyboard on, the Avro
//! Phonetic cheat sheet (printable), logs and the project website.

use iced::widget::{column, container, row};
use iced::{Alignment, Element, Length};

use super::cheatsheet;
use super::strings as s;
use super::style::{self, NoticeKind};
use super::widgets::{self as w, Ui};
use super::{App, Message};
use crate::platform::{self, ImStatus};

pub fn view(app: &App, ui: Ui) -> Element<'_, Message> {
    let mut cheat = column![
        w::h2(ui, ui.t(s::HELP_CHEAT_SHEET)),
        w::muted(ui, ui.t(s::HELP_CHEAT_SHEET_INTRO)),
        w::primary(ui, ui.t(s::HELP_PRINT), Some(Message::PrintCheatSheet)),
    ]
    .spacing(ui.gap(14.0));
    if let Some(n) = &app.help_notice {
        cheat = cheat.push(n.view(ui));
    }
    for group in &app.cheat {
        cheat = cheat.push(cheat_group(ui, group));
    }

    let more = column![
        w::h2(ui, ui.t(s::HELP_MORE)),
        w::secondary(ui, ui.t(s::HELP_WELCOME_AGAIN), Some(Message::ShowWelcome)),
        w::secondary(ui, ui.t(s::HELP_LOGS), Some(Message::OpenLogs)),
        w::muted(ui, ui.t(s::HELP_LOGS_DESC)),
        w::secondary(ui, ui.t(s::HELP_WEBSITE), Some(Message::OpenWebsite)),
        w::muted(
            ui,
            format!("{}  {}", ui.t(s::HELP_WEBSITE_DESC), avro_shared::HOMEPAGE)
        ),
    ]
    .spacing(ui.gap(14.0));

    column![
        w::h1(ui, ui.t(s::NAV_HELP)),
        w::card(ui, how_to_switch(ui)),
        w::card(ui, input_method(app, ui)),
        w::card(ui, cheat),
        w::card(ui, more),
    ]
    .spacing(ui.gap(20.0))
    .into()
}

/// "How to switch between Bangla and English", in large letters.
pub fn how_to_switch<'a>(ui: Ui) -> Element<'a, Message> {
    let (bn, en) = platform::how_to_switch();
    let sentence = match ui.lang {
        avro_shared::UiLanguage::Bangla => bn,
        avro_shared::UiLanguage::English => en,
    };
    let mut col = column![w::h2(ui, ui.t(s::HOW_TO_SWITCH))].spacing(ui.gap(10.0));
    if !sentence.is_empty() {
        col = col.push(w::bold(sentence, ui.h2()).color(ui.c.text));
    }
    col.into()
}

/// Status of the input method with the buttons to turn it on. Shared with
/// the welcome guide.
pub fn input_method(app: &App, ui: Ui) -> Element<'_, Message> {
    let im = &app.im;
    let (kind, text) = match (&im.status, im.checking) {
        (_, true) | (None, _) => (NoticeKind::Info, s::IM_CHECKING),
        (Some(ImStatus::Ready), _) => (NoticeKind::Ok, s::IM_READY),
        (Some(ImStatus::NeedsEnabling), _) => (NoticeKind::Info, s::IM_NEEDS_ENABLING),
        (Some(ImStatus::NotInstalled), _) => (NoticeKind::Error, s::IM_NOT_INSTALLED),
        (Some(ImStatus::Unknown(_)), _) => (NoticeKind::Info, s::IM_UNKNOWN),
    };
    let mut col = column![
        w::h2(ui, ui.t(s::IM_HEADING)),
        w::notice(ui, kind, ui.t(text), None)
    ]
    .spacing(ui.gap(14.0));

    let ready = matches!(im.status, Some(ImStatus::Ready));
    let can_enable =
        !im.enabling && !im.checking && !matches!(im.status, Some(ImStatus::NotInstalled));
    let mut buttons = row![].spacing(ui.gap(14.0));
    if !ready {
        let label = if im.enabling {
            s::IM_ENABLING
        } else {
            s::IM_ENABLE
        };
        buttons = buttons.push(w::primary(
            ui,
            ui.t(label),
            can_enable.then_some(Message::ImEnable),
        ));
    }
    buttons = buttons.push(w::secondary(
        ui,
        ui.t(s::IM_OPEN_SETTINGS),
        Some(Message::ImOpenSettings),
    ));
    buttons = buttons.push(w::secondary(
        ui,
        ui.t(s::IM_CHECK_AGAIN),
        (!im.checking).then_some(Message::ImRefresh),
    ));
    col = col.push(buttons.wrap().vertical_spacing(ui.gap(12.0)));
    if let Some(n) = &im.notice {
        col = col.push(n.view(ui));
    }
    col.into()
}

fn cheat_group<'a>(ui: Ui, group: &cheatsheet::Group) -> Element<'a, Message> {
    let mut col =
        column![w::bold(ui.t(group.title), ui.body() * 1.15).color(ui.c.text)].spacing(ui.gap(8.0));
    if let Some(note) = group.note {
        col = col.push(w::muted(ui, ui.t(note)));
    }
    let cell_width = 132.0 * ui.scale;
    let cells = group
        .entries
        .iter()
        .fold(row![].spacing(ui.gap(10.0)), |r, e| {
            let cell = column![
                w::bold(cheatsheet::typed_label(e), ui.body()).color(ui.c.text),
                w::txt(e.bangla.clone(), ui.h1()).color(ui.c.text),
            ]
            .spacing(ui.gap(2.0))
            .align_x(Alignment::Center)
            .width(Length::Fill);
            r.push(
                container(cell)
                    .width(cell_width)
                    .padding(ui.gap(8.0))
                    .style(style::card(ui.c)),
            )
        });
    col.push(cells.wrap().vertical_spacing(ui.gap(10.0))).into()
}
