//! "How to switch between Bangla and English", shown with drawn keys
//! (`[Windows] + [Space]`, `[F12]`) instead of a long sentence. Used by the
//! home page, the help page and the welcome guide.

use iced::widget::{column, container, row, text};
use iced::{Alignment, Element, Length, Padding};

use super::icons::{self, Glyph};
use super::strings as s;
use super::style;
use super::widgets::{self as w, Ui};
use super::{App, Message};
use crate::platform;

/// One key as printed on the key cap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    /// The key with the Windows logo, labelled `Windows` or `Super`.
    Logo(&'static str),
    Name(String),
}

impl Key {
    fn name(n: &str) -> Key {
        Key::Name(n.to_string())
    }
}

/// The operating system's own shortcut, read from the sentence that
/// [`platform::how_to_switch`] gives in English. `None` when it cannot be
/// recognised (the sentence is then shown instead).
pub fn system_keys(english: &str) -> Option<Vec<Key>> {
    let has = |p: &str| english.contains(p);
    if has("Windows + Space") {
        Some(vec![Key::Logo("Windows"), Key::name("Space")])
    } else if has("Alt + Shift") {
        Some(vec![Key::name("Alt"), Key::name("Shift")])
    } else if has("Super") && has("Space") {
        // The Super key is the one with the Windows logo on PC keyboards.
        Some(vec![Key::Logo("Windows"), Key::name("Space")])
    } else if has("Control") && has("Space") {
        Some(vec![Key::name("Control"), Key::name("Space")])
    } else if has("Ctrl") && has("Space") {
        Some(vec![Key::name("Ctrl"), Key::name("Space")])
    } else {
        None
    }
}

/// The input method's own switch key (`config.ui.toggle_shortcut`, such as
/// `F12` or `Ctrl+Alt+B`). Empty means none.
pub fn shortcut_keys(spec: &str) -> Vec<Key> {
    spec.split('+')
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .map(|k| match k.to_ascii_lowercase().as_str() {
            "win" | "windows" | "super" | "meta" => Key::Logo("Windows"),
            "ctrl" | "control" => Key::name("Ctrl"),
            "alt" => Key::name("Alt"),
            "shift" => Key::name("Shift"),
            "space" => Key::name("Space"),
            _ => Key::Name(k.to_uppercase()),
        })
        .collect()
}

/// A drawn key cap: a light face on a darker lower edge.
pub fn keycap<'a>(ui: Ui, key: &Key) -> Element<'a, Message> {
    let size = ui.body() * 1.15;
    let label: Element<'a, Message> = match key {
        Key::Logo(name) => row![
            icons::line(Glyph::WindowsLogo, ui.c.text, size * 0.9),
            w::bold(*name, size).color(ui.c.text)
        ]
        .spacing(ui.gap(8.0))
        .align_y(Alignment::Center)
        .into(),
        Key::Name(name) => w::bold(name.clone(), size).color(ui.c.text).into(),
    };
    let wide = matches!(key, Key::Name(n) if n == "Space");
    let face = container(label)
        .padding([ui.gap(8.0), ui.gap(if wide { 44.0 } else { 16.0 })])
        .center_x(Length::Shrink)
        .style(style::keycap_face(ui.c));
    container(face)
        .padding(Padding {
            bottom: ui.gap(5.0),
            ..Padding::ZERO
        })
        .style(style::keycap_edge(ui.c))
        .into()
}

/// Key caps joined with "+".
fn combo<'a>(ui: Ui, keys: &[Key]) -> Element<'a, Message> {
    let mut r = row![].spacing(ui.gap(10.0)).align_y(Alignment::Center);
    for (i, k) in keys.iter().enumerate() {
        if i > 0 {
            r = r.push(text("+").size(ui.h2()).color(ui.c.text));
        }
        r = r.push(keycap(ui, k));
    }
    r.into()
}

/// One line: a short caption and the keys to press.
fn step<'a>(ui: Ui, caption: String, keys: &[Key]) -> Element<'a, Message> {
    let mut col = column![
        w::bold(caption, ui.body()).color(ui.c.text),
        combo(ui, keys)
    ]
    .spacing(ui.gap(10.0));
    if keys.len() > 1 {
        col = col.push(w::muted(ui, ui.t(s::SWITCH_HOLD_HINT)));
    }
    col.into()
}

/// The whole explanation, ready to put in a card.
pub fn view<'a>(app: &App, ui: Ui) -> Element<'a, Message> {
    // On Windows the system keys pick the Bangla keyboard and the switch key
    // then goes between Bangla and English; elsewhere both do the same job.
    panel(
        ui,
        platform::how_to_switch(),
        &app.config.ui.toggle_shortcut,
        cfg!(target_os = "windows"),
        platform::HAS_TOP_BAR && app.config.ui.show_top_bar,
    )
}

