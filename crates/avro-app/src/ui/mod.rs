//! The settings window: a welcome guide on first run, then six big pages
//! that are always in the same order (home, learn to type, typing style,
//! my words, look, help).
//!
//! Every change is saved immediately (the input methods watch the config
//! file). Anything slow (file writes, network, system commands) runs off
//! the UI thread and reports back with a [`Message`].

mod cheatsheet;
mod convert;
mod help;
mod home;
mod icons;
mod lessons;
mod look;
mod practice;
mod strings;
mod style;
mod switching;
mod system;
mod typing;
mod updates;
mod welcome;
mod widgets;
mod words;

#[cfg(test)]
mod snapshots;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use avro_core::autocorrect::AutoCorrect;
use avro_core::fixed::{self, FixedLayout};
use avro_core::keys::{KeyInput, Modifiers, key_for_us_char};
use avro_core::phonetic::{self, ParserOptions};
use avro_core::suggest::ChoiceMemory;
use avro_core::{Engine, EngineSettings};
use avro_shared::{Config, TextSize, UiLanguage, paths, userdata};
use iced::widget::{Id, button, column, container, image, operation, row, space};
use iced::{Alignment, Element, Length, Padding, Size, Subscription, Task, window};

use crate::platform::{self, ImStatus};
use crate::updater::{self, Check, Installed, Release};

use icons::Glyph;
use strings::{self as s, T};
use style::{Colors, NoticeKind};
use widgets::Ui;

/// The logo, 128 px (window icon and the header of the window).
const ICON_PNG: &[u8] = include_bytes!("../../assets/icon-128.png");

/// Sentence suggested in the welcome guide's practice step.
const WELCOME_SENTENCE: &str = "ami banglay likhte pari";

/// Text boxes that get the keyboard focus when their page opens.
const LESSON_INPUT: Id = Id::new("lesson-input");
const PRACTICE_INPUT: Id = Id::new("practice-input");

/// Default window size. Fits a 1366 × 768 laptop with the taskbar and the
/// title bar; on anything smaller the window fills the screen (see
/// [`fits`]).
const WINDOW_SIZE: Size = Size::new(980.0, 620.0);
/// Room the title bar and the taskbar need, above and below a window in the
/// middle of the screen.
const AROUND_WINDOW: f32 = 130.0;
const WINDOW_MIN_SIZE: Size = Size::new(720.0, 500.0);

/// Does the default window fit on a screen of this size?
fn fits(monitor: Size) -> bool {
    monitor.width >= WINDOW_SIZE.width && monitor.height >= WINDOW_SIZE.height + AROUND_WINDOW
}

/// When `run` started, to log how long the first frame took.
static STARTED: OnceLock<Instant> = OnceLock::new();
static FIRST_VIEW_LOGGED: AtomicBool = AtomicBool::new(false);

/// Open the settings window (blocks until it is closed).
pub fn run() {
    STARTED.get_or_init(Instant::now);
    #[cfg_attr(not(target_os = "linux"), allow(unused_mut))]
    let mut settings = window::Settings {
        size: WINDOW_SIZE,
        min_size: Some(WINDOW_MIN_SIZE),
        position: window::Position::Centered,
        // The icon is set once the window is open (see `Message::WindowOpened`):
        // iced logs the initial window attributes, and an icon there would
        // write its 256 KB of pixels into the log file on every start.
        ..Default::default()
    };
    #[cfg(target_os = "linux")]
    {
        settings.platform_specific.application_id = avro_shared::APP_ID.to_string();
    }
    let mut app = iced::application(App::boot, App::update, App::view)
        .title(avro_shared::APP_NAME)
        .subscription(App::subscription)
        .theme(|app: &App| app.colors().theme())
        .window(settings)
        .default_font(widgets::LATIN)
        .antialiasing(true);
    for font in widgets::FONT_FILES {
        app = app.font(font);
    }
    if let Err(e) = app.run() {
        log::error!("the settings window failed: {e}");
        eprintln!(
            "{}: could not open the settings window: {e}",
            avro_shared::APP_NAME
        );
    }
}

/// Decode the bundled PNG logo into RGBA pixels.
fn logo_rgba() -> Option<(u32, u32, Vec<u8>)> {
    match ::image::load_from_memory_with_format(ICON_PNG, ::image::ImageFormat::Png) {
        Ok(img) => {
            let img = img.to_rgba8();
            Some((img.width(), img.height(), img.into_raw()))
        }
        Err(e) => {
            log::warn!("could not decode the logo: {e}");
            None
        }
    }
}

fn window_icon() -> Option<window::Icon> {
    let (w, h, rgba) = logo_rgba()?;
    window::icon::from_rgba(rgba, w, h)
        .map_err(|e| log::warn!("invalid window icon: {e}"))
        .ok()
}

// ---------------------------------------------------------------- pages and settings

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Practice,
    Typing,
    Words,
    Look,
    Help,
    /// "Fix old Bijoy text" (opened from Home; the sidebar keeps six
    /// items).
    Convert,
    /// What to type for each letter (opened from Help).
    Rules,
}

impl Page {
    /// Always the same order: Home first, Help last.
    pub const ALL: [Page; 6] = [
        Page::Home,
        Page::Practice,
        Page::Typing,
        Page::Words,
        Page::Look,
        Page::Help,
    ];

    pub fn title(self) -> T {
        match self {
            Page::Home => s::NAV_HOME,
            Page::Practice => s::NAV_PRACTICE,
            Page::Typing => s::NAV_TYPING,
            Page::Words => s::NAV_WORDS,
            Page::Look => s::NAV_LOOK,
            Page::Help => s::NAV_HELP,
            Page::Convert => s::CONVERT_TITLE,
            Page::Rules => s::HELP_CHEAT_SHEET,
        }
    }

    /// The page this one is opened from, if it is not in the sidebar.
    fn parent(self) -> Option<Page> {
        match self {
            Page::Convert => Some(Page::Home),
            Page::Rules => Some(Page::Help),
            _ => None,
        }
    }

    pub fn glyph(self) -> Glyph {
        match self {
            Page::Home => Glyph::Home,
            Page::Practice => Glyph::Learn,
            Page::Typing => Glyph::Keyboard,
            Page::Words => Glyph::Words,
            Page::Look => Glyph::Look,
            Page::Help => Glyph::Help,
            Page::Convert | Page::Rules => Glyph::Words,
        }
    }
}

/// The two halves of the "learn to type" page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LearnMode {
    Lessons,
    Free,
}

/// Every on/off setting the window can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flag {
    Suggestions,
    Autocorrect,
    RememberChoices,
    DictionaryFirst,
    TabNext,
    PipeDot,
    JoNukta,
    ColonBisarga,
    EnglishWord,
    Bijoy,
    VowelForming,
    OldReph,
    ChandraFix,
    OldStyleTyping,
    HighContrast,
    ModeBanner,
    TypedLetters,
    TopBar,
    StartWithWindows,
    EnglishDigits,
    AutoUpdate,
}

