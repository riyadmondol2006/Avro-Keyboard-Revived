//! "Fix old Bijoy text": text typed with the old Bijoy fonts (SutonnyMJ and
//! the like) shows up as `Avwg evsjvq` anywhere else. Paste it here and get
//! normal (Unicode) Bangla back, or the other way round for people who
//! must send text in Bijoy.

use avro_core::bijoy;
use iced::widget::{column, container, row, text_editor};
use iced::{Alignment, Background, Border, Element, Length};

use super::strings as s;
use super::style::{self, NoticeKind};
use super::widgets::{self as w, Ui};
use super::{App, Message};

/// The page's state.
pub struct Convert {
    pub input: text_editor::Content,
    pub output: String,
    /// Bijoy → Unicode (the usual need) or Unicode → Bijoy.
    pub to_unicode: bool,
    /// The user picked the direction; do not guess it any more.
    pub chosen: bool,
    pub copied: bool,
}

impl Default for Convert {
    fn default() -> Self {
        Self {
            input: text_editor::Content::new(),
            output: String::new(),
            to_unicode: true,
            chosen: false,
            copied: false,
        }
    }
}

impl Convert {
    /// Convert the text in the box again (after an edit, a paste or a
    /// change of direction).
    pub fn update(&mut self) {
        let text = self.input.text();
        if !self.chosen && !text.trim().is_empty() {
            // Bangla letters in the box: it is normal Bangla, to be turned
            // into Bijoy. Otherwise it is Bijoy text to be fixed.
            let has_bangla = text.chars().any(|c| ('\u{0980}'..='\u{09FF}').contains(&c));
            self.to_unicode = !has_bangla;
        }
        self.output = if text.trim().is_empty() {
            String::new()
        } else if self.to_unicode {
            bijoy::bijoy_to_unicode(&text)
        } else {
            bijoy::unicode_to_bijoy(&text)
        };
        self.copied = false;
    }

    pub fn set_text(&mut self, text: &str) {
        self.input = text_editor::Content::with_text(text);
        self.chosen = false;
        self.update();
    }
}

pub fn view(app: &App, ui: Ui) -> Element<'_, Message> {
    let c = &app.convert;
    let has_input = !c.input.text().trim().is_empty();
    let has_output = !c.output.is_empty();

    let editor = text_editor(&c.input)
        .placeholder(ui.t(s::CONVERT_PLACEHOLDER))
        .on_action(Message::ConvertEdit)
        .size(ui.body() * 1.1)
        .height(ui.gap(170.0))
        .padding(ui.gap(12.0))
        .style(move |_, status| {
            let focused = matches!(status, text_editor::Status::Focused { .. });
            text_editor::Style {
                background: Background::Color(ui.c.surface),
                border: Border {
                    color: if focused { ui.c.focus } else { ui.c.border },
                    width: if focused { 3.0 } else { 2.0 },
                    radius: 10.0.into(),
                },
                placeholder: ui.c.muted,
                value: ui.c.text,
                selection: ui.c.surface_selected,
            }
        });

    let paste_row = row![
        w::primary(ui, ui.t(s::CONVERT_PASTE), Some(Message::ConvertPaste)),
        w::secondary(
            ui,
            ui.t(s::CONVERT_CLEAR),
            has_input.then_some(Message::ConvertClear)
        ),
    ]
    .spacing(ui.gap(14.0))
    .wrap()
    .vertical_spacing(ui.gap(12.0));

    let direction = column![
        w::choice(
            ui,
            c.to_unicode,
            ui.t(s::CONVERT_TO_UNICODE),
            vec![w::muted(ui, ui.t(s::CONVERT_TO_UNICODE_DESC)).into()],
            Message::ConvertDirection(true),
        ),
        w::choice(
            ui,
            !c.to_unicode,
            ui.t(s::CONVERT_TO_BIJOY),
            vec![w::muted(ui, ui.t(s::CONVERT_TO_BIJOY_DESC)).into()],
            Message::ConvertDirection(false),
        ),
    ]
    .spacing(ui.gap(12.0));

    let result_text = if has_output {
        w::txt(c.output.as_str(), ui.body() * 1.2)
            .font(w::font_for(&c.output, false))
            .color(ui.c.text)
    } else {
        w::txt(ui.t(s::CONVERT_EMPTY), ui.body()).color(ui.c.muted)
    };
    let result = container(result_text)
        .padding([ui.gap(12.0), ui.gap(16.0)])
        .width(Length::Fill)
        .style(style::output_box(ui.c));

    let mut copy_row = row![w::primary(
        ui,
        ui.t(s::CONVERT_COPY),
        has_output.then_some(Message::ConvertCopy)
    )]
    .spacing(ui.gap(14.0))
    .align_y(Alignment::Center);
    if c.copied {
        copy_row = copy_row.push(w::status_icon(ui, NoticeKind::Ok, ui.gap(36.0)));
        copy_row = copy_row.push(w::body(ui, ui.t(s::CONVERT_COPIED)).color(ui.c.ok_fg));
    }

    let mut col = column![
        w::h1(ui, ui.t(s::CONVERT_TITLE)),
        w::muted(ui, ui.t(s::CONVERT_INTRO)),
        paste_row,
        editor,
        w::h2(ui, ui.t(s::CONVERT_DIRECTION)),
        direction,
        w::h2(ui, ui.t(s::CONVERT_RESULT)),
        result,
        copy_row,
    ]
    .spacing(ui.gap(16.0));
    if !c.to_unicode && has_output {
        col = col.push(w::notice(
            ui,
            NoticeKind::Info,
            ui.t(s::CONVERT_BIJOY_NOTE),
            None,
        ));
    }
    col.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guesses_the_direction_and_converts() {
        let mut c = Convert::default();
        c.set_text("Avwg evsjvq Mvb MvB");
        assert!(c.to_unicode);
        // য় comes out as one character (U+09DF), as the keyboard types it.
        assert_eq!(c.output, "আমি বাংলা\u{9DF} গান গাই");

        c.set_text("আমি বাংলায় গান গাই");
        assert!(!c.to_unicode);
        assert_eq!(c.output, bijoy::unicode_to_bijoy("আমি বাংলায় গান গাই"));

        // A direction picked by hand stays.
        c.chosen = true;
        c.to_unicode = true;
        c.update();
        assert!(c.to_unicode);
    }
}
