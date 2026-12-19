//! "About and updates" (part of the help page): the version, the automatic
//! updates switch, "Check now", install with a progress bar.

use iced::widget::{column, progress_bar};
use iced::{Element, Length};

use super::strings as s;
use super::style::{self, NoticeKind};
use super::widgets::{self as w, Ui};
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
    let (title, desc) = Flag::AutoUpdate.texts();
    let version = ui.num(avro_shared::VERSION);
    let mut col = column![
        w::h2(ui, ui.t(s::ABOUT_HEADING)),
        w::body(ui, ui.fill(s::UPDATES_VERSION, &[&version])),
        w::toggle(
            ui,
            title,
            desc,
            app.config.updates.automatic,
            Message::Toggle(Flag::AutoUpdate)
        ),
    ]
    .spacing(ui.gap(18.0));

    let busy = matches!(
        app.update,
        UpdateState::Checking | UpdateState::Installing { .. }
    );
    let mut check = column![w::primary(
        ui,
        ui.t(s::UPDATES_CHECK),
        (!busy).then_some(Message::CheckUpdates)
    )]
    .spacing(ui.gap(14.0));
    match &app.update {
        UpdateState::Idle => {}
        UpdateState::Checking => check = check.push(w::body(ui, ui.t(s::UPDATES_CHECKING))),
        UpdateState::UpToDate => {
            check = check.push(w::notice(
                ui,
                NoticeKind::Ok,
                ui.t(s::UPDATES_UP_TO_DATE),
                None,
            ))
        }
        UpdateState::CheckFailed(e) => {
            check = check.push(w::notice(
                ui,
                NoticeKind::Error,
                ui.t(s::UPDATES_CHECK_FAILED),
                Some(e.clone()),
            ));
        }
        UpdateState::Available(release) => {
            check = check.push(release_info(ui, release));
            check = check.push(w::primary(
                ui,
                ui.t(s::UPDATES_INSTALL),
                Some(Message::InstallUpdate),
            ));
        }
        UpdateState::Installing { release, progress } => {
            let percent = ui.num((progress * 100.0).round() as u32);
            check = check.push(release_info(ui, release));
            check = check.push(
                w::bold(ui.fill(s::UPDATES_DOWNLOADING, &[&percent]), ui.body()).color(ui.c.text),
            );
            check = check.push(
                progress_bar(0.0..=1.0, *progress)
                    .length(Length::Fill)
                    .girth(ui.gap(22.0))
                    .style(style::progress(ui.c)),
            );
        }
        UpdateState::Installed(Installed::Done) => {
            check = check.push(w::notice(ui, NoticeKind::Ok, ui.t(s::UPDATES_DONE), None));
        }
        UpdateState::Installed(Installed::InstallerStarted) => {
            check = check.push(w::notice(
                ui,
                NoticeKind::Ok,
                ui.t(s::UPDATES_INSTALLER_STARTED),
                None,
            ));
        }
        UpdateState::Installed(Installed::NeedsUserAction(what)) => {
            check = check.push(w::notice(
                ui,
                NoticeKind::Info,
                ui.fill(s::UPDATES_NEEDS_USER, &[what]),
                None,
            ));
        }
        UpdateState::InstallFailed { release, error } => {
            check = check.push(release_info(ui, release));
            check = check.push(w::notice(
                ui,
                NoticeKind::Error,
                ui.t(s::UPDATES_INSTALL_FAILED),
                Some(error.clone()),
            ));
            check = check.push(w::primary(
                ui,
                ui.t(s::UPDATES_INSTALL),
                Some(Message::InstallUpdate),
            ));
        }
    }
    col = col.push(check);
    col.into()
}

fn release_info<'a>(ui: Ui, release: &Release) -> Element<'a, Message> {
    let version = ui.num(&release.version);
    let mut col = column![
        w::bold(ui.fill(s::UPDATES_AVAILABLE, &[&version]), ui.body() * 1.1).color(ui.c.text)
    ]
    .spacing(ui.gap(8.0));
    // The release notes are written in English: in the Bangla window the
    // version number and the release-page link say enough.
    let notes = if ui.lang == avro_shared::UiLanguage::English {
        short_notes(&release.notes, 12)
    } else {
        String::new()
    };
    if !notes.is_empty() {
        col = col.push(w::bold(ui.t(s::UPDATES_WHATS_NEW), ui.body()).color(ui.c.text));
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