/// The config field behind a flag; `$($r)+` is `&c` or `&mut c`.
macro_rules! flag_field {
    ($flag:expr, $($r:tt)+) => {
        match $flag {
            Flag::Suggestions => $($r)+.typing.suggestions,
            Flag::Autocorrect => $($r)+.typing.autocorrect,
            Flag::RememberChoices => $($r)+.typing.remember_choices,
            Flag::DictionaryFirst => $($r)+.typing.prefer_dictionary_word,
            Flag::TabNext => $($r)+.typing.tab_selects_next,
            Flag::PipeDot => $($r)+.typing.pipe_types_dot,
            Flag::JoNukta => $($r)+.typing.jo_nukta,
            Flag::ColonBisarga => $($r)+.typing.colon_is_bisharga,
            Flag::EnglishWord => $($r)+.typing.offer_english_word,
            Flag::Bijoy => $($r)+.typing.output_bijoy,
            Flag::VowelForming => $($r)+.typing.fixed.automatic_vowel_forming,
            Flag::OldReph => $($r)+.typing.fixed.old_style_reph,
            Flag::ChandraFix => $($r)+.typing.fixed.fix_chandra_position,
            Flag::OldStyleTyping => $($r)+.typing.fixed.full_old_style_typing,
            Flag::HighContrast => $($r)+.ui.high_contrast,
            Flag::ModeBanner => $($r)+.ui.show_mode_banner,
            Flag::TypedLetters => $($r)+.ui.show_typed_letters,
            Flag::TopBar => $($r)+.ui.show_top_bar,
            Flag::EnglishDigits => $($r)+.typing.english_digits,
            Flag::StartWithWindows => $($r)+.ui.start_with_windows,
            Flag::AutoUpdate => $($r)+.updates.automatic,
        }
    };
}

impl Flag {
    pub fn get(self, c: &Config) -> bool {
        *flag_field!(self, &c)
    }

    pub fn set(self, c: &mut Config, on: bool) {
        *flag_field!(self, &mut c) = on;
    }

    /// Does this flag change how text is typed?
    fn affects_typing(self) -> bool {
        !matches!(
            self,
            Flag::HighContrast
                | Flag::ModeBanner
                | Flag::TypedLetters
                | Flag::TopBar
                | Flag::StartWithWindows
                | Flag::AutoUpdate
        )
    }

    /// Title and, where the title does not say enough, one short line.
    pub fn texts(self) -> (T, Option<T>) {
        match self {
            Flag::Suggestions => (s::OPT_SUGGESTIONS, Some(s::OPT_SUGGESTIONS_DESC)),
            Flag::Autocorrect => (s::OPT_AUTOCORRECT, Some(s::OPT_AUTOCORRECT_DESC)),
            Flag::RememberChoices => (s::OPT_REMEMBER, Some(s::OPT_REMEMBER_DESC)),
            Flag::DictionaryFirst => (s::OPT_DICTIONARY_FIRST, Some(s::OPT_DICTIONARY_FIRST_DESC)),
            Flag::TabNext => (s::OPT_TAB_NEXT, None),
            Flag::PipeDot => (s::OPT_PIPE_DOT, Some(s::OPT_PIPE_DOT_DESC)),
            Flag::JoNukta => (s::OPT_JO_NUKTA, None),
            Flag::ColonBisarga => (s::OPT_COLON, Some(s::OPT_COLON_DESC)),
            Flag::EnglishWord => (s::OPT_ENGLISH_WORD, None),
            Flag::Bijoy => (s::OPT_BIJOY_TITLE, Some(s::OPT_BIJOY_DESC)),
            Flag::VowelForming => (s::OPT_VOWEL_FORMING, Some(s::OPT_VOWEL_FORMING_DESC)),
            Flag::OldReph => (s::OPT_OLD_REPH, Some(s::OPT_OLD_REPH_DESC)),
            Flag::ChandraFix => (s::OPT_CHANDRA, None),
            Flag::OldStyleTyping => (s::OPT_OLD_STYLE, Some(s::OPT_OLD_STYLE_DESC)),
            Flag::HighContrast => (s::OPT_HIGH_CONTRAST, Some(s::OPT_HIGH_CONTRAST_DESC)),
            Flag::ModeBanner => (s::OPT_BANNER, Some(s::OPT_BANNER_DESC)),
            Flag::TypedLetters => (s::OPT_TYPED_LETTERS, None),
            Flag::TopBar => (s::OPT_TOP_BAR, Some(s::OPT_TOP_BAR_DESC)),
            Flag::EnglishDigits => (s::OPT_ENGLISH_DIGITS, Some(s::OPT_ENGLISH_DIGITS_DESC)),
            Flag::StartWithWindows => (
                s::OPT_START_WITH_WINDOWS,
                Some(s::OPT_START_WITH_WINDOWS_DESC),
            ),
            Flag::AutoUpdate => (s::OPT_AUTO_UPDATE, Some(s::OPT_AUTO_UPDATE_DESC)),
        }
    }
}

pub fn text_size_name(size: TextSize) -> T {
    match size {
        TextSize::Normal => s::SIZE_NORMAL,
        TextSize::Large => s::SIZE_LARGE,
        TextSize::ExtraLarge => s::SIZE_EXTRA_LARGE,
        TextSize::Huge => s::SIZE_HUGE,
    }
}

/// Save this window's settings. Values that other programs own (where
/// the floating bar was dragged, its size, the time of the last update
/// check) are taken from the file, so this window never writes back an old
/// copy of them.
fn save_merged(mut mine: Config) -> Result<(), String> {
    if let Ok(disk) = Config::try_load() {
        mine.ui.top_bar_position = disk.ui.top_bar_position;
        mine.ui.top_bar_hint_shown = disk.ui.top_bar_hint_shown;
        mine.updates.last_check = mine.updates.last_check.max(disk.updates.last_check);
    }
    mine.save().map_err(|e| e.to_string())
}

/// Fires when the settings file changes on disk (the floating bar moves or
/// changes something while this window is open). A plain thread looks at
/// the file's time every two seconds: the thread-pool executor has no
/// timers, and this costs nothing measurable.
fn config_file_changes() -> impl iced::futures::Stream<Item = Message> {
    iced::stream::channel(1, async |output| {
        std::thread::Builder::new()
            .name("settings-file-watch".into())
            .spawn(move || {
                let mut output = output;
                let mut last = Config::modified();
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(2));
                    let now = Config::modified();
                    if now != last {
                        last = now;
                        if output.try_send(Message::ConfigFileChanged).is_err()
                            && output.is_closed()
                        {
                            return;
                        }
                    }
                }
            })
            .ok();
        std::future::pending::<()>().await;
    })
}

pub fn parser_options(t: &EngineSettings) -> ParserOptions {
    ParserOptions {
        jo_nukta: t.jo_nukta,
        colon_is_bisharga: t.colon_is_bisharga,
    }
}

// ---------------------------------------------------------------- notices

/// A message shown to the user, kept language-neutral so it follows a
/// language switch.
#[derive(Debug, Clone, PartialEq)]
pub enum Text {
    T(T, Vec<String>),
    Pair(String, String),
}

impl Text {
    pub fn of(t: T) -> Self {
        Text::T(t, Vec::new())
    }

    pub fn with(t: T, arg: impl Into<String>) -> Self {
        Text::T(t, vec![arg.into()])
    }

