//! Typing style page: Avro Phonetic or a fixed keyboard (with a picture
//! of where its letters are), the helpers, and the advanced options with
//! plain-language explanations.

use avro_core::PHONETIC_LAYOUT_ID;
use avro_core::fixed::FixedLayout;
use iced::widget::{column, container, image, row};
use iced::{ContentFit, Element, Length};

use super::strings as s;
use super::style::{self, NoticeKind};
use super::widgets::{self as w, Ui};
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
    let mut col = column![
        w::h1(ui, ui.t(s::NAV_TYPING)),
        w::muted(ui, ui.t(s::TYPING_INTRO)),
        layout_choices(app, ui),
    ]
    .spacing(ui.gap(18.0));
    // The helpers only matter for Avro Phonetic.
    if is_phonetic(app) {
        col = col.push(w::h2(ui, ui.t(s::PHONETIC_HELPERS)));
        col = col.push(w::muted(ui, ui.t(s::PHONETIC_HELPERS_NOTE)));
        for flag in [Flag::Suggestions, Flag::Autocorrect, Flag::RememberChoices] {
            col = col.push(toggle(ui, c, flag));
        }
    }

    // Phone numbers, OTP codes and many forms need 123, not ১২৩.
    col = col.push(toggle(ui, c, Flag::EnglishDigits));

    // On Windows the switch key matters to everyone (F12). On Linux and
    // macOS the system's own shortcut does the job, so it is advanced.
    let switch_key_main = cfg!(target_os = "windows");
    if switch_key_main {
        col = switch_key_choices(col, ui, c);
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
        if !switch_key_main {
            col = switch_key_choices(col, ui, c);
        }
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
        // Turning Bijoy on is asked first: it makes text unreadable for
        // everyone without the old fonts.
        let bijoy_message = if c.typing.output_bijoy {
            Message::Toggle(Flag::Bijoy)
        } else {
            Message::BijoyAsk
        };
        col = col.push(w::toggle_with(
            ui,
            title,
            desc,
            c.typing.output_bijoy,
            bijoy_message,
            Some(w::notice(
                ui,
                NoticeKind::Warning,
                ui.t(s::OPT_BIJOY_WARNING),
                None,
            )),
        ));
        if app.confirm_bijoy {
            col = col.push(w::bold(ui.t(s::BIJOY_CONFIRM), ui.body()).color(ui.c.text));
            col = col.push(
                row![
                    w::danger(ui, ui.t(s::BIJOY_YES), Message::Toggle(Flag::Bijoy)),
                    w::secondary(ui, ui.t(s::BIJOY_NO), Some(Message::BijoyCancel)),
                ]
                .spacing(ui.gap(14.0))
                .wrap()
                .vertical_spacing(ui.gap(12.0)),
            );
        }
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

    if app.confirm_restore {
        col = col.push(w::bold(ui.t(s::RESTORE_CONFIRM), ui.body()).color(ui.c.text));
        col = col.push(
            row![
                w::danger(ui, ui.t(s::RESTORE_YES), Message::RestoreTypingDefaults),
                w::secondary(ui, ui.t(s::RESTORE_NO), Some(Message::RestoreCancel)),
            ]
            .spacing(ui.gap(14.0))
            .wrap()
            .vertical_spacing(ui.gap(12.0)),
        );
    } else {
        col = col.push(w::secondary(
            ui,
            ui.t(s::RESTORE_TYPING),
            Some(Message::RestoreAsk),
        ));
    }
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

/// The four choices of the Bangla/English switch key.
fn switch_key_choices<'a>(
    mut col: iced::widget::Column<'a, Message>,
    ui: Ui,
    c: &avro_shared::Config,
) -> iced::widget::Column<'a, Message> {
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
    col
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

fn toggle<'a>(ui: Ui, c: &avro_shared::Config, flag: Flag) -> Element<'a, Message> {
    let (title, desc) = flag.texts();
    w::toggle(ui, title, desc, flag.get(c), Message::Toggle(flag))
}

/// Is Avro Phonetic in use? (An unknown layout id falls back to phonetic
/// in the engine.)
fn is_phonetic(app: &App) -> bool {
    let current = app.config.typing.layout.as_str();
    current == PHONETIC_LAYOUT_ID || !app.layouts.iter().any(|l| l.id == current)
}

/// The keyboard's name, in Bangla first when the window is in Bangla.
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
        avro_shared::UiLanguage::Bangla if !bangla.is_empty() => {
            format!("{bangla} / {}", layout.name)
        }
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
    Some(w::card(
        ui,
        column![
            w::bold(
                ui.fill(s::PICTURE_TITLE, &[&display_name(ui, layout)]),
                ui.body() * 1.1
            )
            .color(ui.c.text),
            w::muted(ui, ui.t(s::PICTURE_HOW)),
            frame,
        ]
        .spacing(ui.gap(12.0)),
    ))
}

/// Avro Phonetic plus every fixed layout as big radio cards, with the
/// picture of the chosen fixed keyboard under its card. Shared with the
/// welcome guide.
pub fn layout_choices(app: &App, ui: Ui) -> Element<'_, Message> {
    let current = app.config.typing.layout.as_str();
    let phonetic_selected = is_phonetic(app);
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

    // Most people need only Avro Phonetic: the fixed keyboards stay behind
    // one button until asked for (or while one of them is in use).
    if phonetic_selected && !app.show_fixed {
        col = col.push(w::secondary(
            ui,
            ui.t(s::FIXED_SHOW),
            Some(Message::ShowFixedLayouts),
        ));
        return col.into();
    }
    col = col.push(w::h2(ui, ui.t(s::FIXED_HEADING)));
    col = col.push(w::muted(ui, ui.t(s::FIXED_EXPLAIN)));
    if app.layouts.is_empty() {
        col = col.push(w::body(ui, ui.t(s::FIXED_NONE)));
    }
    for layout in &app.layouts {
        // Who it is for, in plain words (the layout files' own comments
        // are technical English notes).
        let mut lines: Vec<Element<'_, Message>> = Vec::new();
        if let Some(note) = layout_note(&layout.id) {
            lines.push(w::muted(ui, ui.t(note)).into());
        }
        let selected = !phonetic_selected && layout.id == current;
        col = col.push(w::choice(
            ui,
            selected,
            display_name(ui, layout),
            lines,
            Message::SetLayout(layout.id.clone()),
        ));
        if selected && let Some(p) = picture(app, ui, layout) {
            col = col.push(p);
        }
    }
    col.into()
}
