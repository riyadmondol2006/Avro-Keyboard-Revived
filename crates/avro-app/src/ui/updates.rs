//! Updates (part of the help page): the automatic updates switch, the
//! version with "Check now", install with a progress bar.

use iced::widget::{column, progress_bar};
use iced::{Element, Length};

use super::strings as s;
use super::style::{self, NoticeKind};
use super::widgets::{self as w, Row, Ui};
use super::{App, Flag, Message, UpdateState};
use crate::updater::{Installed, Release};

/// Release notes are Markdown; show the first lines as plain text.
pub fn short_notes(notes: &str, max_lines: usize) -> String {
    let lines: Vec<&str> = notes
        .lines()
        .map(|l| l.trim().trim_start_matches('#').trim())
        .filter(|l| !l.is_empty())
        .collect();
    let mut out = lines
        .iter()
        .take(max_lines)
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    if lines.len() > max_lines {
        out.push_str("\n…");
    }
    out
}

pub fn section(app: &App, ui: Ui) -> Element<'_, Message> {
    let busy = matches!(
        app.update,
        UpdateState::Checking | UpdateState::Installing { .. }
    );
    let version = ui.fill(s::VERSION, &[&ui.num(avro_shared::VERSION)]);
    let status = match &app.update {
        UpdateState::Checking => Some(ui.t(s::UPDATES_CHECKING).into()),
        UpdateState::UpToDate => Some(ui.t(s::UPDATES_UP_TO_DATE).into()),
        _ => None,
    };
    let check = w::secondary(
        ui,
        ui.t(s::UPDATES_CHECK),
        (!busy).then_some(Message::CheckUpdates),
    );
    let (title, desc) = Flag::AutoUpdate.texts();
    let mut rows = vec![
        Row::toggle(
            ui,
            title,
            desc,
            app.config.updates.automatic,
            Message::Toggle(Flag::AutoUpdate),
        ),
        Row::with(ui, version, status, check),
    ];
    if let Some(news) = news(app, ui) {
        rows.push(Row::plain(news));
    }
    w::group(ui, rows)
}

/// What the last check or installation found, if it needs more than a word.
fn news(app: &App, ui: Ui) -> Option<Element<'_, Message>> {
    let install = || w::primary(ui, ui.t(s::UPDATES_INSTALL), Some(Message::InstallUpdate));
    let note = |kind, text: String, details| w::notice(ui, kind, text, details);
    let parts = match &app.update {
        UpdateState::Idle | UpdateState::Checking | UpdateState::UpToDate => return None,
        UpdateState::CheckFailed(e) => vec![note(
            NoticeKind::Error,
            ui.t(s::UPDATES_CHECK_FAILED).into(),
            Some(e.clone()),
        )],
        UpdateState::Available(release) => vec![release_info(ui, release), install()],
        UpdateState::Installing { release, progress } => {
            let percent = ui.num((progress * 100.0).round() as u32);
            vec![
                release_info(ui, release),
                w::body(ui, ui.fill(s::UPDATES_DOWNLOADING, &[&percent])).into(),
                progress_bar(0.0..=1.0, *progress)
                    .length(Length::Fill)
                    .girth(ui.gap(10.0))
                    .style(style::progress(ui.c))
                    .into(),
            ]
        }
        UpdateState::Installed(Installed::Done) => {
            vec![note(NoticeKind::Ok, ui.t(s::UPDATES_DONE).into(), None)]
        }
        UpdateState::Installed(Installed::InstallerStarted) => vec![note(
            NoticeKind::Ok,
            ui.t(s::UPDATES_INSTALLER_STARTED).into(),
            None,
        )],
        UpdateState::Installed(Installed::NeedsUserAction(what)) => vec![note(
            NoticeKind::Info,
            ui.fill(s::UPDATES_NEEDS_USER, &[what]),
            None,
        )],
        UpdateState::InstallFailed { release, error } => vec![
            release_info(ui, release),
            note(
                NoticeKind::Error,
                ui.t(s::UPDATES_INSTALL_FAILED).into(),
                Some(error.clone()),
            ),
            install(),
        ],
    };
    Some(column(parts).spacing(ui.gap(12.0)).into())
}

fn release_info<'a>(ui: Ui, release: &Release) -> Element<'a, Message> {
    let version = ui.num(&release.version);
    let mut col =
        column![w::h2(ui, ui.fill(s::UPDATES_AVAILABLE, &[&version]))].spacing(ui.gap(6.0));
    // The release notes are written in English: in the Bangla window the
    // version number and the release-page link say enough.
    let notes = if ui.lang == avro_shared::UiLanguage::English {
        short_notes(&release.notes, 12)
    } else {
        String::new()
    };
    if !notes.is_empty() {
        col = col.push(w::muted(ui, notes));
    }
    if !release.page_url.is_empty() {
        col = col.push(w::link(
            ui,
            ui.t(s::UPDATES_RELEASE_PAGE),
            Message::OpenUrl(release.page_url.clone()),
        ));
    }
    col.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_are_shortened() {
        assert_eq!(
            short_notes("## What's new\n\n- one\n- two\n", 5),
            "What's new\n- one\n- two"
        );
        assert_eq!(short_notes("a\nb\nc", 2), "a\nb\n…");
        assert_eq!(short_notes("", 3), "");
    }
}
