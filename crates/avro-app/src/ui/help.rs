//! Help page: switching between Bangla and English, about & updates,
//! more help (welcome guide, problem reports, website) and the Avro
//! Phonetic cheat sheet (printable), which is long and therefore last.

use iced::widget::{column, container, row};
use iced::{Alignment, Element, Length};

use super::cheatsheet;
use super::strings as s;
use super::style;
use super::widgets::{self as w, Ui};
use super::{App, Message, switching, updates};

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
        w::secondary(
            ui,
            ui.t(s::CONVERT_TITLE),
            Some(Message::Nav(super::Page::Convert))
        ),
        w::muted(ui, ui.t(s::HOME_CONVERT_DESC)),
        w::secondary(ui, ui.t(s::HELP_LOGS), Some(Message::OpenLogs)),
        w::muted(ui, ui.t(s::HELP_LOGS_DESC)),
        w::secondary(ui, ui.t(s::HELP_WEBSITE), Some(Message::OpenWebsite)),
        w::muted(ui, ui.t(s::HELP_WEBSITE_DESC)),
    ]
    .spacing(ui.gap(14.0));

    column![
        w::h1(ui, ui.t(s::NAV_HELP)),
        w::card(ui, switching::view(app, ui)),
        w::card(ui, updates::section(app, ui)),
        w::card(ui, more),
        w::card(ui, cheat),
    ]
    .spacing(ui.gap(20.0))
    .into()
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
