//! Short guided lessons for people who have never typed Bangla: type the
//! letters shown, see the Bangla appear, get a clear "Correct!".
//!
//! Each lesson teaches one idea. The expected Bangla is exactly what the
//! engine types (checked by the test at the bottom), so a lesson can never
//! ask for something the keyboard does not do.

use iced::widget::{column, container, progress_bar, row, text_input};
use iced::{Alignment, Element, Length};

use super::icons::{self, Glyph};
use super::strings::{self as s, T, t};
use super::style::{self, NoticeKind};
use super::widgets::{self as w, Ui};
use super::{App, LESSON_INPUT, LearnMode, Message};

pub struct Lesson {
    /// What to type (English letters).
    pub typed: &'static str,
    /// What it becomes.
    pub bangla: &'static str,
    /// The one idea this lesson teaches.
    pub tip: T,
    /// The right word is not the first suggestion: the lesson shows the
    /// suggestion list and the learner picks it.
    pub pick: bool,
}

pub const LESSONS: [Lesson; 10] = [
    Lesson {
        typed: "ami",
        bangla: "আমি",
        tip: t(
            "শব্দটি মুখে যেভাবে বলেন, সেভাবে ইংরেজি অক্ষরে লিখুন।",
            "Type the word the way you say it, using English letters.",
        ),
        pick: false,
    },
    Lesson {
        typed: "bangla",
        bangla: "বাংলা",
        tip: t("ng লিখলে ং হয়।", "ng gives ং."),
        pick: false,
    },
    Lesson {
        typed: "amar desh",
        bangla: "আমার দেশ",
        tip: t(
            "দুটি শব্দের মাঝে Space চাবি চাপুন। এটি কিবোর্ডের সবচেয়ে লম্বা চাবি।",
            "Press Space between the two words. It is the longest key on the keyboard.",
        ),
        pick: false,
    },
    Lesson {
        typed: "tomake",
        bangla: "তোমাকে",
        tip: t(
            "লেখার সময় শব্দের একটি তালিকা আসে। প্রথম শব্দটি ঠিক না হলে তালিকা থেকে ঠিক শব্দটিতে ক্লিক করুন। (অন্য প্রোগ্রামে ↓ চাবি চেপে Space দিলেও হয়।)",
            "While you type, a list of words appears. If the first one is not right, click the right word in the list. (In other programs you can also press ↓ and then Space.)",
        ),
        pick: true,
    },
    Lesson {
        typed: "bhalO",
        bangla: "ভালো",
        tip: t(
            "বড় হাতের O দিলে ও-কার হয় (লো)। Shift চাবি চেপে ধরে o চাপুন।",
            "A capital O gives ো. Hold the Shift key and press o.",
        ),
        pick: false,
    },
    Lesson {
        typed: "amar sOnar bangla",
        bangla: "আমার সোনার বাংলা",
        tip: t(
            "সোনার শব্দেও বড় হাতের O লাগবে।",
            "The word sOnar also needs a capital O.",
        ),
        pick: false,
    },
    Lesson {
        typed: "Dhaka",
        bangla: "ঢাকা",
        tip: t(
            "বড় হাতের D দিলে ড হয়, আর Dh দিলে ঢ।",
            "A capital D gives ড, and Dh gives ঢ.",
        ),
        pick: false,
    },
    Lesson {
        typed: "123",
        bangla: "১২৩",
        tip: t(
            "ইংরেজি সংখ্যা চাপলেই বাংলা সংখ্যা হয়।",
            "English digits become Bangla digits.",
        ),
        pick: false,
    },
    Lesson {
        typed: "kemon achen?",
        bangla: "কেমন আছেন?",
        tip: t(
            "প্রশ্নের চিহ্ন (?) লিখতে Shift চেপে ধরে / চাবিটি চাপুন।",
            "For the question mark (?), hold Shift and press the / key.",
        ),
        pick: false,
    },
    Lesson {
        typed: "ami bhalO achi.",
        bangla: "আমি ভালো আছি।",
        tip: t(
            "শেষে ফুলস্টপ (.) দিলে বাংলা দাঁড়ি (।) হয়।",
            "A full stop (.) at the end gives the Bangla full stop (।).",
        ),
        pick: false,
    },
];