    pub fn get(&self, lang: UiLanguage) -> String {
        match self {
            Text::T(t, args) => {
                let args: Vec<&str> = args.iter().map(String::as_str).collect();
                t.fill(lang, &args)
            }
            Text::Pair(bn, en) => match lang {
                UiLanguage::Bangla => bn.clone(),
                UiLanguage::English => en.clone(),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub kind: NoticeKind,
    pub text: Text,
    pub details: Option<String>,
}

impl Notice {
    pub fn new(kind: NoticeKind, text: Text) -> Self {
        Self {
            kind,
            text,
            details: None,
        }
    }

    pub fn error(t: T, details: impl Into<String>) -> Self {
        Self {
            kind: NoticeKind::Error,
            text: Text::of(t),
            details: Some(details.into()),
        }
    }

    pub fn view<'a>(&self, ui: Ui) -> Element<'a, Message> {
        widgets::notice(ui, self.kind, self.text.get(ui.lang), self.details.clone())
    }
}

// ---------------------------------------------------------------- state

/// English letters in, Bangla out, the way the keyboard types them.
struct Converter {
    engine: Engine,
    /// Converted words. Words are independent (Space finishes a word), so
    /// only the word being typed has to be converted on each key press.
    cache: HashMap<String, String>,
}

impl Converter {
    /// More distinct words than anyone types in a practice session; the
    /// cache starts over when it is reached, so it cannot grow forever.
    const MAX_CACHED: usize = 4000;

    fn new(engine: Engine) -> Self {
        Self {
            engine,
            cache: HashMap::new(),
        }
    }

    fn convert(&mut self, input: &str) -> String {
        if self.cache.len() > Self::MAX_CACHED {
            self.cache.clear();
        }
        let mut out = String::with_capacity(input.len() * 3);
        let mut word = String::new();
        for c in input.chars() {
            if c.is_whitespace() {
                self.flush_word(&mut word, &mut out);
                out.push(c);
            } else {
                word.push(c);
            }
        }
        self.flush_word(&mut word, &mut out);
        out
    }

    /// The suggestion list for one word, without the English word itself.
    fn candidates(&mut self, word: &str) -> Vec<String> {
        self.engine.reset();
        for c in word.chars() {
            if let Some((code, shift)) = key_for_us_char(c) {
                self.engine.process_key(&KeyInput::new(
                    code,
                    Modifiers {
                        shift,
                        ..Default::default()
                    },
                ));
            }
        }
        let list = self
            .engine
            .candidates()
            .iter()
            .filter(|w| !w.is_ascii())
            .take(5)
            .cloned()
            .collect();
        self.engine.reset();
        list
    }

    fn flush_word(&mut self, word: &mut String, out: &mut String) {
        if word.is_empty() {
            return;
        }
        match self.cache.get(word.as_str()) {
            Some(b) => out.push_str(b),
            None => {
                self.engine.reset();
                let b = self.engine.type_text(word);
                out.push_str(&b);
                self.cache.insert(std::mem::take(word), b);
            }
        }
        word.clear();
    }
}

/// Free practice box: English letters in, Bangla out.
struct Practice {
    input: String,
    output: String,
    copied: bool,
    conv: Converter,
}

/// The guided lessons. The converter uses the default settings (plain
/// Avro Phonetic), so the lessons always behave as written.
struct Lessons {
    index: usize,
    input: String,
    output: String,
    /// Suggestions for the word being typed (lessons that teach the list).
    choices: Vec<String>,
    /// Made on the first key press, not at startup.
    conv: Option<Converter>,
}

impl Lessons {
    fn new() -> Self {
        Self {
            index: 0,
            input: String::new(),
            output: String::new(),
            choices: Vec::new(),
            conv: None,
        }
    }

    fn set_input(&mut self, input: String) {
        let conv = self
            .conv
            .get_or_insert_with(|| Converter::new(Engine::default()));
        self.output = conv.convert(&input);
        let pick = lessons::LESSONS[self.index.min(lessons::LESSONS.len() - 1)].pick;
        self.choices = match input.split_whitespace().last() {
            Some(word) if pick && !input.ends_with(char::is_whitespace) => conv.candidates(word),
            _ => Vec::new(),
        };
        self.input = input;
    }

    /// The learner clicked a word in the suggestion list: it replaces the
    /// word being typed.
    fn pick(&mut self, word: String) {
        let keep = self
            .output
            .char_indices()
            .rev()
            .find(|(_, c)| c.is_whitespace())
            .map(|(i, c)| i + c.len_utf8())
            .unwrap_or(0);
        self.output.truncate(keep);
        self.output.push_str(&word);
        self.choices.clear();
    }

    fn go(&mut self, index: usize) {
        self.index = index.min(lessons::LESSONS.len() - 1);
        self.input.clear();
        self.output.clear();
        self.choices.clear();
    }
}

impl Practice {
    fn new() -> Self {
        Self {
            input: String::new(),
            output: String::new(),
            copied: false,
            conv: Converter::new(Engine::default()),
        }
    }

    fn set_engine(
        &mut self,
        settings: &EngineSettings,
        autocorrect: Arc<AutoCorrect>,
        memory: ChoiceMemory,
    ) {
        // Always show real Bangla here, even when Bijoy output is on.
        let mut settings = settings.clone();
        settings.output_bijoy = false;
        let mut engine = Engine::new(settings);
        engine.set_autocorrect(autocorrect);
        engine.set_memory(memory);
        self.conv = Converter::new(engine);
        self.output = self.conv.convert(&self.input);
    }

    fn set_input(&mut self, input: String) {
        self.output = self.conv.convert(&input);
        self.input = input;
        self.copied = false;
    }
}

/// The user's own autocorrect words and remembered choices.
#[derive(Default)]
struct Words {
    loaded: bool,
    entries: Vec<(String, String)>,
    from: String,
    to: String,
    search: String,
    notice: Option<Notice>,
    /// Last removed entry and where it was, for "Undo".
    undo: Option<(usize, (String, String))>,
    choices: ChoiceMemory,
    confirm_forget: bool,
    forget_notice: Option<Notice>,
}

#[derive(Debug, Clone, PartialEq)]
enum UpdateState {
    Idle,
    Checking,
    UpToDate,
    Available(Release),
    CheckFailed(String),
    Installing { release: Release, progress: f32 },
    Installed(Installed),
    InstallFailed { release: Release, error: String },
}

#[derive(Default)]
struct InputMethod {
    status: Option<ImStatus>,
    checking: bool,
    enabling: bool,
    notice: Option<Notice>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Welcome {
    step: usize,
    /// Opened again from the Help page (go back there when finished).
    from_help: bool,
}

impl Welcome {
    const STEPS: usize = 5;
}

pub struct App {
    /// Windows has the floating bar and its keys (a field, so the pictures
    /// can show it on every system).
    windows: bool,
    config: Config,
    page: Page,
    welcome: Option<Welcome>,
    save_error: Option<String>,
    logo: image::Handle,
    io: system::Worker,
    layouts: Vec<Arc<FixedLayout>>,
    /// Pictures of the fixed keyboards (still compressed; see `typing.rs`).
    pictures: Vec<(&'static str, image::Handle)>,
    learn_mode: LearnMode,
    lessons: Lessons,
    practice: Practice,
    advanced_open: bool,
    confirm_restore: bool,
    /// Asking before turning on Bijoy (ANSI) output.
    confirm_bijoy: bool,
    /// The fixed keyboards are listed on the typing page.
    show_fixed: bool,
    typing_restored: bool,
    words: Words,
    update: UpdateState,
    im: InputMethod,
    cheat: Vec<cheatsheet::Group>,
    help_notice: Option<Notice>,
    /// Suggestions for "ami", shown in the text size preview.
    preview_candidates: Vec<String>,
    /// Settings writes not finished yet (while > 0, a change of the file
    /// on disk is our own).
    saves_in_flight: std::cell::Cell<u32>,
    convert: convert::Convert,
    /// Where the original Avro Keyboard keeps the user's words (Windows).
    original_avro: Option<std::path::PathBuf>,
    importing: bool,
    import_notice: Option<Notice>,
    /// The settings file was damaged and set aside (shown on Home).
    config_notice: Option<Notice>,
}

#[derive(Debug, Clone)]
pub enum InstallEvent {
    Progress(f32),
    Finished(Result<Installed, String>),
}

#[derive(Debug, Clone)]
pub enum Message {
    WindowOpened(window::Id),
    /// The size of the screen the window is on.
    ScreenKnown(window::Id, Option<Size>),
    WindowFocused,
    /// Another program (the floating bar, the input method) changed the
    /// settings file.
    ConfigFileChanged,
    Nav(Page),
    Toggle(Flag),
    SetLayout(String),
    SetShortcut(String),
    SetOutputShortcut(String),
    SetLanguage(UiLanguage),
    SetTextSize(TextSize),
    ShowAdvanced,
    RestoreAsk,
    RestoreCancel,
    BijoyAsk,
    BijoyCancel,
    ShowFixedLayouts,
    RestoreTypingDefaults,
    Saved(Result<(), String>),

    LearnMode(LearnMode),
    LessonInput(String),
    LessonPick(String),
    LessonGo(usize),

    ConvertEdit(iced::widget::text_editor::Action),
    ConvertPaste,
    ConvertPasted(Option<String>),
    ConvertClear,
    ConvertDirection(bool),
    ConvertCopy,
    ImportAvro,
    AvroImported(Result<userdata::ImportReport, String>),

    PracticeInput(String),
    PracticeExample(&'static str),
    PracticeClear,
    PracticeCopy,

    UserDataLoaded(Result<(Vec<(String, String)>, ChoiceMemory), String>),
    WordFrom(String),
    WordTo(String),
    WordSearch(String),
    WordAdd,
    WordRemove(String),
    WordUndo,
    WordsSaved(Result<(), String>),
    ForgetAsk,
    ForgetCancel,
    ForgetConfirm,
    Forgotten(Result<(), String>),

    CheckUpdates,
    UpdateChecked(Result<Check, String>),
    InstallUpdate,
    Install(InstallEvent),
    OpenUrl(String),

    ImRefresh,
    ImStatusLoaded(Result<ImStatus, String>),
    ImEnable,
    ImEnabled(Result<(String, String), String>),
    ImOpenSettings,
    ImSettingsOpened(Result<(), String>),

    PrintCheatSheet,
    CheatSheetOpened(Result<(), String>),
    OpenLogs,
    OpenWebsite,
    Opened(Result<(), String>),
    ShowWelcome,

    WelcomeBack,
    WelcomeNext,
    WelcomeFinish,
    WelcomeFill,
}

impl App {
    fn boot() -> (App, Task<Message>) {
        // A damaged settings file is set aside (and the user told), never
        // silently replaced.
        let (config, backup) = Config::load_or_backup();
        let mut app = App::new(config);
        if let Some(path) = backup {
            log::warn!("the settings file was damaged; kept as {}", path.display());
            app.config_notice = Some(Notice::new(
                NoticeKind::Warning,
                Text::with(s::CONFIG_DAMAGED, path.display().to_string()),
            ));
        }
        app.original_avro = userdata::find_original_avro();
        let app = app;
        let load = Task::perform(
            app.io
                .run(|| Ok((userdata::load_user_autocorrect(), userdata::load_choices()))),
            Message::UserDataLoaded,
        );
        let im = app.refresh_im_task();
        let mut app = app;
        app.im.checking = true;
        (app, Task::batch([load, im]))
    }

    fn new(config: Config) -> App {
        let welcome = (!config.ui.setup_done).then_some(Welcome {
            step: 0,
            from_help: false,
        });
        let mut app = App {
            windows: platform::HAS_TOP_BAR,
            config,
            page: Page::Home,
            welcome,
            save_error: None,
            // Decoded by the renderer when first drawn.
            logo: image::Handle::from_bytes(ICON_PNG),
            io: system::Worker::new(),
            layouts: fixed::builtin_layouts(),
            pictures: typing::PICTURES
                .iter()
                .map(|(id, png)| (*id, image::Handle::from_bytes(*png)))
                .collect(),
            learn_mode: LearnMode::Lessons,
            lessons: Lessons::new(),
            practice: Practice::new(),
            advanced_open: false,
            confirm_restore: false,
            confirm_bijoy: false,
            show_fixed: false,
            typing_restored: false,
            words: Words::default(),
            update: UpdateState::Idle,
            im: InputMethod::default(),
            cheat: Vec::new(),
            help_notice: None,
            preview_candidates: Vec::new(),
            saves_in_flight: std::cell::Cell::new(0),
            convert: convert::Convert::default(),
            original_avro: None,
            importing: false,
            import_notice: None,
            config_notice: None,
        };
        app.typing_changed();
        app
    }

    pub fn colors(&self) -> Colors {
        Colors::new(self.config.ui.high_contrast)
    }

    fn ui(&self) -> Ui {
        Ui {
            lang: self.config.ui.language,
            scale: self.config.ui.text_size.scale(),
            c: self.colors(),
        }
    }

    fn autocorrect(&self) -> Arc<AutoCorrect> {
        Arc::new(AutoCorrect::builtin().with_user_entries(&self.words.entries))
    }

    /// Typing settings, user words or remembered choices changed: rebuild
    /// everything that shows typed Bangla.
    fn typing_changed(&mut self) {
        let typing = self.config.typing.clone();
        self.practice
            .set_engine(&typing, self.autocorrect(), self.words.choices.clone());
        self.cheat = cheatsheet::groups(parser_options(&typing));
        self.preview_candidates = preview_candidates(&typing);
    }

    fn save(&self) -> Task<Message> {
        let config = self.config.clone();
        self.saves_in_flight.set(self.saves_in_flight.get() + 1);
        Task::perform(self.io.run(move || save_merged(config)), Message::Saved)
    }

    /// Save, then start, close or refresh the floating bar's process to
    /// match (only then: it reads the file).
    fn save_and_sync_bar(&self) -> Task<Message> {
        let config = self.config.clone();
        self.saves_in_flight.set(self.saves_in_flight.get() + 1);
        Task::perform(
            self.io.run(move || {
                save_merged(config.clone())?;
                platform::sync_top_bar(&config);
                Ok(())
            }),
            Message::Saved,
        )
    }

    fn save_words(&self) -> Task<Message> {
        let entries = self.words.entries.clone();
        Task::perform(
            self.io
                .run(move || userdata::save_user_autocorrect(&entries).map_err(|e| e.to_string())),
            Message::WordsSaved,
        )
    }

    fn refresh_im_task(&self) -> Task<Message> {
        Task::perform(
            system::background(|| Ok(platform::input_method_status())),
            Message::ImStatusLoaded,
        )
    }

    fn refresh_im(&mut self) -> Task<Message> {
        if self.im.checking || self.im.enabling {
            return Task::none();
        }
        self.im.checking = true;
        self.refresh_im_task()
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            window::open_events().map(Message::WindowOpened),
            // Coming back from the system's keyboard settings: look again
            // whether Bangla typing is on now. Only fires on focus changes.
            iced::event::listen_with(|event, _, _| match event {
                iced::Event::Window(window::Event::Focused) => Some(Message::WindowFocused),
                _ => None,
            }),
            Subscription::run(config_file_changes),
        ])
    }

    /// Is the "is Bangla typing ready?" card on screen?
    fn shows_im_status(&self) -> bool {
        match self.welcome {
            Some(w) => w.step == 3,
            None => self.page == Page::Home,
        }
    }

    /// Put the keyboard focus in the text box of the learn page.
    fn focus_learn_input(&self) -> Task<Message> {
        match self.learn_mode {
            LearnMode::Lessons => operation::focus(LESSON_INPUT),
            LearnMode::Free => operation::focus(PRACTICE_INPUT),
        }
    }

    fn finish_welcome(&mut self) -> Task<Message> {
        let from_help = self.welcome.is_some_and(|w| w.from_help);
        self.welcome = None;
        self.page = if from_help { Page::Help } else { Page::Home };
        if self.config.ui.setup_done {
            return Task::none();
        }
        self.config.ui.setup_done = true;
        self.save()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::WindowOpened(id) => {
                let icon = window_icon().map_or_else(Task::none, |i| window::set_icon(id, i));
                let screen =
                    window::monitor_size(id).map(move |size| Message::ScreenKnown(id, size));
                Task::batch([icon, screen])
            }
            // A small screen, or a big scale: the lower buttons would be
            // behind the taskbar.
            Message::ScreenKnown(id, Some(size)) if !fits(size) => window::maximize(id, true),
            Message::ScreenKnown(..) => Task::none(),
            Message::ConfigFileChanged => {
                if self.saves_in_flight.get() > 0 {
                    return Task::none();
                }
                // A file being written or damaged right now is ignored:
                // adopting defaults from it would later be saved.
                let Ok(disk) = Config::try_load() else {
                    return Task::none();
                };
                if disk != self.config {
                    log::info!("the settings were changed by another program: reloading");
                    let typing = disk.typing != self.config.typing;
                    self.config = disk;
                    if typing {
                        self.typing_changed();
                    }
                }
                Task::none()
            }
            Message::WindowFocused => {
                let ready = matches!(self.im.status, Some(ImStatus::Ready));
                if self.shows_im_status() && !ready {
                    return self.refresh_im();
                }
                Task::none()
            }
            Message::Nav(page) => {
                self.page = page;
                self.typing_restored = false;
                self.confirm_restore = false;
                match page {
                    Page::Home => self.refresh_im(),
                    Page::Practice => self.focus_learn_input(),
                    _ => Task::none(),
                }
            }
            Message::BijoyAsk => {
                self.confirm_bijoy = true;
                Task::none()
            }
            Message::BijoyCancel => {
                self.confirm_bijoy = false;
                Task::none()
            }
            Message::ShowFixedLayouts => {
                self.show_fixed = true;
                Task::none()
            }
            Message::Toggle(flag) => {
                if matches!(flag, Flag::Bijoy) {
                    self.confirm_bijoy = false;
                }
                let on = !flag.get(&self.config);
                flag.set(&mut self.config, on);
                if flag.affects_typing() {
                    self.typing_restored = false;
                    self.typing_changed();
                }
                if matches!(flag, Flag::TopBar) {
                    // Start (or close) the bar only once the file says so:
                    // the bar reads it when it starts.
                    return self.save_and_sync_bar();
                }
                let save = self.save();
                if matches!(flag, Flag::AutoUpdate) {
                    // The scheduled updater (Windows task / Linux timer) reads
                    // a machine-wide switch; keep it in step.
                    let policy = Task::perform(
                        system::background(move || updater::set_policy(on)),
                        Message::Opened,
                    );
                    return Task::batch([save, policy]);
                }
                save
            }
            Message::SetShortcut(spec) => {
                self.config.ui.toggle_shortcut = spec;
                // The bar's process listens for this key.
                self.save_and_sync_bar()
            }
            Message::SetOutputShortcut(spec) => {
                self.config.ui.output_shortcut = spec;
                self.save()
            }
            Message::SetLayout(id) => {
                self.config.typing.layout = id;
                self.typing_restored = false;
                self.typing_changed();
                self.save()
            }
            Message::SetLanguage(lang) => {
                self.config.ui.language = lang;
                self.save()
            }
            Message::SetTextSize(size) => {
                self.config.ui.text_size = size;
                self.save()
            }
            Message::ShowAdvanced => {
                self.advanced_open = true;
                Task::none()
            }
            Message::RestoreAsk => {
                self.confirm_restore = true;
                self.typing_restored = false;
                Task::none()
            }
            Message::RestoreCancel => {
                self.confirm_restore = false;
                Task::none()
            }
            Message::RestoreTypingDefaults => {
                self.config.typing = EngineSettings::default();
                self.confirm_restore = false;
                self.typing_restored = true;
                self.typing_changed();
                self.save()
            }
            Message::Saved(result) => {
                self.saves_in_flight
                    .set(self.saves_in_flight.get().saturating_sub(1));
                if let Err(e) = &result {
                    log::error!("could not save the configuration: {e}");
                }
                self.save_error = result.err();
                Task::none()
            }

            Message::LearnMode(mode) => {
                self.learn_mode = mode;
                self.page = Page::Practice;
                self.focus_learn_input()
            }
            Message::LessonInput(text) => {
                self.lessons.set_input(text);
                Task::none()
            }
            Message::LessonPick(word) => {
                self.lessons.pick(word);
                operation::focus(LESSON_INPUT)
            }
            Message::LessonGo(index) => {
                self.lessons.go(index);
                operation::focus(LESSON_INPUT)
            }
            Message::ConvertEdit(action) => {
                let edit = action.is_edit();
                self.convert.input.perform(action);
                if edit {
                    self.convert.update();
                }
                Task::none()
            }
            Message::ConvertPaste => iced::clipboard::read().map(Message::ConvertPasted),
            Message::ConvertPasted(text) => {
                if let Some(text) = text {
                    self.convert.set_text(&text);
                }
                Task::none()
            }
            Message::ConvertClear => {
                self.convert.set_text("");
                Task::none()
            }
            Message::ConvertDirection(to_unicode) => {
                self.convert.to_unicode = to_unicode;
                self.convert.chosen = true;
                self.convert.update();
                Task::none()
            }
            Message::ConvertCopy => {
                self.convert.copied = true;
                iced::clipboard::write(self.convert.output.clone())
            }
            Message::ImportAvro => {
                let Some(dir) = self.original_avro.clone() else {
                    return Task::none();
                };
                self.importing = true;
                self.import_notice = None;
                Task::perform(
                    self.io.run(move || userdata::import_original_avro(&dir)),
                    Message::AvroImported,
                )
            }
            Message::AvroImported(result) => {
                self.importing = false;
                match result {
                    Ok(r) => {
                        self.import_notice = Some(Notice::new(
                            NoticeKind::Ok,
                            Text::T(
                                s::IMPORT_DONE,
                                vec![
                                    s::num(self.config.ui.language, r.words_added),
                                    s::num(self.config.ui.language, r.choices_added),
                                ],
                            ),
                        ));
                        // Read both lists again: saving the old copy would
                        // undo the import.
                        Task::perform(
                            self.io.run(|| {
                                Ok((userdata::load_user_autocorrect(), userdata::load_choices()))
                            }),
                            Message::UserDataLoaded,
                        )
                    }
                    Err(e) => {
                        log::warn!("import from the original Avro failed: {e}");
                        self.import_notice = Some(Notice::error(s::IMPORT_FAILED, e));
                        Task::none()
                    }
                }
            }
            Message::PracticeInput(text) => {
                self.practice.set_input(text);
                Task::none()
            }
            Message::PracticeExample(text) => {
                self.practice.set_input(text.to_string());
                Task::none()
            }
            Message::PracticeClear => {
                self.practice.set_input(String::new());
                Task::none()
            }
            Message::PracticeCopy => {
                self.practice.copied = true;
                iced::clipboard::write(self.practice.output.clone())
            }

            Message::UserDataLoaded(result) => {
                match result {
                    Ok((entries, choices)) => {
                        self.words.entries = entries;
                        self.words.choices = choices;
                    }
                    Err(e) => log::warn!("could not load the user's words: {e}"),
                }
                self.words.loaded = true;
                self.typing_changed();
                Task::none()
            }
            Message::WordFrom(v) => {
                self.words.from = v;
                Task::none()
            }
            Message::WordTo(v) => {
                self.words.to = v;
                Task::none()
            }
            Message::WordSearch(v) => {
                self.words.search = v;
                Task::none()
            }
            Message::WordAdd => self.add_word(),
            Message::WordRemove(key) => {
                let Some(index) = self.words.entries.iter().position(|(k, _)| *k == key) else {
                    return Task::none();
                };
                let entry = self.words.entries.remove(index);
                self.words.notice = Some(Notice::new(
                    NoticeKind::Ok,
                    Text::with(s::WORDS_REMOVED, entry.0.clone()),
                ));
                self.words.undo = Some((index, entry));
                self.typing_changed();
                self.save_words()
            }
            Message::WordUndo => {
                let Some((index, entry)) = self.words.undo.take() else {
                    return Task::none();
                };
                self.words.entries.retain(|(k, _)| *k != entry.0);
                let index = index.min(self.words.entries.len());
                self.words.entries.insert(index, entry);
                self.words.notice = None;
                self.typing_changed();
                self.save_words()
            }
            Message::WordsSaved(result) => {
                if let Err(e) = result {
                    log::error!("could not save the user's words: {e}");
                    self.words.undo = None;
                    self.words.notice = Some(Notice::error(s::WORDS_SAVE_FAILED, e));
                }
                Task::none()
            }
            Message::ForgetAsk => {
                self.words.confirm_forget = true;
                self.words.forget_notice = None;
                Task::none()
            }
            Message::ForgetCancel => {
                self.words.confirm_forget = false;
                Task::none()
            }
            Message::ForgetConfirm => {
                self.words.confirm_forget = false;
                Task::perform(self.io.run(clear_remembered_choices), Message::Forgotten)
            }
            Message::Forgotten(result) => {
                match result {
                    Ok(()) => {
                        self.words.choices = ChoiceMemory::default();
                        self.words.forget_notice =
                            Some(Notice::new(NoticeKind::Ok, Text::of(s::FORGET_DONE)));
                        self.typing_changed();
                    }
                    Err(e) => {
                        log::error!("could not clear remembered choices: {e}");
                        self.words.forget_notice = Some(Notice::error(s::FORGET_FAILED, e));
                    }
                }
                Task::none()
            }

            Message::CheckUpdates => {
                if matches!(
                    self.update,
                    UpdateState::Checking | UpdateState::Installing { .. }
                ) {
                    return Task::none();
                }
                self.update = UpdateState::Checking;
                Task::perform(system::background(updater::check), Message::UpdateChecked)
            }
            Message::UpdateChecked(result) => {
                self.update = match result {
                    Ok(Check::UpToDate) => UpdateState::UpToDate,
                    Ok(Check::Available(release)) => UpdateState::Available(release),
                    Err(e) => {
                        log::warn!("update check failed: {e}");
                        UpdateState::CheckFailed(e)
                    }
                };
                if matches!(
                    self.update,
                    UpdateState::UpToDate | UpdateState::Available(_)
                ) {
                    self.config.updates.last_check = unix_now();
                    return self.save();
                }
                Task::none()
            }
            Message::InstallUpdate => {
                let release = match &self.update {
                    UpdateState::Available(r) | UpdateState::InstallFailed { release: r, .. } => {
                        r.clone()
                    }
                    _ => return Task::none(),
                };
                self.update = UpdateState::Installing {
                    release: release.clone(),
                    progress: 0.0,
                };
                Task::run(install_update(release), Message::Install)
            }
            Message::Install(InstallEvent::Progress(p)) => {
                if let UpdateState::Installing { progress, .. } = &mut self.update {
                    *progress = p.clamp(0.0, 1.0);
                }
                Task::none()
            }
            Message::Install(InstallEvent::Finished(result)) => {
                let release = match &self.update {
                    UpdateState::Installing { release, .. } => release.clone(),
                    _ => return Task::none(),
                };
                match result {
                    Ok(Installed::InstallerStarted) => {
                        log::info!("update installer started; closing the settings window");
                        self.update = UpdateState::Installed(Installed::InstallerStarted);
                        iced::exit()
                    }
                    Ok(done) => {
                        self.update = UpdateState::Installed(done);
                        Task::none()
                    }
                    Err(error) => {
                        log::error!("update install failed: {error}");
                        self.update = UpdateState::InstallFailed { release, error };
                        Task::none()
                    }
                }
            }
            Message::OpenUrl(url) => Task::perform(
                system::background(move || system::open(&url)),
                Message::Opened,
            ),

            Message::ImRefresh => self.refresh_im(),
            Message::ImStatusLoaded(result) => {
                self.im.checking = false;
                self.im.status = Some(result.unwrap_or_else(ImStatus::Unknown));
                if let Some(ImStatus::Unknown(detail)) = &self.im.status {
                    log::warn!("input method status unknown: {detail}");
                }
                Task::none()
            }
            Message::ImEnable => {
                if self.im.enabling {
                    return Task::none();
                }
                self.im.enabling = true;
                self.im.notice = None;
                Task::perform(
                    system::background(platform::enable_input_method),
                    Message::ImEnabled,
                )
            }
            Message::ImEnabled(result) => {
                self.im.enabling = false;
                self.im.notice = Some(match result {
                    Ok((bn, en)) => Notice::new(NoticeKind::Ok, Text::Pair(bn, en)),
                    Err(e) => {
                        log::error!("could not enable the input method: {e}");
                        Notice::error(s::IM_ENABLE_FAILED, e)
                    }
                });
                self.refresh_im()
            }
            Message::ImOpenSettings => Task::perform(
                system::background(platform::open_system_keyboard_settings),
                Message::ImSettingsOpened,
            ),
            Message::ImSettingsOpened(result) => {
                if let Err(e) = result {
                    log::warn!("could not open the keyboard settings: {e}");
                    self.im.notice = Some(Notice::error(s::OPEN_FAILED, e));
                }
                Task::none()
            }

            Message::PrintCheatSheet => {
                let (bn, en) = platform::how_to_switch();
                let lang = self.config.ui.language;
                let page = cheatsheet::html(
                    lang,
                    &self.cheat,
                    if lang == UiLanguage::Bangla { bn } else { en },
                );
                Task::perform(
                    system::background(move || print_cheat_sheet(&page)),
                    Message::CheatSheetOpened,
                )
            }
            Message::CheatSheetOpened(result) => {
                self.help_notice = Some(match result {
                    Ok(()) => Notice::new(
                        NoticeKind::Ok,
                        Text::of(if cfg!(target_os = "macos") {
                            s::HELP_PRINT_OPENED_MAC
                        } else {
                            s::HELP_PRINT_OPENED
                        }),
                    ),
                    Err(e) => Notice::error(s::HELP_PRINT_FAILED, e),
                });
                Task::none()
            }
            Message::OpenLogs => Task::perform(
                system::background(|| {
                    let dir = paths::log_dir().ok_or("no data directory")?;
                    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
                    system::open_path(&dir)
                }),
                Message::Opened,
            ),
            Message::OpenWebsite => Task::perform(
                system::background(|| system::open(avro_shared::HOMEPAGE)),
                Message::Opened,
            ),
            Message::Opened(result) => {
                if let Err(e) = result {
                    log::warn!("could not open: {e}");
                    self.help_notice = Some(Notice::error(s::OPEN_FAILED, e));
                }
                Task::none()
            }
            Message::ShowWelcome => {
                self.welcome = Some(Welcome {
                    step: 0,
                    from_help: true,
                });
                Task::none()
            }

            Message::WelcomeBack => {
                if let Some(w) = &mut self.welcome {
                    w.step = w.step.saturating_sub(1);
                }
                Task::none()
            }
            Message::WelcomeNext => {
                let Some(w) = &mut self.welcome else {
                    return Task::none();
                };
                w.step = (w.step + 1).min(Welcome::STEPS - 1);
                if w.step == 3 {
                    return self.refresh_im();
                }
                Task::none()
            }
            Message::WelcomeFinish => self.finish_welcome(),
            Message::WelcomeFill => {
                self.practice.set_input(WELCOME_SENTENCE.to_string());
                Task::none()
            }
        }
    }

    fn add_word(&mut self) -> Task<Message> {
        if !self.words.loaded {
            return Task::none();
        }
        let opts = parser_options(&self.config.typing);
        let from = self.words.from.trim();
        let to = self.words.to.trim();
        if from.is_empty() || to.is_empty() {
            self.words.notice = Some(Notice::new(NoticeKind::Error, Text::of(s::WORDS_NEED_BOTH)));
            return Task::none();
        }
        if from.contains(char::is_whitespace) {
            self.words.notice = Some(Notice::new(NoticeKind::Error, Text::of(s::WORDS_ONE_WORD)));
            return Task::none();
        }
        // Store the spellings the way the engine looks them up.
        let key = phonetic::correct_case(from, opts);
        let value = phonetic::correct_case(to, opts);
        let notice = match self.words.entries.iter_mut().find(|(k, _)| *k == key) {
            Some(entry) => {
                entry.1 = value;
                s::WORDS_UPDATED
            }
            None => {
                self.words.entries.push((key.clone(), value));
                self.words.entries.sort_by_key(|(k, _)| k.to_lowercase());
                s::WORDS_ADDED
            }
        };
        self.words.notice = Some(Notice::new(NoticeKind::Ok, Text::with(notice, key)));
        self.words.undo = None;
        self.words.from.clear();
        self.words.to.clear();
        self.typing_changed();
        self.save_words()
    }

    fn view(&self) -> Element<'_, Message> {
        if !FIRST_VIEW_LOGGED.swap(true, Ordering::Relaxed)
            && let Some(start) = STARTED.get()
        {
            log::info!(
                "settings window: first view built {} ms after start",
                start.elapsed().as_millis()
            );
        }
        let ui = self.ui();
        let content = match &self.welcome {
            Some(w) => welcome::view(self, *w, ui),
            None => self.main_view(ui),
        };
        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(style::page(ui.c))
            .into()
    }

    fn main_view(&self, ui: Ui) -> Element<'_, Message> {
        // With big text on a small screen the full sidebar would leave too
        // little room for the page; it then shows each icon above a short
        // label instead.
        iced::widget::responsive(move |size| {
            let compact = size.width - ui.sidebar_width() < ui.min_content_width();
            let page: Element<'_, Message> = match self.page {
                Page::Home => home::view(self, ui),
                Page::Practice => practice::view(self, ui),
                Page::Typing => typing::view(self, ui),
                Page::Words => words::view(self, ui),
                Page::Look => look::view(self, ui),
                Page::Help => help::view(self, ui),
                Page::Convert => convert::view(self, ui),
                Page::Rules => help::rules(self, ui),
            };
            let mut body = column![].spacing(ui.gap(16.0));
            if let Some(parent) = self.page.parent() {
                body = body.push(widgets::back(ui, Message::Nav(parent)));
            }
            if let Some(e) = &self.save_error {
                body = body.push(Notice::error(s::SAVE_FAILED, e.clone()).view(ui));
            }
            body = body.push(page);
            let content = widgets::scroll(
                ui,
                container(container(body).max_width(ui.content_max_width()))
                    .padding(ui.gap(if compact { 20.0 } else { 28.0 }))
                    .center_x(Length::Fill),
            );
            row![self.sidebar(ui, compact), content].into()
        })
        .into()
    }

