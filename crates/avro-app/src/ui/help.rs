//! Help page (the typing rules, updates, the welcome guide, website and
//! problem files) and the page with the Avro Phonetic rules, which can be
//! printed.

use iced::widget::{column, container, row};
use iced::{Alignment, Element, Length};

use super::cheatsheet;
use super::icons::Glyph;
use super::strings as s;
use super::style;
use super::widgets::{self as w, Row, Ui};
use super::{App, Message, Page, updates};

pub fn view(app: &App, ui: Ui) -> Element<'_, Message> {
    let nav =
        |glyph, title, desc, msg| Row::nav(ui, Some(glyph), ui.t(title), Some(ui.t(desc)), msg);
    let learn = w::group(
        ui,
        vec![
            nav(
                Glyph::Keyboard,
                s::HELP_CHEAT_SHEET,
                s::HELP_CHEAT_SHEET_DESC,
                Message::Nav(Page::Rules),
            ),
            nav(
                Glyph::Home,
                s::HELP_WELCOME_AGAIN,
                s::HELP_WELCOME_AGAIN_DESC,
                Message::ShowWelcome,
            ),
        ],
    );
    let more = w::group(
        ui,
        vec![
            nav(
                Glyph::Help,
                s::HELP_WEBSITE,
                s::HELP_WEBSITE_DESC,
                Message::OpenWebsite,
            ),
            nav(
                Glyph::Words,
                s::HELP_LOGS,
                s::HELP_LOGS_DESC,
                Message::OpenLogs,
            ),
        ],
    );
    let mut parts = vec![
        learn,
        w::section(ui, ui.t(s::ABOUT_HEADING), updates::section(app, ui)),
        w::section(ui, ui.t(s::HELP_MORE), more),
    ];
    if let Some(n) = &app.help_notice {
        parts.push(n.view(ui));
    }
    w::page(ui, s::NAV_HELP, parts)
}

/// What to type for each Bangla letter.
pub fn rules(app: &App, ui: Ui) -> Element<'_, Message> {
    let mut parts = vec![
        w::muted(ui, ui.t(s::HELP_CHEAT_SHEET_INTRO)).into(),
        w::secondary(ui, ui.t(s::HELP_PRINT), Some(Message::PrintCheatSheet)),
    ];
    if let Some(n) = &app.help_notice {
        parts.push(n.view(ui));
    }
    parts.extend(app.cheat.iter().map(|g| rule_group(ui, g)));
    w::page(ui, s::HELP_CHEAT_SHEET, parts)
}

fn rule_group<'a>(ui: Ui, group: &cheatsheet::Group) -> Element<'a, Message> {
    let cells = row(group.entries.iter().map(|e| {
        let cell = column![
            w::txt(e.bangla.clone(), ui.h1()).color(ui.c.text),
            w::bold(cheatsheet::typed_label(e), ui.body()).color(ui.c.focus),
        ]
        .align_x(Alignment::Center)
        .width(Length::Fill);
        container(cell)
            .width(ui.body() * 5.6)
            .padding([ui.gap(6.0), 0.0])
            .into()
    }))
    .wrap();
    let mut col = column![].spacing(ui.gap(8.0));
    if let Some(note) = group.note {
        col = col.push(w::note(ui, ui.t(note)));
    }
    let card = container(col.push(cells))
        .padding(ui.gap(14.0))
        .width(Length::Fill)
        .style(style::group(ui.c));
    w::section(ui, ui.t(group.title), card)
}
