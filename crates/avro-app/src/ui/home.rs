//! Home page: is Bangla typing ready (with one big button to fix it), how
//! to switch between Bangla and English, and the way to the other pages.

use iced::widget::{column, row};
use iced::{Alignment, Element, Length};

use super::icons::{self, Glyph};
use super::strings as s;
use super::style::{self, NoticeKind};
use super::widgets::{self as w, Row, Ui};
use super::{App, Flag, Message, Page, switching};
use crate::platform::ImStatus;

pub fn view(app: &App, ui: Ui) -> Element<'_, Message> {
    let mut parts = Vec::new();
    if let Some(n) = &app.config_notice {
        parts.push(n.view(ui));
    }
    parts.push(status_card(app, ui));
    parts.push(w::section(
        ui,
        ui.t(s::SWITCH_TITLE),
        switching::view(app, ui),
    ));
    let mut ways = vec![
        Row::nav(
            ui,
            Some(Glyph::Learn),
            ui.t(s::HOME_LEARN_TITLE),
            Some(ui.t(s::HOME_LEARN_DESC)),
            Message::Nav(Page::Practice),
        ),
        Row::nav(
            ui,
            Some(Glyph::Words),
            ui.t(s::CONVERT_TITLE),
            Some(ui.t(s::HOME_CONVERT_DESC)),
            Message::Nav(Page::Convert),
        ),
    ];
    if !app.config.updates.automatic {
        ways.push(Row::toggle(
            ui,
            s::OPT_AUTO_UPDATE,
            Some(s::HOME_UPDATES_OFF),
            false,
            Message::Toggle(Flag::AutoUpdate),
        ));
    }
    parts.push(w::group(ui, ways));
    w::page(ui, s::NAV_HOME, parts)
}

/// Is Bangla typing ready? Shared with the welcome guide.
pub fn status_card(app: &App, ui: Ui) -> Element<'_, Message> {
    let im = &app.im;
    let busy = im.checking || im.enabling;
    let (kind, title, desc) = match (&im.status, busy) {
        (Some(ImStatus::Ready), _) => (NoticeKind::Ok, s::HOME_READY_TITLE, s::HOME_READY_DESC),
        (_, true) | (None, _) => (
            NoticeKind::Info,
            s::HOME_CHECKING_TITLE,
            s::HOME_CHECKING_DESC,
        ),
        (Some(ImStatus::NeedsEnabling), _) => {
            (NoticeKind::Warning, s::HOME_OFF_TITLE, s::HOME_OFF_DESC)
        }
        (Some(ImStatus::NotInstalled), _) => (
            NoticeKind::Error,
            s::HOME_MISSING_TITLE,
            s::HOME_MISSING_DESC,
        ),
        (Some(ImStatus::Unknown(_)), _) => {
            (NoticeKind::Warning, s::HOME_UNKNOWN_TITLE, s::HOME_OFF_DESC)
        }
    };
    let ready = matches!(im.status, Some(ImStatus::Ready));
    let missing = matches!(im.status, Some(ImStatus::NotInstalled));

    let icon_size = ui.h2() * 2.0;
    let icon = if busy && !ready {
        let (bg, fg) = style::status_colors(ui.c, NoticeKind::Info);
        icons::badge(Glyph::Dots, bg, fg, icon_size)
    } else {
        w::status_icon(ui, kind, icon_size)
    };
    let heading = row![
        icon,
        column![w::h2(ui, ui.t(title)), w::muted(ui, ui.t(desc))]
            .spacing(ui.gap(2.0))
            .width(Length::Fill)
    ]
    .spacing(ui.gap(16.0))
    .align_y(Alignment::Center);

    let mut col = column![heading].spacing(ui.gap(16.0));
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
    } else if !ready {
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
    if let Some(n) = &im.notice {
        col = col.push(n.view(ui));
    }
    if !ready && !busy {
        // The other ways: the system's own keyboard settings, and looking
        // again after changing something there.
        col = col.push(w::buttons(
            ui,
            vec![
                w::link(ui, ui.t(s::IM_OPEN_SETTINGS), Message::ImOpenSettings),
                w::link(ui, ui.t(s::IM_CHECK_AGAIN), Message::ImRefresh),
            ],
        ));
    }
    w::card(ui, col)
}
