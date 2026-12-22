//! Typing style page: Avro Phonetic or a fixed keyboard (with a picture
//! of where its letters are), the helpers, the shortcut keys, and the rest
//! behind one button.

use avro_core::PHONETIC_LAYOUT_ID;
use avro_core::fixed::FixedLayout;
use iced::widget::{column, container, image};
use iced::{ContentFit, Element, Length};

use super::strings as s;
use super::style::{self, NoticeKind};
use super::widgets::{self as w, Entry, Row, Ui};
use super::{App, Flag, Message};

/// Pictures of the fixed keyboards (palette-reduced copies of
/// `assets/layout-images/<id>-normal.png`, about 65 KB each). They stay
/// compressed in the program; the renderer decodes one only while it is on
/// screen.
pub const PICTURES: [(&str, &[u8]); 5] = [
    (
        "avro-easy",
        include_bytes!("../../assets/layouts/avro-easy.png"),
    ),
    (
        "bornona",
        include_bytes!("../../assets/layouts/bornona.png"),
    ),
    (
        "munir-optima",
        include_bytes!("../../assets/layouts/munir-optima.png"),
    ),
    (
        "national-jatiya",
        include_bytes!("../../assets/layouts/national-jatiya.png"),
    ),
    (
        "probhat",
        include_bytes!("../../assets/layouts/probhat.png"),
    ),
];

/// Native width of the pictures; they are never stretched wider.
const PICTURE_WIDTH: f32 = 824.0;

pub fn view(app: &App, ui: Ui) -> Element<'_, Message> {
    let c = &app.config;
    let toggle = |flag: Flag| {
        let (title, desc) = flag.texts();
        Row::toggle(ui, title, desc, flag.get(c), Message::Toggle(flag))
    };
    let mut parts = vec![layout_choices(app, ui)];

    // The first three only matter for Avro Phonetic. Phone numbers, OTP
    // codes and many forms need 123, not ১২৩.
    let mut helpers = vec![toggle(Flag::EnglishDigits)];
    if is_phonetic(app) {
        helpers.splice(
            0..0,
            [Flag::Suggestions, Flag::Autocorrect, Flag::RememberChoices].map(toggle),
        );
    }
    parts.push(w::section(
        ui,
        ui.t(s::PHONETIC_HELPERS),
        w::group(ui, helpers),
    ));
    parts.push(w::section(
        ui,
        ui.t(s::KEYS_HEADING),
        w::group(ui, key_rows(ui, c)),
    ));

    if !app.advanced_open {
        let more = Row::expand(ui, ui.t(s::ADVANCED_SHOW), None, Message::ShowAdvanced);
        parts.push(w::group(ui, vec![more]));
    }
    if app.advanced_open {
        parts.push(w::section(
            ui,
            ui.t(s::ADVANCED_PHONETIC),
            w::group(
                ui,
                [
                    Flag::DictionaryFirst,
                    Flag::EnglishWord,
                    Flag::TabNext,
                    Flag::PipeDot,
                    Flag::JoNukta,
                    Flag::ColonBisarga,
                ]
                .map(toggle)
                .into(),
            ),
        ));
        parts.push(w::section(
            ui,
            ui.t(s::FIXED_RULES_HEADING),
            w::group(
                ui,
                [
                    Flag::VowelForming,
                    Flag::OldReph,
                    Flag::ChandraFix,
                    Flag::OldStyleTyping,
                ]
                .map(toggle)
                .into(),
            ),
        ));
        parts.push(w::section(ui, ui.t(s::OPT_BIJOY), bijoy(app, ui)));
        parts.push(restore(app, ui));
    }
    w::page(ui, s::NAV_TYPING, parts)
}

/// Old Bijoy (ANSI) output. Turning it on is asked first: it makes text
/// unreadable for everyone without the old fonts.
fn bijoy(app: &App, ui: Ui) -> Element<'_, Message> {
    let c = &app.config;
    let on = c.typing.output_bijoy;
    let mut rows = vec![Row::toggle(
        ui,
        s::OPT_BIJOY_TITLE,
        Some(s::OPT_BIJOY_DESC),
        on,
        if on {
            Message::Toggle(Flag::Bijoy)
        } else {
            Message::BijoyAsk
        },
    )];
    if app.confirm_bijoy {
        rows.push(Row::plain(w::question(
            ui,
            s::BIJOY_CONFIRM,
            (s::BIJOY_YES, Message::Toggle(Flag::Bijoy)),
            (s::BIJOY_NO, Message::BijoyCancel),
        )));
    }
    // Only the Windows input method listens for this key.
    if app.windows {
        let mut entries = vec![entry(ui, "")];
        entries.extend((1..=12).rev().map(|n| entry(ui, &format!("Shift+F{n}"))));
        rows.push(Row::with(
            ui,
            ui.t(s::OUTPUT_KEY),
            Some(ui.t(s::OUTPUT_KEY_DESC).into()),
            w::dropdown(
                ui,
                with_current(ui, entries, &c.ui.output_shortcut),
                &c.ui.output_shortcut,
                Message::SetOutputShortcut,
            ),
        ));
    }
    w::group(ui, rows)
}

fn restore(app: &App, ui: Ui) -> Element<'_, Message> {
    if app.typing_restored {
        w::notice(ui, NoticeKind::Ok, ui.t(s::RESTORED_TYPING), None)
    } else if app.confirm_restore {
        w::card(
            ui,
            w::question(
                ui,
                s::RESTORE_CONFIRM,
                (s::RESTORE_YES, Message::RestoreTypingDefaults),
                (s::RESTORE_NO, Message::RestoreCancel),
            ),
        )
    } else {
        w::link(ui, ui.t(s::RESTORE_TYPING), Message::RestoreAsk)
    }
}