    fn logo(&self, size: f32) -> Element<'_, Message> {
        image(self.logo.clone()).width(size).height(size).into()
    }

    fn sidebar(&self, ui: Ui, compact: bool) -> Element<'_, Message> {
        // The narrow sidebar needs all its height for the pages.
        let header = (!compact).then(|| {
            row![
                self.logo(ui.gap(38.0)),
                widgets::bold(ui.t(s::APP_NAME), ui.small() * 1.05).color(ui.c.on_sidebar)
            ]
            .spacing(ui.gap(10.0))
            .align_y(Alignment::Center)
        });
        let current = self.page.parent().unwrap_or(self.page);
        let mut nav = column![].spacing(ui.gap(3.0));
        for page in Page::ALL {
            let selected = page == current;
            let fg = if selected {
                ui.c.on_sidebar_selected
            } else {
                ui.c.on_sidebar
            };
            let icon = icons::line(page.glyph(), fg, ui.icon());
            // The selected entry is filled and bold: shown by shape and
            // weight, not by colour alone.
            let label = |size| {
                if selected {
                    widgets::bold(ui.t(page.title()), size).color(fg)
                } else {
                    widgets::txt(ui.t(page.title()), size).color(fg)
                }
            };
            let content: Element<'_, Message> = if compact {
                column![icon, label(ui.small()).align_x(Alignment::Center)]
                    .spacing(ui.gap(3.0))
                    .align_x(Alignment::Center)
                    .width(Length::Fill)
                    .into()
            } else {
                row![icon, label(ui.body())]
                    .spacing(ui.gap(12.0))
                    .align_y(Alignment::Center)
                    .into()
            };
            nav = nav.push(
                button(content)
                    .width(Length::Fill)
                    .padding(if compact {
                        Padding::from([ui.gap(6.0), 0.0])
                    } else {
                        Padding::from([ui.gap(9.0), ui.gap(12.0)])
                    })
                    .style(style::nav_button(ui.c, selected))
                    .on_press(Message::Nav(page)),
            );
        }
        let other_language = match self.config.ui.language {
            UiLanguage::Bangla => UiLanguage::English,
            UiLanguage::English => UiLanguage::Bangla,
        };
        let language = button(
            widgets::txt(
                ui.t(s::SWITCH_TO_OTHER_LANGUAGE),
                if compact { ui.small() } else { ui.body() },
            )
            .width(Length::Fill)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([ui.gap(8.0), ui.gap(4.0)])
        .style(style::secondary_button(ui.c))
        .on_press(Message::SetLanguage(other_language));
        let pad = ui.gap(if compact { 8.0 } else { 14.0 });
        let top = column![header, nav].spacing(ui.gap(20.0)).padding(pad);
        let edge = container(space())
            .width(ui.c.hairline())
            .height(Length::Fill)
            .style(style::fill(ui.c.line));
        row![
            container(column![
                widgets::scroll_with(ui, top, if compact { 6 } else { 12 }),
                container(language).padding(pad)
            ])
            .width(if compact {
                ui.compact_sidebar_width()
            } else {
                ui.sidebar_width()
            })
            .height(Length::Fill)
            .style(style::fill(ui.c.sidebar)),
            edge
        ]
        .into()
    }
}