/// Spaces at the ends and doubled spaces do not count as mistakes.
fn normalise(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Does the typed Bangla match the lesson?
pub fn is_correct(lesson: &Lesson, output: &str) -> bool {
    normalise(output) == normalise(lesson.bangla)
}

pub fn view(app: &App, ui: Ui) -> Element<'_, Message> {
    let l = &app.lessons;
    let index = l.index.min(LESSONS.len() - 1);
    let lesson = &LESSONS[index];
    let correct = is_correct(lesson, &l.output);
    let last = index + 1 == LESSONS.len();

    // How far along, then what to type and what it becomes.
    let number = ui.fill(s::LESSON_OF, &[&ui.num(index + 1), &ui.num(LESSONS.len())]);
    let progress = progress_bar(0.0..=LESSONS.len() as f32, (index + 1) as f32)
        .length(Length::Fill)
        .girth(5)
        .style(style::progress(ui.c));
    let header = row![w::note(ui, number), progress]
        .spacing(ui.gap(12.0))
        .align_y(Alignment::Center);
    let target = row![
        container(w::bold(lesson.typed, ui.h1()).color(ui.c.text))
            .padding([ui.gap(4.0), ui.gap(14.0)])
            .style(style::tint(ui.c)),
        icons::line(Glyph::ArrowRight, ui.c.muted, ui.icon()),
        w::txt(lesson.bangla, ui.h1()).color(ui.c.text),
    ]
    .spacing(ui.gap(14.0))
    .align_y(Alignment::Center)
    .wrap()
    .vertical_spacing(ui.gap(8.0));
    let task = column![
        w::muted(ui, ui.t(s::LESSON_TYPE_THIS)),
        target,
        w::body(ui, ui.t(lesson.tip)),
    ]
    .spacing(ui.gap(10.0));

    let mut input = row![
        text_input(ui.t(s::LESSON_INPUT_LABEL), &l.input)
            .id(LESSON_INPUT)
            .on_input(Message::LessonInput)
            .on_submit_maybe(correct.then_some(if last {
                Message::LearnMode(LearnMode::Free)
            } else {
                Message::LessonGo(index + 1)
            }))
            .size(ui.h2())
            // Bangla letters arrive here directly when Avro is already on.
            .font(w::font_for(
                if l.input.is_empty() {
                    ui.t(s::LESSON_INPUT_LABEL)
                } else {
                    &l.input
                },
                false,
            ))
            .padding([ui.gap(11.0), ui.gap(14.0)])
            .style(style::input(ui.c))
    ]
    .spacing(ui.gap(12.0))
    .align_y(Alignment::Center);
    if correct {
        // A tick right next to the box the eyes are on.
        input = input.push(w::status_icon(ui, NoticeKind::Ok, ui.icon() * 1.9));
    }

    let mut col = column![header, task, input].spacing(ui.gap(16.0));
    if lesson.pick && !l.choices.is_empty() && !correct {
        col = col.push(choice_list(ui, &l.choices));
    }
    if !l.output.trim().is_empty() {
        let color = if correct { ui.c.ok_fg } else { ui.c.text };
        col = col.push(w::txt(l.output.as_str(), ui.h1()).color(color));
    }
    if correct {
        let message = if last {
            s::LESSON_ALL_DONE
        } else {
            s::LESSON_CORRECT
        };
        col = col.push(w::notice(ui, NoticeKind::Ok, ui.t(message), None));
    } else if l.input.trim().len() >= lesson.typed.len() {
        // Typed enough letters but it does not match: a gentle hint.
        let hint = if lesson.pick && !l.choices.is_empty() {
            ui.fill(s::LESSON_PICK_HINT, &[lesson.bangla])
        } else {
            ui.t(s::LESSON_NOT_YET).to_string()
        };
        col = col.push(w::notice(ui, NoticeKind::Info, hint, None));
    }

    let mut buttons = Vec::new();
    if index > 0 {
        buttons.push(w::icon_button(
            ui,
            Glyph::ArrowLeft,
            ui.t(s::LESSON_PREV),
            false,
            Some(Message::LessonGo(index - 1)),
        ));
    }
    if last {
        buttons.push(w::secondary(
            ui,
            ui.t(s::LESSON_START_OVER),
            Some(Message::LessonGo(0)),
        ));
        if correct {
            buttons.push(w::icon_button(
                ui,
                Glyph::ArrowRight,
                ui.t(s::LEARN_FREE),
                true,
                Some(Message::LearnMode(LearnMode::Free)),
            ));
        }
    } else {
        buttons.push(w::icon_button(
            ui,
            Glyph::ArrowRight,
            ui.t(s::LESSON_NEXT),
            correct,
            Some(Message::LessonGo(index + 1)),
        ));
    }
    w::card(ui, col.push(w::buttons(ui, buttons)))
}

/// The suggestion list, as buttons: the same choice the real suggestion
/// window offers.
fn choice_list<'a>(ui: Ui, choices: &[String]) -> Element<'a, Message> {
    let words = choices
        .iter()
        .map(|word| w::secondary(ui, word.clone(), Some(Message::LessonPick(word.clone()))))
        .collect();
    column![w::muted(ui, ui.t(s::LESSON_CHOOSE)), w::buttons(ui, words)]
        .spacing(ui.gap(8.0))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use avro_core::Engine;

    #[test]
    fn every_lesson_is_what_the_engine_types() {
        assert!((6..=10).contains(&LESSONS.len()));
        for lesson in &LESSONS {
            let mut engine = Engine::default();
            let typed = engine.type_text(lesson.typed);
            if lesson.pick {
                // Not the first suggestion, but in the list.
                assert_ne!(typed, lesson.bangla, "lesson {:?}", lesson.typed);
                let mut conv = super::super::Converter::new(Engine::default());
                let list = conv.candidates(lesson.typed);
                assert!(
                    list.iter().any(|w| w == lesson.bangla),
                    "lesson {:?}: {list:?}",
                    lesson.typed
                );
            } else {
                assert_eq!(typed, lesson.bangla, "lesson {:?}", lesson.typed);
            }
            assert!(!lesson.tip.bn.is_empty() && !lesson.tip.en.is_empty());
        }
    }

    #[test]
    fn spaces_do_not_count_as_mistakes() {
        let l = &LESSONS[2];
        assert!(is_correct(l, "আমার দেশ"));
        assert!(is_correct(l, "  আমার   দেশ "));
        assert!(!is_correct(l, "আমার"));
        assert!(!is_correct(l, "আমারদেশ"));
    }
}
