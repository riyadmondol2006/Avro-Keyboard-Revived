//! Typing style page: Avro Phonetic or a fixed layout, the helpers, and
//! the advanced options with plain-language explanations.

use avro_core::PHONETIC_LAYOUT_ID;
use iced::Element;
use iced::widget::column;

use super::strings as s;
use super::style::NoticeKind;
use super::widgets::{self as w, Ui};
use super::{App, Flag, Message};

pub fn view(app: &App, ui: Ui) -> Element<'_, Message> {
    let c = &app.config;
    let mut col = column![
        w::h1(ui, ui.t(s::NAV_TYPING)),
        w::muted(ui, ui.t(s::TYPING_INTRO)),
        layout_choices(app, ui),
        w::h2(ui, ui.t(s::PHONETIC_HELPERS)),
        w::muted(ui, ui.t(s::PHONETIC_HELPERS_NOTE)),
    ]
    .spacing(ui.gap(18.0));
    for flag in [Flag::Suggestions, Flag::Autocorrect, Flag::RememberChoices] {
        col = col.push(toggle(ui, c, flag));
    }

    col = col.push(w::h2(ui, ui.t(s::SWITCH_KEY_HEADING)));
    col = col.push(w::muted(ui, ui.t(s::SWITCH_KEY_NOTE)));
    for (spec, label) in [
        ("F12", s::SWITCH_KEY_F12),
        ("Ctrl+Space", s::SWITCH_KEY_CTRL_SPACE),
        ("Ctrl+Alt+B", s::SWITCH_KEY_CTRL_ALT_B),
        ("", s::SWITCH_KEY_NONE),
    ] {
        let selected = c.ui.toggle_shortcut.eq_ignore_ascii_case(spec);
        col = col.push(w::choice(
            ui,
            selected,
            ui.t(label),
            Vec::new(),
            Message::SetShortcut(spec.to_string()),
        ));
    }

    let advanced_label = if app.advanced_open {
        s::ADVANCED_HIDE
    } else {
        s::ADVANCED_SHOW
    };
    col = col.push(w::secondary(
        ui,
        ui.t(advanced_label),
        Some(Message::ToggleAdvanced),
    ));
    if app.advanced_open {
        col = col.push(w::muted(ui, ui.t(s::ADVANCED_NOTE)));
        for flag in [
            Flag::DictionaryFirst,
            Flag::TabNext,
            Flag::PipeDot,
            Flag::JoNukta,
            Flag::ColonBisarga,
            Flag::EnglishWord,
        ] {
            col = col.push(toggle(ui, c, flag));
        }
        let (title, desc) = Flag::Bijoy.texts();
        col = col.push(w::toggle_with(
            ui,
            title,
            desc,
            c.typing.output_bijoy,
            Message::Toggle(Flag::Bijoy),
            Some(w::notice(
                ui,
                NoticeKind::Warning,
                ui.t(s::OPT_BIJOY_WARNING),
                None,
            )),
        ));
        col = col.push(w::h2(ui, ui.t(s::FIXED_RULES_HEADING)));
        for flag in [
            Flag::VowelForming,
            Flag::OldReph,
            Flag::ChandraFix,
            Flag::OldStyleTyping,
        ] {
            col = col.push(toggle(ui, c, flag));
        }
    }

    col = col.push(w::secondary(
        ui,
        ui.t(s::RESTORE_TYPING),
        Some(Message::RestoreTypingDefaults),
    ));
    if app.typing_restored {
        col = col.push(w::notice(
            ui,
            NoticeKind::Ok,
            ui.t(s::RESTORED_TYPING),
            None,
        ));
    }
    col = col.push(w::muted(ui, ui.t(s::SAVED_AUTOMATICALLY)));
    col.into()
}

fn toggle<'a>(ui: Ui, c: &avro_shared::Config, flag: Flag) -> Element<'a, Message> {
    let (title, desc) = flag.texts();
    w::toggle(ui, title, desc, flag.get(c), Message::Toggle(flag))
}

/// Avro Phonetic plus every fixed layout as big radio cards. Shared with
/// the welcome guide.
pub fn layout_choices(app: &App, ui: Ui) -> Element<'_, Message> {
    let current = app.config.typing.layout.as_str();
    // An unknown layout id falls back to phonetic in the engine; show that.
    let phonetic_selected =
        current == PHONETIC_LAYOUT_ID || !app.layouts.iter().any(|l| l.id == current);
    let mut col = column![w::choice(
        ui,
        phonetic_selected,
        ui.t(s::PHONETIC_NAME),
        vec![
            w::bold(ui.t(s::PHONETIC_BADGE), ui.body())
                .color(ui.c.primary_text())
                .into(),
            w::muted(ui, ui.t(s::PHONETIC_EXPLAIN)).into(),
        ],
        Message::SetLayout(PHONETIC_LAYOUT_ID.to_string()),
    )]
    .spacing(ui.gap(14.0));

    col = col.push(w::h2(ui, ui.t(s::FIXED_HEADING)));
    col = col.push(w::muted(ui, ui.t(s::FIXED_EXPLAIN)));
    if app.layouts.is_empty() {
        col = col.push(w::body(ui, ui.t(s::FIXED_NONE)));
    }
    for layout in &app.layouts {
        let mut lines: Vec<Element<'_, Message>> = Vec::new();
        if !layout.developer.trim().is_empty() {
            lines.push(w::muted(ui, ui.fill(s::FIXED_BY, &[layout.developer.trim()])).into());
        }
        if !layout.comment.trim().is_empty() {
            lines.push(w::muted(ui, layout.comment.trim()).into());
        }
        col = col.push(w::choice(
            ui,
            !phonetic_selected && layout.id == current,
            layout.name.as_str(),
            lines,
            Message::SetLayout(layout.id.clone()),
        ));
    }
    col.into()
}