/// Suggestions the engine offers for "ami" (text size preview).
fn preview_candidates(typing: &EngineSettings) -> Vec<String> {
    let mut settings = typing.clone();
    settings.layout = avro_core::PHONETIC_LAYOUT_ID.to_string();
    settings.suggestions = true;
    settings.output_bijoy = false;
    let mut engine = Engine::new(settings);
    for c in "ami".chars() {
        if let Some((code, shift)) = key_for_us_char(c) {
            engine.process_key(&KeyInput::new(
                code,
                Modifiers {
                    shift,
                    ..Default::default()
                },
            ));
        }
    }
    let mut items: Vec<String> = engine.candidates().to_vec();
    items.truncate(4);
    if items.is_empty() {
        items.push("আমি".into());
    }
    items
}

/// Empty the remembered-choices file.
fn clear_remembered_choices() -> Result<(), String> {
    avro_shared::userdata::clear_choices().map_err(|e| e.to_string())
}

fn print_cheat_sheet(html: &str) -> Result<(), String> {
    let path = std::env::temp_dir().join("avro-keyboard-revived-cheat-sheet.html");
    std::fs::write(&path, html).map_err(|e| format!("{}: {e}", path.display()))?;
    system::open_path(&path)
}

/// Download and install `release` on a background thread, streaming
/// progress (throttled to whole percents) and the result.
fn install_update(release: Release) -> impl iced::futures::Stream<Item = InstallEvent> {
    let (tx, rx) = iced::futures::channel::mpsc::unbounded();
    let spawned = std::thread::Builder::new()
        .name("avro-update-install".into())
        .spawn({
            let tx = tx.clone();
            move || {
                let last = std::cell::Cell::new(-1i32);
                let progress = |p: f32| {
                    let percent = (p.clamp(0.0, 1.0) * 100.0) as i32;
                    if percent != last.get() {
                        last.set(percent);
                        let _ = tx.unbounded_send(InstallEvent::Progress(p));
                    }
                };
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    updater::install(&release, &progress)
                }))
                .unwrap_or_else(|_| Err("internal error (the installer crashed)".into()));
                let _ = tx.unbounded_send(InstallEvent::Finished(result));
            }
        });
    if let Err(e) = spawned {
        let _ = tx.unbounded_send(InstallEvent::Finished(Err(format!(
            "could not start the installer: {e}"
        ))));
    }
    rx
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn practice_converts_word_by_word_like_the_engine() {
        let mut p = Practice::new();
        p.set_engine(
            &EngineSettings::default(),
            Arc::new(AutoCorrect::builtin()),
            ChoiceMemory::default(),
        );
        for sentence in [
            "ami tOmake bhalObasi",
            "kemon achen?",
            "  bangladesh  amar desh. ",
            "dhaka",
        ] {
            p.set_input(sentence.to_string());
            let mut whole = Engine::default();
            assert_eq!(p.output, whole.type_text(sentence), "{sentence}");
        }
        p.set_input("ami banglay likhte pari".into());
        assert_eq!(p.output, "আমি বাংলা\u{9DF} লিখতে পারি");
    }

    #[test]
    fn lessons_are_checked_with_the_word_by_word_converter() {
        for (i, lesson) in lessons::LESSONS.iter().enumerate() {
            let mut l = Lessons::new();
            l.go(i);
            l.set_input(lesson.typed.to_string());
            if lesson.pick {
                // The first suggestion is wrong; clicking the right word in
                // the list fixes it.
                assert!(!lessons::is_correct(lesson, &l.output));
                assert!(l.choices.iter().any(|w| w == lesson.bangla));
                l.pick(lesson.bangla.to_string());
            }
            assert!(
                lessons::is_correct(lesson, &l.output),
                "{} gave {}",
                lesson.typed,
                l.output
            );
            // Typing with Avro already switched on puts Bangla in the box.
            l.set_input(lesson.bangla.to_string());
            assert!(lessons::is_correct(lesson, &l.output), "{}", lesson.bangla);
        }
        let mut l = Lessons::new();
        l.go(4);
        l.set_input("bhalo".into());
        assert!(!lessons::is_correct(&lessons::LESSONS[4], &l.output));
        // Picking replaces only the word being typed.
        let mut l = Lessons::new();
        l.go(3);
        l.set_input("ami tomake".into());
        l.pick("তোমাকে".into());
        assert_eq!(l.output, "আমি তোমাকে");
        // Moving on clears the box; the index stays in range.
        l.go(99);
        assert_eq!(l.index, lessons::LESSONS.len() - 1);
        assert!(l.input.is_empty() && l.output.is_empty());
    }

    #[test]
    fn pages_are_six_with_home_first_and_help_last() {
        assert_eq!(Page::ALL.len(), 6);
        assert_eq!(Page::ALL[0], Page::Home);
        assert_eq!(Page::ALL[5], Page::Help);
        let mut app = App::new(Config::default());
        assert_eq!(app.page, Page::Home);
        let _ = app.update(Message::WelcomeFinish);
        assert!(app.welcome.is_none());
        assert_eq!(app.page, Page::Home);
    }

    #[test]
    fn restoring_typing_defaults_asks_first() {
        let mut config = Config::default();
        config.ui.setup_done = true;
        config.typing.suggestions = false;
        let mut app = App::new(config);
        app.page = Page::Typing;
        let _ = app.update(Message::RestoreAsk);
        assert!(app.confirm_restore);
        assert!(!app.config.typing.suggestions, "nothing changes yet");
        let _ = app.update(Message::RestoreCancel);
        assert!(!app.confirm_restore && !app.config.typing.suggestions);
        let _ = app.update(Message::RestoreAsk);
        let _ = app.update(Message::Nav(Page::Look));
        assert!(
            !app.confirm_restore,
            "leaving the page cancels the question"
        );
    }

    #[test]
    fn practice_ignores_bijoy_output() {
        let settings = EngineSettings {
            output_bijoy: true,
            ..Default::default()
        };
        let mut p = Practice::new();
        p.set_engine(
            &settings,
            Arc::new(AutoCorrect::builtin()),
            ChoiceMemory::default(),
        );
        p.set_input("ami".into());
        assert_eq!(p.output, "আমি");
    }

    #[test]
    fn flags_round_trip() {
        let mut c = Config::default();
        for flag in [
            Flag::Suggestions,
            Flag::Bijoy,
            Flag::OldStyleTyping,
            Flag::HighContrast,
            Flag::TopBar,
            Flag::StartWithWindows,
            Flag::AutoUpdate,
        ] {
            let before = flag.get(&c);
            flag.set(&mut c, !before);
            assert_eq!(flag.get(&c), !before);
        }
        assert!(c.typing.output_bijoy && c.ui.high_contrast && !c.updates.automatic);
        assert!(!c.ui.show_top_bar && !c.ui.start_with_windows);
    }

    #[test]
    fn the_window_fits_common_screens() {
        assert!(fits(Size::new(1366.0, 768.0)));
        assert!(fits(Size::new(1920.0, 1080.0)));
        // Maximised: 1366 × 768 at 125 %, and very old screens.
        assert!(!fits(Size::new(1093.0, 614.0)));
        assert!(!fits(Size::new(800.0, 600.0)));
    }

    #[test]
    fn welcome_shows_until_setup_is_done() {
        let app = App::new(Config::default());
        assert!(app.welcome.is_some());
        let mut config = Config::default();
        config.ui.setup_done = true;
        assert!(App::new(config).welcome.is_none());
    }

    #[test]
    fn adding_words_normalises_and_validates() {
        let mut app = App::new(Config::default());
        app.words.loaded = true;
        app.words.from = "two words".into();
        app.words.to = "x".into();
        let _ = app.add_word();
        assert!(app.words.entries.is_empty());
        assert_eq!(
            app.words.notice.as_ref().map(|n| n.kind),
            Some(NoticeKind::Error)
        );

        // Capitals that mean nothing special are lowered ("B"), meaningful
        // ones are kept ("D" is ড), exactly like the engine's lookup.
        app.words.from = "BdD".into();
        app.words.to = "Bangladesh".into();
        let _ = app.add_word();
        assert_eq!(
            app.words.entries,
            vec![("bdD".to_string(), "bangladesh".to_string())]
        );
        // The practice box uses the new word right away.
        app.practice.set_input("BdD".into());
        assert_eq!(app.practice.output, "বাংলাদেশ");

        app.words.from = "bdD".into();
        app.words.to = "Dhaka".into();
        let _ = app.add_word();
        assert_eq!(
            app.words.entries,
            vec![("bdD".to_string(), "Dhaka".to_string())]
        );
    }

    #[test]
    fn preview_has_suggestions() {
        let items = preview_candidates(&EngineSettings::default());
        assert_eq!(items.first().map(String::as_str), Some("আমি"));
    }
}