/// The Bangla / English key, as in the original Avro: F1 to F12 or
/// Ctrl + Space.
fn key_rows<'a>(ui: Ui, c: &avro_shared::Config) -> Vec<Row<'a>> {
    let mut entries = vec![
        entry(ui, "F12"),
        entry(ui, "Ctrl+Space"),
        entry(ui, "Ctrl+Alt+B"),
    ];
    entries.extend((1..=11).map(|n| entry(ui, &format!("F{n}"))));
    entries.push(entry(ui, ""));
    let current = &c.ui.toggle_shortcut;
    vec![Row::with(
        ui,
        ui.t(s::SWITCH_KEY_HEADING),
        Some(ui.t(s::SWITCH_KEY_NOTE).into()),
        w::dropdown(
            ui,
            with_current(ui, entries, current),
            current,
            Message::SetShortcut,
        ),
    )]
}

fn entry(ui: Ui, spec: &str) -> Entry {
    Entry {
        value: spec.to_string(),
        label: if spec.is_empty() {
            ui.t(s::KEY_NONE).to_string()
        } else {
            spec.replace('+', " + ")
        },
    }
}

/// A key set by hand in the settings file is offered too.
fn with_current(ui: Ui, mut entries: Vec<Entry>, current: &str) -> Vec<Entry> {
    if !entries
        .iter()
        .any(|e| e.value.eq_ignore_ascii_case(current))
    {
        entries.insert(0, entry(ui, current));
    }
    entries
}

/// One plain line on who a fixed keyboard is for.
fn layout_note(id: &str) -> Option<s::T> {
    Some(match id {
        "avro-easy" => s::FIXED_FOR_AVRO_EASY,
        "bornona" => s::FIXED_FOR_BORNONA,
        "munir-optima" => s::FIXED_FOR_MUNIR,
        "national-jatiya" => s::FIXED_FOR_NATIONAL,
        "probhat" => s::FIXED_FOR_PROBHAT,
        _ => return None,
    })
}

/// Is Avro Phonetic in use? (An unknown layout id falls back to phonetic
/// in the engine.)
fn is_phonetic(app: &App) -> bool {
    let current = app.config.typing.layout.as_str();
    current == PHONETIC_LAYOUT_ID || !app.layouts.iter().any(|l| l.id == current)
}

/// The keyboard's name in the window's language.
pub fn display_name(ui: Ui, layout: &FixedLayout) -> String {
    let bangla = match layout.id.as_str() {
        "avro-easy" => "অভ্র ইজি",
        "bornona" => "বর্ণনা",
        "munir-optima" => "মুনীর অপটিমা",
        "national-jatiya" => "জাতীয়",
        "probhat" => "প্রভাত",
        _ => "",
    };
    match ui.lang {
        avro_shared::UiLanguage::Bangla if !bangla.is_empty() => bangla.to_string(),
        _ => layout.name.clone(),
    }
}

/// Where the letters are on a fixed keyboard.
fn picture<'a>(app: &'a App, ui: Ui, layout: &'a FixedLayout) -> Option<Element<'a, Message>> {
    let handle = app
        .pictures
        .iter()
        .find(|(id, _)| *id == layout.id)
        .map(|(_, h)| h.clone())?;
    let frame = container(
        image(handle)
            .width(Length::Fill)
            .content_fit(ContentFit::Contain),
    )
    .padding(ui.gap(8.0))
    .max_width(PICTURE_WIDTH + 2.0 * ui.gap(8.0))
    .style(style::picture_frame(ui.c));
    Some(
        column![frame, w::note(ui, ui.t(s::PICTURE_HOW))]
            .spacing(ui.gap(8.0))
            .into(),
    )
}

/// Avro Phonetic plus every fixed layout, with the picture of the chosen
/// fixed keyboard under them. Shared with the welcome guide.
pub fn layout_choices(app: &App, ui: Ui) -> Element<'_, Message> {
    let current = app.config.typing.layout.as_str();
    let phonetic = is_phonetic(app);
    let mut rows = vec![Row::radio(
        ui,
        phonetic,
        ui.t(s::PHONETIC_NAME),
        Some(ui.t(s::PHONETIC_EXPLAIN)),
        Message::SetLayout(PHONETIC_LAYOUT_ID.to_string()),
    )];
    // Most people need only Avro Phonetic: the fixed keyboards stay behind
    // one row until asked for (or while one of them is in use).
    if phonetic && !app.show_fixed {
        rows.push(Row::expand(
            ui,
            ui.t(s::FIXED_SHOW),
            Some(ui.t(s::FIXED_SHOW_DESC)),
            Message::ShowFixedLayouts,
        ));
        return w::group(ui, rows);
    }
    let mut chosen = None;
    for layout in &app.layouts {
        let selected = !phonetic && layout.id == current;
        if selected {
            chosen = picture(app, ui, layout);
        }
        rows.push(Row::radio(
            ui,
            selected,
            display_name(ui, layout),
            layout_note(&layout.id).map(|t| ui.t(t)),
            Message::SetLayout(layout.id.clone()),
        ));
    }
    column![w::group(ui, rows), chosen]
        .spacing(ui.gap(14.0))
        .into()
}