/// The explanation for a given system sentence (Bangla, English) and
/// switch key setting; separate from [`view`] so the screenshots can show
/// every platform.
pub fn panel<'a>(
    ui: Ui,
    (bn, en): (&'static str, &'static str),
    toggle_shortcut: &str,
    two_steps: bool,
    floating_bar: bool,
) -> Element<'a, Message> {
    let sentence = match ui.lang {
        avro_shared::UiLanguage::Bangla => bn,
        avro_shared::UiLanguage::English => en,
    };
    let toggle = shortcut_keys(toggle_shortcut);
    let system = system_keys(en);

    let title = row![
        icons::line(Glyph::ArrowBoth, ui.c.text, ui.icon() * 1.2),
        w::h2(ui, ui.t(s::SWITCH_TITLE))
    ]
    .spacing(ui.gap(12.0))
    .align_y(Alignment::Center);
    let mut col = column![title].spacing(ui.gap(20.0));

    if floating_bar {
        // The same green button as on the floating bar.
        let button = container(w::bold("বাংলা", ui.body() * 1.1).color(ui.c.on_primary))
            .padding([ui.gap(4.0), ui.gap(16.0)])
            .style(style::candidate_selected(ui.c));
        col = col.push(
            row![
                button,
                w::bold(ui.t(s::SWITCH_BAR), ui.body() * 1.1)
                    .color(ui.c.text)
                    .width(Length::Fill)
            ]
            .spacing(ui.gap(14.0))
            .align_y(Alignment::Center),
        );
        col = col.push(w::muted(ui, ui.t(s::SWITCH_BAR_DESC)));
        col = col.push(w::bold(ui.t(s::SWITCH_OR_KEYBOARD), ui.body()).color(ui.c.text));
    }

    let mut n = 0;
    let mut numbered = |t: s::T| -> String {
        if two_steps && !toggle.is_empty() {
            n += 1;
            format!("{}. {}", ui.num(n), ui.t(t))
        } else {
            ui.t(t).to_string()
        }
    };
    match &system {
        Some(keys) => {
            let caption = if two_steps {
                numbered(s::SWITCH_FIRST_CHOOSE)
            } else {
                numbered(s::SWITCH_SYSTEM)
            };
            col = col.push(step(ui, caption, keys));
        }
        None if !sentence.is_empty() => {
            col = col.push(w::bold(sentence, ui.body() * 1.1).color(ui.c.text));
        }
        None => {}
    }
    if !toggle.is_empty() {
        let caption = if two_steps {
            numbered(s::SWITCH_THEN_TOGGLE)
        } else if system.is_some() {
            ui.t(s::SWITCH_OR_KEY).to_string()
        } else {
            ui.t(s::SWITCH_SYSTEM).to_string()
        };
        col = col.push(step(ui, caption, &toggle));
    }
    // The full sentence adds details such as the taskbar button, unless it
    // names a switch key the user has since changed.
    let sentence_agrees = !sentence.contains("F12") || toggle == shortcut_keys("F12");
    // On Linux the sentence only repeats the keys drawn above.
    let repeats = en.contains("Super");
    if system.is_some() && sentence_agrees && !repeats && !sentence.is_empty() {
        col = col.push(w::muted(ui, sentence));
    }
    col.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_system_shortcut_of_every_platform() {
        let win10 = "First press Windows + Space and choose \"Bangla\". Then press F12 (or click the অ / A button on the taskbar) to switch between Bangla and English.";
        assert_eq!(
            system_keys(win10),
            Some(vec![Key::Logo("Windows"), Key::name("Space")])
        );
        let win7 = "First press the left Alt + Shift together (or click the language bar at the bottom) and choose \"Bangla\". Then press F12 to switch between Bangla and English.";
        assert_eq!(
            system_keys(win7),
            Some(vec![Key::name("Alt"), Key::name("Shift")])
        );
        let gnome = "To switch between Bangla and English, hold the Super key (the key with the Windows logo) and press Space.";
        assert_eq!(
            system_keys(gnome),
            Some(vec![Key::Logo("Windows"), Key::name("Space")])
        );
        let other = "To switch between Bangla and English, hold the Ctrl key and press Space.";
        assert_eq!(
            system_keys(other),
            Some(vec![Key::name("Ctrl"), Key::name("Space")])
        );
        let mac = "To switch between Bangla and English, hold Control and press Space, or press the 🌐 (Globe) key.";
        assert_eq!(
            system_keys(mac),
            Some(vec![Key::name("Control"), Key::name("Space")])
        );
        assert_eq!(system_keys("Something else"), None);
        // The real sentence of this platform is understood.
        assert!(system_keys(platform::how_to_switch().1).is_some());
    }

    #[test]
    fn reads_the_switch_key_setting() {
        assert_eq!(shortcut_keys("F12"), vec![Key::name("F12")]);
        assert_eq!(shortcut_keys("f12"), vec![Key::name("F12")]);
        assert_eq!(
            shortcut_keys("Ctrl+Alt+B"),
            vec![Key::name("Ctrl"), Key::name("Alt"), Key::name("B")]
        );
        assert_eq!(
            shortcut_keys("ctrl + space"),
            vec![Key::name("Ctrl"), Key::name("Space")]
        );
        assert!(shortcut_keys("").is_empty());
    }
}
