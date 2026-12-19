//! Headless screenshots of the welcome guide and every page, rendered with
//! the software renderer (no display needed). Not run by default:
//!
//! ```text
//! AVRO_SNAPSHOT_DIR=/tmp/avro-shots ICED_TEST_BACKEND=tiny-skia \
//!     cargo test -p avro-app snapshots -- --ignored
//! ```

use std::borrow::Cow;
use std::path::PathBuf;

use avro_shared::{Config, TextSize, UiLanguage};
use iced::Settings;

use super::widgets::{FONT_FILES, LATIN};
use super::{App, Message, Page, UpdateState, Welcome};
use crate::platform::ImStatus;
use crate::updater::Release;

fn render(dir: &std::path::Path, name: &str, app: &App, size: (f32, f32)) {
    let settings = Settings {
        fonts: FONT_FILES.iter().map(|f| Cow::Borrowed(*f)).collect(),
        default_font: LATIN,
        ..Settings::default()
    };
    let theme = app.colors().theme();
    let mut sim = iced_test::Simulator::with_size(settings, size, app.view());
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
    let mut app = App::new(config);
    app.words.loaded = true;
    app.im.status = Some(ImStatus::NeedsEnabling);
    app
}

#[test]
#[ignore = "writes screenshots; run manually with AVRO_SNAPSHOT_DIR set"]
fn render_all_pages() {
    let dir = PathBuf::from(std::env::var("AVRO_SNAPSHOT_DIR").expect("set AVRO_SNAPSHOT_DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let window = (1100.0, 780.0);

    for (lang, tag) in [(UiLanguage::Bangla, "bn"), (UiLanguage::English, "en")] {
        for step in 0..Welcome::STEPS {
            let mut a = app(lang, TextSize::Large, false);
            a.welcome = Some(Welcome {
                step,
                from_help: false,
            });
            if step == 4 {
                let _ = a.update(Message::WelcomeFill);
            }
            render(&dir, &format!("welcome-{}-{tag}", step + 1), &a, window);
        }

        for page in Page::ALL {
            let mut a = app(lang, TextSize::Large, false);
            a.page = page;
            match page {
                Page::Practice => {
                    let _ = a.update(Message::PracticeInput(
                        "ami tOmake bhalObasi. kSh ki krri".into(),
                    ));
                }
                Page::Typing => a.advanced_open = true,
                Page::Words => {
                    a.words.entries = vec![
                        ("bd".into(), "bangladesh".into()),
                        ("dhk".into(), "Dhaka".into()),
                    ];
                    a.words.to = "sondhZa".into();
                    a.words.from = "sn".into();
                }
                Page::Updates => {
                    a.update = UpdateState::Installing {
                        release: Release {
                            version: "1.1.0".into(),
                            notes: "## What's new\n- Faster suggestions\n- Bug fixes".into(),
                            page_url: "https://example.invalid".into(),
                            ..Default::default()
                        },
                        progress: 0.42,
                    };
                }
                _ => {}
            }
            render(
                &dir,
                &format!("page-{page:?}-{tag}").to_lowercase(),
                &a,
                window,
            );
            // The whole page, to check what is below the fold.
            render(
                &dir,
                &format!("full-{page:?}-{tag}").to_lowercase(),
                &a,
                (1100.0, 3400.0),
            );
        }
    }

    let mut a = app(UiLanguage::Bangla, TextSize::Large, true);
    let _ = a.update(Message::PracticeInput("ami banglay likhte pari".into()));
    render(&dir, "contrast-practice-bn", &a, window);
    a.page = Page::Look;
    render(&dir, "contrast-look-bn", &a, window);

    let mut a = app(UiLanguage::Bangla, TextSize::Huge, false);
    let _ = a.update(Message::PracticeInput("kemon achen?".into()));
    render(&dir, "huge-practice-bn", &a, window);
    let mut a = app(UiLanguage::English, TextSize::Normal, false);
    a.page = Page::Help;
    render(&dir, "normal-help-en", &a, (1366.0, 768.0));
}
