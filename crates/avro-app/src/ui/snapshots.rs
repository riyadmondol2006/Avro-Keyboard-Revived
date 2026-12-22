//! Headless screenshots of the welcome guide, every page and the main
//! states (lessons, keyboard pictures, high contrast, huge text, both
//! languages), rendered with the software renderer (no display needed).
//! Not run by default; use a release build, it is much faster:
//!
//! ```text
//! AVRO_SNAPSHOT_DIR=/tmp/avro-shots ICED_TEST_BACKEND=tiny-skia \
//!     cargo test --release -p avro-app snapshots -- --ignored
//! ```
//!
//! `AVRO_SNAPSHOT_FILTER=home` renders only the shots whose name contains
//! that text.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use avro_shared::{Config, TextSize, UiLanguage};
use iced::Settings;

use super::widgets::{FONT_FILES, LATIN};
use super::{App, LearnMode, Message, Page, UpdateState, Welcome};
use crate::platform::ImStatus;
use crate::updater::Release;

/// The smallest window the layout is designed for (an old 1024 × 768
/// screen minus the taskbar and title bar).
const SMALL: (f32, f32) = (1024.0, 700.0);
/// Tall enough to show a whole page, to check what is below the fold.
const FULL: (f32, f32) = (1024.0, 2600.0);

struct Shots {
    dir: PathBuf,
    filter: Option<String>,
}

impl Shots {
    fn render(&self, name: &str, app: &App, size: (f32, f32)) {
        if let Some(f) = &self.filter
            && !name.contains(f.as_str())
        {
            return;
        }
        render(&self.dir, name, app, size);
    }
}

fn render(dir: &Path, name: &str, app: &App, size: (f32, f32)) {
    render_at(dir, name, app, app.view(), size);
}

/// A single element (not the whole window) at 820 × 760.
fn render_element(dir: &Path, name: &str, app: &App, element: iced::Element<'_, Message>) {
    render_at(dir, name, app, element, (820.0, 760.0));
}

