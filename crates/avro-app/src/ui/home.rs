//! Home page: is Bangla typing ready (with one giant button to fix it),
//! how to switch between Bangla and English, and a way into the lessons.

use iced::widget::{column, container, row};
use iced::{Alignment, Element, Length};

use super::icons::{self, Glyph};
use super::strings as s;
use super::style::{self, NoticeKind};
use super::widgets::{self as w, Ui};
use super::{App, Flag, Message, Page, switching};
use crate::platform::ImStatus;

pub fn view(app: &App, ui: Ui) -> Element<'_, Message> {
    let mut page = column![w::h1(ui, ui.t(s::NAV_HOME))].spacing(ui.gap(22.0));
    if let Some(n) = &app.config_notice {
        page = page.push(n.view(ui));
    }
    page.push(status_card(app, ui))
        .push(w::card(ui, switching::view(app, ui)))
        .push(learn_card(app, ui))
        .push(convert_card(ui))
        .push(updates_line(app, ui))
        .into()
}

/// Is Bangla typing ready? Shared with the welcome guide.
pub fn status_card(app: &App, ui: Ui) -> Element<'_, Message> {
    let im = &app.im;
    let (kind, title, desc) = match (&im.status, im.checking || im.enabling) {
        (_, true) | (None, _) => (
            NoticeKind::Info,
            s::HOME_CHECKING_TITLE,
            s::HOME_CHECKING_DESC,
        ),
        (Some(ImStatus::Ready), _) => (NoticeKind::Ok, s::HOME_READY_TITLE, s::HOME_READY_DESC),
        (Some(ImStatus::NeedsEnabling), _) => {
            (NoticeKind::Warning, s::HOME_OFF_TITLE, s::HOME_OFF_DESC)
        }
        (Some(ImStatus::NotInstalled), _) => (
            NoticeKind::Error,
            s::HOME_MISSING_TITLE,
            s::HOME_MISSING_DESC,
        ),
        (Some(ImStatus::Unknown(_)), _) => (
            NoticeKind::Warning,
            s::HOME_UNKNOWN_TITLE,
            s::HOME_UNKNOWN_DESC,
        ),
    };
    let busy = im.checking || im.enabling;
    let icon_size = ui.h2() * 1.9;
    let icon: Element<'_, Message> = if busy {
        let (bg, fg) = style::status_colors(ui.c, NoticeKind::Info);
        icons::badge(Glyph::Dots, bg, fg, icon_size)
    } else {
        w::status_icon(ui, kind, icon_size)
    };
    // The icon sits next to the title only, so the explanation can use the
    // whole width even with the biggest text.
    let heading = row![
        icon,
        w::bold(ui.t(title), ui.h2())
            .color(ui.c.text)
            .width(Length::Fill)
    ]
    .spacing(ui.gap(18.0))
    .align_y(Alignment::Center);
    let mut col = column![heading, w::body(ui, ui.t(desc))].spacing(ui.gap(16.0));

    let ready = matches!(im.status, Some(ImStatus::Ready));
    let missing = matches!(im.status, Some(ImStatus::NotInstalled));
    if !ready && !missing {
        let label = if im.enabling {
            s::IM_ENABLING
        } else {
            s::IM_ENABLE
        };
        col = col.push(w::giant(
            ui,
            Glyph::Keyboard,
            ui.t(label),
            (!busy && im.status.is_some()).then_some(Message::ImEnable),
        ));
    }
    if missing {
        col = col.push(w::giant(
            ui,
            Glyph::ArrowRight,
            ui.t(s::HOME_DOWNLOAD_AGAIN),
            Some(Message::OpenUrl(format!(
                "{}/releases/latest",
                avro_shared::HOMEPAGE
            ))),
        ));
    }
    if let Some(n) = &im.notice {
        col = col.push(n.view(ui));
    }
    if !ready {
        // The fallback: the system's own keyboard settings.
        col = col.push(w::muted(ui, ui.t(s::HOME_FALLBACK)));
    }
    let mut buttons = row![].spacing(ui.gap(14.0));
    if !ready {
        buttons = buttons.push(w::secondary(
            ui,
            ui.t(s::IM_OPEN_SETTINGS),
            Some(Message::ImOpenSettings),
        ));
    }
    buttons = buttons.push(w::secondary(
        ui,
        ui.t(s::IM_CHECK_AGAIN),
        (!busy).then_some(Message::ImRefresh),
    ));
    col = col.push(buttons.wrap().vertical_spacing(ui.gap(12.0)));

    container(col)
        .padding(ui.gap(26.0))
        .width(Length::Fill)
        .style(style::status_card(ui.c, kind))
        .into()
}

fn learn_card(app: &App, ui: Ui) -> Element<'_, Message> {
    // Only one filled button on the page: this one when typing is ready.
    let ready = matches!(app.im.status, Some(ImStatus::Ready));
    let heading = row![
        icons::line(Glyph::Learn, ui.c.text, ui.icon() * 1.4),
        column![
            w::h2(ui, ui.t(s::HOME_LEARN_TITLE)),
            w::muted(ui, ui.t(s::HOME_LEARN_DESC))
        ]
        .spacing(ui.gap(4.0))
        .width(Length::Fill)
    ]
    .spacing(ui.gap(16.0))
    .align_y(Alignment::Center);
    let button = w::icon_button(
        ui,
        Glyph::ArrowRight,
        ui.t(s::HOME_LEARN_BUTTON),
        ready,
        Some(Message::Nav(Page::Practice)),
    );
    w::card(ui, column![heading, button].spacing(ui.gap(16.0)))
}

/// "Someone's text shows as Avwg evsjvq?" → the converter.
fn convert_card<'a>(ui: Ui) -> Element<'a, Message> {
    let heading = column![
        w::h2(ui, ui.t(s::HOME_CONVERT_TITLE)),
        w::muted(ui, ui.t(s::HOME_CONVERT_DESC)),
    ]
    .spacing(ui.gap(4.0));
    let button = w::icon_button(
        ui,
        Glyph::ArrowRight,
        ui.t(s::HOME_CONVERT_BUTTON),
        false,
        Some(Message::Nav(super::Page::Convert)),
    );
    w::card(ui, column![heading, button].spacing(ui.gap(16.0)))
}

/// "Updates install by themselves ✓ · Version 1.0.1"
fn updates_line(app: &App, ui: Ui) -> Element<'_, Message> {
    let version = ui.fill(s::VERSION, &[&ui.num(avro_shared::VERSION)]);
    let line = if app.config.updates.automatic {
        row![
            icons::line(Glyph::Check, ui.c.primary_text(), ui.icon()),
            w::body(ui, ui.t(s::HOME_UPDATES_ON)),
            w::muted(ui, format!("·  {version}")),
        ]
    } else {
        row![
            w::body(ui, ui.t(s::HOME_UPDATES_OFF)),
            w::link(
                ui,
                ui.t(s::HOME_UPDATES_TURN_ON),
                Message::Toggle(Flag::AutoUpdate)
            ),
            w::muted(ui, format!("·  {version}")),
        ]
    };
    line.spacing(ui.gap(10.0))
        .align_y(Alignment::Center)
        .wrap()
        .into()
}
