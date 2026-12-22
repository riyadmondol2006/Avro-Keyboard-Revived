//! "How to switch between Bangla and English", shown with drawn keys
//! (`[Windows] + [Space]`, `[F12]`) instead of long sentences. Used by the
//! home page and the welcome guide.

use iced::widget::{column, container, row};
use iced::{Alignment, Element, Length, Padding};

use super::icons::{self, Glyph};
use super::strings as s;
use super::style;
use super::widgets::{self as w, Row, Ui};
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
    let size = ui.body();
    let label: Element<'a, Message> = match key {
        Key::Logo(name) => row![
            icons::line(Glyph::WindowsLogo, ui.c.text, size * 0.85),
            w::bold(*name, size).color(ui.c.text)
        ]
        .spacing(ui.gap(7.0))
        .align_y(Alignment::Center)
        .into(),
        Key::Name(name) => w::bold(name.clone(), size).color(ui.c.text).into(),
    };
    let wide = matches!(key, Key::Name(n) if n == "Space");
    let face = container(label)
        .padding([ui.gap(5.0), ui.gap(if wide { 30.0 } else { 13.0 })])
        .style(style::keycap_face(ui.c));
    container(face)
        .padding(Padding {
            bottom: 3.0,
            ..Padding::ZERO
        })
        .style(style::keycap_edge(ui.c))
        .into()
}

/// Key caps joined with "+".
fn combo<'a>(ui: Ui, keys: &[Key]) -> Element<'a, Message> {
    let mut r = row![].spacing(ui.gap(8.0)).align_y(Alignment::Center);
    for (i, k) in keys.iter().enumerate() {
        if i > 0 {
            r = r.push(w::muted(ui, "+"));
        }
        r = r.push(keycap(ui, k));
    }
    r.into()
}

/// The switch of the floating bar, as it looks on the screen.
fn bar_picture<'a>(ui: Ui) -> Element<'a, Message> {
    let half = |text| container(w::bold(text, ui.small())).padding([ui.gap(4.0), ui.gap(11.0)]);
    container(row![
        half("বাংলা").style(style::chosen(ui.c)),
        half("English").style(move |_: &iced::Theme| container::Style {
            text_color: Some(ui.c.muted),
            ..Default::default()
        }),
    ])
    .padding(2)
    .style(style::segments(ui.c))
    .into()
}

/// One way to switch: what to do, and a picture of it.
fn way<'a>(ui: Ui, text: s::T, keys: Option<&[Key]>, picture: Element<'a, Message>) -> Row<'a> {
    // Two keys at once is hard to explain to a beginner: say how.
    let hold = keys.is_some_and(|k| k.len() > 1);
    let mut texts = column![w::body(ui, ui.t(text))].spacing(ui.gap(2.0));
    if hold {
        texts = texts.push(w::note(ui, ui.t(s::SWITCH_HOLD_HINT)));
    }
    Row::plain(
        row![texts.width(Length::Fill), picture]
            .spacing(ui.gap(14.0))
            .align_y(Alignment::Center),
    )
}

/// What the panel has to explain on this computer.
#[derive(Debug, Clone, Copy)]
pub struct Ways<'s> {
    /// The system's own way, as a sentence (Bangla, English).
    pub system: (&'static str, &'static str),
    /// Our own key (`config.ui.toggle_shortcut`).
    pub key: &'s str,
    /// The floating bar is on the screen.
    pub bar: bool,
    /// Our key works while another keyboard is active, so the system's
    /// shortcut is not needed.
    pub key_works_everywhere: bool,
}

/// The explanation as a group of rows.
pub fn view<'a>(app: &App, ui: Ui) -> Element<'a, Message> {
    let c = &app.config.ui;
    panel(
        ui,
        Ways {
            system: platform::how_to_switch(),
            key: &c.toggle_shortcut,
            bar: app.windows && c.show_top_bar,
            key_works_everywhere: app.windows && c.start_with_windows,
        },
    )
}

/// Separate from [`view`] so the screenshots can show every platform.
pub fn panel<'a>(ui: Ui, ways: Ways) -> Element<'a, Message> {
    let (bn, en) = ways.system;
    let key = shortcut_keys(ways.key);
    let mut rows = Vec::new();
    if ways.bar {
        rows.push(way(ui, s::SWITCH_BAR, None, bar_picture(ui)));
    }
    if !key.is_empty() {
        let text = if ways.bar {
            s::SWITCH_OR_KEY
        } else {
            s::SWITCH_KEY
        };
        rows.push(way(ui, text, Some(&key), combo(ui, &key)));
    }
    if key.is_empty() || !ways.key_works_everywhere {
        match system_keys(en) {
            Some(keys) if keys != key => {
                let text = if rows.is_empty() {
                    s::SWITCH_KEY
                } else {
                    s::SWITCH_SYSTEM
                };
                rows.push(way(ui, text, Some(&keys), combo(ui, &keys)));
            }
            Some(_) => {}
            None => {
                let sentence = match ui.lang {
                    avro_shared::UiLanguage::Bangla => bn,
                    avro_shared::UiLanguage::English => en,
                };
                if !sentence.is_empty() {
                    rows.push(Row::plain(w::body(ui, sentence)));
                }
            }
        }
    }
    w::group(ui, rows)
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