fn render_at(
    dir: &Path,
    name: &str,
    app: &App,
    element: iced::Element<'_, Message>,
    size: (f32, f32),
) {
    let settings = Settings {
        fonts: FONT_FILES.iter().map(|f| Cow::Borrowed(*f)).collect(),
        default_font: LATIN,
        ..Settings::default()
    };
    let theme = app.colors().theme();
    let mut sim = iced_test::Simulator::with_size(settings, size, element);
    let snapshot = sim.snapshot(&theme).expect("snapshot");
    let path = dir.join(format!("{name}.png"));
    // `matches_image` writes the file when it does not exist yet.
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with(&format!("{name}-"))
        {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    assert!(snapshot.matches_image(&path).expect("write png"));
}

fn app(lang: UiLanguage, size: TextSize, high_contrast: bool) -> App {
    let mut config = Config::default();
    config.ui.language = lang;
    config.ui.text_size = size;
    config.ui.high_contrast = high_contrast;
    config.ui.setup_done = true;
    // What most people see: Windows, with the original Avro's keys.
    config.ui.toggle_shortcut = "F12".into();
    config.ui.output_shortcut = "Shift+F12".into();
    let mut app = App::new(config);
    app.windows = true;
    app.words.loaded = true;
    app.im.status = Some(ImStatus::NeedsEnabling);
    app
}

fn page(lang: UiLanguage, page: Page) -> App {
    let mut a = app(lang, TextSize::Large, false);
    a.page = page;
    a
}

/// The lesson page at `index` with `typed` in the box.
fn lesson(mut a: App, index: usize, typed: &str) -> App {
    a.page = Page::Practice;
    a.learn_mode = LearnMode::Lessons;
    let _ = a.update(Message::LessonGo(index));
    let _ = a.update(Message::LessonInput(typed.into()));
    a
}

fn release() -> Release {
    Release {
        version: "1.1.0".into(),
        notes: "## What's new\n- Faster suggestions\n- Bug fixes".into(),
        page_url: "https://example.invalid".into(),
        ..Default::default()
    }
}

#[test]
#[ignore = "writes screenshots; run manually with AVRO_SNAPSHOT_DIR set"]
fn render_all_pages() {
    let dir = PathBuf::from(std::env::var("AVRO_SNAPSHOT_DIR").expect("set AVRO_SNAPSHOT_DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let shots = Shots {
        dir,
        filter: std::env::var("AVRO_SNAPSHOT_FILTER").ok(),
    };
    let last = super::lessons::LESSONS.len() - 1;

    for (lang, tag) in [(UiLanguage::Bangla, "bn"), (UiLanguage::English, "en")] {
        // --- welcome guide
        for step in 0..Welcome::STEPS {
            let mut a = app(lang, TextSize::Large, false);
            a.welcome = Some(Welcome {
                step,
                from_help: false,
            });
            if step == 4 {
                let _ = a.update(Message::WelcomeFill);
            }
            shots.render(&format!("welcome-{}-{tag}", step + 1), &a, SMALL);
        }

        // --- home, in every state of the input method
        for (state, status, checking) in [
            ("off", Some(ImStatus::NeedsEnabling), false),
            ("ready", Some(ImStatus::Ready), false),
            ("checking", None, true),
            ("missing", Some(ImStatus::NotInstalled), false),
            ("unknown", Some(ImStatus::Unknown("x".into())), false),
        ] {
            let mut a = page(lang, Page::Home);
            a.im.status = status;
            a.im.checking = checking;
            shots.render(&format!("home-{state}-{tag}"), &a, SMALL);
        }
        let a = page(lang, Page::Home);
        shots.render(&format!("full-home-{tag}"), &a, FULL);
        let mut a = page(lang, Page::Home);
        a.im.status = Some(ImStatus::Ready);
        a.config.updates.automatic = false;
        a.config.ui.toggle_shortcut = "Ctrl+Alt+B".into();
        a.config.ui.start_with_windows = false;
        shots.render(&format!("home-ready-noupdates-{tag}"), &a, SMALL);

        // --- lessons
        let base = || page(lang, Page::Practice);
        shots.render(
            &format!("lesson-1-empty-{tag}"),
            &lesson(base(), 0, ""),
            SMALL,
        );
        shots.render(
            &format!("lesson-5-wrong-{tag}"),
            &lesson(base(), 4, "bhalo"),
            SMALL,
        );
        let a = lesson(base(), 5, "amar sOnar bangla");
        shots.render(&format!("lesson-6-correct-{tag}"), &a, SMALL);
        shots.render(&format!("full-lesson-6-correct-{tag}"), &a, FULL);
        shots.render(
            &format!("full-lesson-4-choose-{tag}"),
            &lesson(base(), 3, "tomake"),
            FULL,
        );
        shots.render(
            &format!("lesson-last-done-{tag}"),
            &lesson(base(), last, "ami bhalO achi."),
            FULL,
        );
        let mut a = lesson(base(), 1, "ban");
        a.config.typing.layout = "probhat".into();
        shots.render(&format!("lesson-fixed-note-{tag}"), &a, SMALL);

        // --- free practice
        let mut a = page(lang, Page::Practice);
        let _ = a.update(Message::LearnMode(LearnMode::Free));
        let _ = a.update(Message::PracticeInput(
            "ami tOmake bhalObasi. kSh ki krri".into(),
        ));
        shots.render(&format!("practice-free-{tag}"), &a, SMALL);
        shots.render(&format!("full-practice-free-{tag}"), &a, FULL);

        // --- typing style
        let mut a = page(lang, Page::Typing);
        shots.render(&format!("typing-{tag}"), &a, SMALL);
        a.advanced_open = true;
        shots.render(&format!("full-typing-advanced-{tag}"), &a, FULL);
        a.confirm_bijoy = true;
        a.show_fixed = true;
        shots.render(&format!("full-typing-all-{tag}"), &a, FULL);
        let mut a = page(lang, Page::Typing);
        let _ = a.update(Message::SetLayout("probhat".into()));
        shots.render(&format!("full-typing-probhat-{tag}"), &a, FULL);
        let mut a = page(lang, Page::Typing);
        let _ = a.update(Message::SetLayout("national-jatiya".into()));
        let _ = a.update(Message::RestoreAsk);
        shots.render(&format!("full-typing-national-confirm-{tag}"), &a, FULL);

        // --- my words
        let mut a = page(lang, Page::Words);
        a.words.entries = vec![
            ("bd".into(), "bangladesh".into()),
            ("dhk".into(), "Dhaka".into()),
        ];
        a.words.to = "sondhZa".into();
        a.words.from = "sn".into();
        shots.render(&format!("words-{tag}"), &a, SMALL);
        shots.render(&format!("full-words-{tag}"), &a, FULL);

        // --- look
        let a = page(lang, Page::Look);
        shots.render(&format!("look-{tag}"), &a, SMALL);
        shots.render(&format!("full-look-{tag}"), &a, FULL);

        // --- fix old Bijoy text
        let mut a = page(lang, Page::Convert);
        a.convert.set_text("Avwg evsjvq Mvb MvB|");
        shots.render(&format!("full-convert-{tag}"), &a, FULL);

        // --- help, with an update being installed
        let mut a = page(lang, Page::Help);
        shots.render(&format!("help-{tag}"), &a, SMALL);
        let mut rules = page(lang, Page::Rules);
        shots.render(&format!("rules-{tag}"), &rules, SMALL);
        rules.config.ui.text_size = TextSize::Normal;
        shots.render(&format!("full-rules-{tag}"), &rules, FULL);
        a.update = UpdateState::Installing {
            release: release(),
            progress: 0.42,
        };
        shots.render(&format!("full-help-{tag}"), &a, FULL);
    }

    // --- high contrast
    let hc = |p: Page| {
        let mut a = app(UiLanguage::Bangla, TextSize::Large, true);
        a.page = p;
        a
    };
    shots.render("contrast-home-bn", &hc(Page::Home), SMALL);
    let mut a = hc(Page::Home);
    a.im.status = Some(ImStatus::Ready);
    shots.render("contrast-home-ready-bn", &a, SMALL);
    shots.render(
        "contrast-lesson-correct-bn",
        &lesson(hc(Page::Practice), 4, "bhalO"),
        SMALL,
    );
    let mut a = hc(Page::Typing);
    let _ = a.update(Message::SetLayout("probhat".into()));
    shots.render("contrast-typing-probhat-bn", &a, FULL);
    shots.render("contrast-look-bn", &hc(Page::Look), SMALL);
    let mut a = app(UiLanguage::Bangla, TextSize::Large, true);
    a.welcome = Some(Welcome {
        step: 3,
        from_help: false,
    });
    shots.render("contrast-welcome-4-bn", &a, SMALL);

    // --- huge text
    let huge = |p: Page| {
        let mut a = app(UiLanguage::Bangla, TextSize::Huge, false);
        a.page = p;
        a
    };
    shots.render("huge-home-bn", &huge(Page::Home), SMALL);
    shots.render("full-huge-home-bn", &huge(Page::Home), FULL);
    shots.render(
        "huge-lesson-bn",
        &lesson(huge(Page::Practice), 1, "bangla"),
        SMALL,
    );
    let mut a = huge(Page::Practice);
    let _ = a.update(Message::LearnMode(LearnMode::Free));
    let _ = a.update(Message::PracticeInput("kemon achen?".into()));
    shots.render("huge-practice-free-bn", &a, SMALL);
    let mut a = app(UiLanguage::English, TextSize::Huge, false);
    a.page = Page::Home;
    shots.render("huge-home-en", &a, SMALL);

    // --- the switching panel as it looks on the other systems
    let sentences = [
        (
            "switch-win10",
            "প্রথমে Windows + Space চেপে \"বাংলা\" বেছে নিন। তারপর বাংলা আর ইংরেজির মধ্যে যেতে F12 চাপুন, অথবা টাস্কবারের অ / A বোতামে ক্লিক করুন।",
            "First press Windows + Space and choose \"Bangla\". Then press F12 (or click the অ / A button on the taskbar) to switch between Bangla and English.",
            true,
        ),
        (
            "switch-win7",
            "প্রথমে বাঁ দিকের Alt + Shift একসাথে চেপে (অথবা নিচের ভাষা-বারে ক্লিক করে) \"বাংলা\" বেছে নিন। তারপর বাংলা আর ইংরেজির মধ্যে যেতে F12 চাপুন।",
            "First press the left Alt + Shift together (or click the language bar at the bottom) and choose \"Bangla\". Then press F12 to switch between Bangla and English.",
            true,
        ),
        (
            "switch-mac",
            "বাংলা আর ইংরেজির মধ্যে বদলাতে Control চাবি চেপে ধরে Space চাপুন, অথবা 🌐 (গ্লোব) চাবি চাপুন।",
            "To switch between Bangla and English, hold Control and press Space, or press the 🌐 (Globe) key.",
            false,
        ),
    ];
    for (name, bn, en, two_steps) in sentences {
        for (lang, tag) in [(UiLanguage::Bangla, "bn"), (UiLanguage::English, "en")] {
            let a = app(lang, TextSize::Large, false);
            let key = if two_steps { "F12" } else { "" };
            let panel = |a: &App| {
                iced::widget::container(super::switching::panel(
                    a.ui(),
                    super::switching::Ways {
                        system: (bn, en),
                        key,
                        bar: two_steps,
                        key_works_everywhere: false,
                    },
                ))
                .padding(24)
                .style(super::style::page(a.colors()))
                .into()
            };
            if shots
                .filter
                .as_ref()
                .is_none_or(|f| name.contains(f.as_str()))
            {
                render_element(&shots.dir, &format!("{name}-{tag}"), &a, panel(&a));
            }
        }
    }

    // --- normal text on a 1366 × 768 laptop
    let mut a = app(UiLanguage::English, TextSize::Normal, false);
    a.page = Page::Home;
    shots.render("normal-home-en", &a, (1366.0, 700.0));
    a.page = Page::Help;
    shots.render("normal-help-en", &a, (1366.0, 700.0));
}

/// Typing into the real lesson box (through the whole widget tree, sidebar
/// and page included) reaches the lesson and turns into "Correct!".
#[test]
fn typing_in_the_lesson_box_works() {
    let mut a = page(UiLanguage::Bangla, Page::Practice);
    a.learn_mode = LearnMode::Lessons;
    let messages: Vec<Message> = {
        let settings = Settings {
            fonts: FONT_FILES.iter().map(|f| Cow::Borrowed(*f)).collect(),
            default_font: LATIN,
            ..Settings::default()
        };
        let mut sim = iced_test::Simulator::with_size(settings, SMALL, a.view());
        sim.click(iced_test::selector::id(super::LESSON_INPUT))
            .expect("the lesson box is on the page");
        let _ = sim.typewrite("ami");
        sim.into_messages().collect()
    };
    for m in messages {
        let _ = a.update(m);
    }
    assert_eq!(a.lessons.input, "ami");
    assert!(super::lessons::is_correct(
        &super::lessons::LESSONS[0],
        &a.lessons.output
    ));
}
