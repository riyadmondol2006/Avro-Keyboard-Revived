//! Every sentence shown by the settings window, in Bangla and English.
//!
//! Keep the words simple and friendly: many of our users are older people
//! who are new to computers. Say what happened and what to do next.
//! `{0}`, `{1}` are placeholders filled in by [`T::fill`].

use avro_shared::UiLanguage;

/// One piece of text in both languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct T {
    pub bn: &'static str,
    pub en: &'static str,
}

/// Shorthand constructor: `t("বাংলা", "English")`.
pub const fn t(bn: &'static str, en: &'static str) -> T {
    T { bn, en }
}

impl T {
    pub fn get(self, lang: UiLanguage) -> &'static str {
        match lang {
            UiLanguage::Bangla => self.bn,
            UiLanguage::English => self.en,
        }
    }

    /// The text with `{0}`, `{1}`, ... replaced by `args`.
    pub fn fill(self, lang: UiLanguage, args: &[&str]) -> String {
        let mut s = self.get(lang).to_string();
        for (i, a) in args.iter().enumerate() {
            s = s.replace(&format!("{{{i}}}"), a);
        }
        s
    }
}

/// Write a number with Bangla digits when the interface is in Bangla.
pub fn num(lang: UiLanguage, n: impl std::fmt::Display) -> String {
    let s = n.to_string();
    match lang {
        UiLanguage::English => s,
        UiLanguage::Bangla => s
            .chars()
            .map(|c| match c.to_digit(10) {
                Some(d) => char::from_u32(0x09E6 + d).unwrap_or(c),
                None => c,
            })
            .collect(),
    }
}

// ---------------------------------------------------------------- general

pub const APP_NAME: T = t("অভ্র কিবোর্ড রিভাইভড", "Avro Keyboard Revived");
pub const BACK: T = t("ফিরে যান", "Back");
pub const SAVE_FAILED: T = t(
    "আপনার সেটিংস সংরক্ষণ করা যায়নি। ডিস্কে জায়গা আছে কিনা দেখে আবার চেষ্টা করুন।",
    "Your settings could not be saved. Please check that the disk is not full, then try again.",
);
pub const DETAILS: T = t("বিস্তারিত: {0}", "Details: {0}");
pub const OPEN_FAILED: T = t(
    "এটি খোলা গেল না। একটু পরে আবার চেষ্টা করুন।",
    "It could not be opened. Please try again in a moment.",
);

// ---------------------------------------------------------------- navigation

pub const NAV_HOME: T = t("প্রথম পাতা", "Home");
pub const NAV_PRACTICE: T = t("লিখে শিখুন", "Learn to type");
pub const NAV_TYPING: T = t("লেখার ধরন", "Typing style");
pub const NAV_WORDS: T = t("আমার শব্দ", "My words");
pub const NAV_LOOK: T = t("দেখতে কেমন", "Look");
pub const NAV_HELP: T = t("সাহায্য", "Help");
/// The button that switches the interface to the *other* language is always
/// written in that language, so people who cannot read the current one can
/// still find it.
pub const SWITCH_TO_OTHER_LANGUAGE: T = t("English", "বাংলা");

// ---------------------------------------------------------------- practice

pub const PRACTICE_INPUT_LABEL: T = t("এখানে ইংরেজি অক্ষরে লিখুন", "Type with English letters here");
pub const PRACTICE_PLACEHOLDER: T = t("যেমন: ami banglay likhi", "For example: ami banglay likhi");
pub const PRACTICE_OUTPUT_EMPTY: T = t("বাংলা লেখা এখানে দেখা যাবে।", "The Bangla appears here.");
pub const PRACTICE_EXAMPLES: T = t("অথবা একটি নমুনা দেখুন", "Or try an example");
pub const PRACTICE_COPY: T = t("কপি করুন", "Copy");
pub const PRACTICE_COPIED: T = t(
    "কপি হয়েছে! এখন যেকোনো জায়গায় পেস্ট করতে পারেন (Ctrl + V)।",
    "Copied! You can now paste it anywhere (Ctrl + V).",
);
pub const PRACTICE_COPIED_MAC: T = t(
    "কপি হয়েছে! এখন যেকোনো জায়গায় পেস্ট করতে পারেন (Command + V)।",
    "Copied! You can now paste it anywhere (Command + V).",
);
pub const PRACTICE_CLEAR: T = t("মুছে ফেলুন", "Clear");
pub const PRACTICE_SEE_RULES: T = t("কোন অক্ষরে কী হয় দেখুন", "See what each letter gives");
pub const PRACTICE_BIJOY_NOTE: T = t(
    "পুরোনো বিজয় (ANSI) লেখা চালু আছে, তাই আপনার কাজের ফাইলে SutonnyMJ ধরনের ফন্ট লাগবে। এখানে লেখাটি সাধারণ বাংলায় (ইউনিকোড) দেখানো হচ্ছে।",
    "Old Bijoy (ANSI) output is on, so your documents need a SutonnyMJ-type font. Here the text is shown as normal (Unicode) Bangla.",
);
pub const PRACTICE_FIXED_NOTE: T = t(
    "আপনি এখন «{0}» কিবোর্ড ব্যবহার করছেন: প্রতিটি চাবি একটি নির্দিষ্ট বাংলা অক্ষর লেখে।",
    "You are using the {0} keyboard: each key types one fixed Bangla letter.",
);

// ---------------------------------------------------------------- typing style

pub const PHONETIC_NAME: T = t("অভ্র ফোনেটিক (সবচেয়ে সহজ)", "Avro Phonetic (the easiest)");
pub const PHONETIC_EXPLAIN: T = t(
    "ইংরেজি অক্ষরে উচ্চারণ লিখুন, বাংলা হয়ে যাবে: ami লিখলে আমি।",
    "Type the sound in English letters and it becomes Bangla: ami gives আমি.",
);
pub const FIXED_SHOW: T = t("অন্য কিবোর্ড", "Other keyboards");
pub const FIXED_SHOW_DESC: T = t(
    "প্রভাত, জাতীয়, মুনীর অপটিমা… আগে থেকে জানা থাকলে।",
    "Probhat, National, Munir Optima… if you already know one.",
);
pub const FIXED_FOR_AVRO_EASY: T = t("অভ্রর নিজের সহজ কিবোর্ড", "Avro's own simple keyboard");
pub const FIXED_FOR_BORNONA: T = t(
    "নব্বইয়ের দশকের বর্ণনা কিবোর্ড",
    "The Bornona keyboard of the 1990s",
);
pub const FIXED_FOR_MUNIR: T = t(
    "পুরোনো মুনীর অপটিমা টাইপরাইটারের মতো",
    "Like the old Munir Optima typewriter",
);
pub const FIXED_FOR_NATIONAL: T = t(
    "বাংলাদেশের সরকারি মান কিবোর্ড",
    "The official standard keyboard of Bangladesh",
);
pub const FIXED_FOR_PROBHAT: T = t("জনপ্রিয়, লিনাক্সেও পাওয়া যায়", "Popular, also found on Linux");
pub const BIJOY_CONFIRM: T = t(
    "SutonnyMJ-এর মতো ফন্ট না থাকলে আপনার লেখা কেউ পড়তে পারবে না। চালু করবেন?",
    "Without a font such as SutonnyMJ nobody can read what you type. Turn it on?",
);
pub const BIJOY_YES: T = t("হ্যাঁ, চালু করুন", "Yes, turn it on");
pub const BIJOY_NO: T = t("না, থাক", "No, leave it off");
pub const PHONETIC_HELPERS: T = t("লেখার সময়", "While you type");
pub const ADVANCED_SHOW: T = t("আরও সেটিংস দেখান", "Show more settings");
pub const ADVANCED_PHONETIC: T = t("অভ্র ফোনেটিক", "Avro Phonetic");
pub const FIXED_RULES_HEADING: T = t(
    "প্রভাত, জাতীয় ইত্যাদি কিবোর্ড",
    "Probhat, National and similar keyboards",
);
pub const RESTORE_TYPING: T = t("লেখার সব সেটিংস শুরুর মতো করুন", "Put all typing settings back");
pub const RESTORED_TYPING: T = t(
    "লেখার সেটিংস আবার শুরুর মতো করা হয়েছে।",
    "The typing settings are back to how they were at first.",
);

pub const OPT_SUGGESTIONS: T = t("শব্দের তালিকা দেখান", "Show a list of words");
pub const OPT_SUGGESTIONS_DESC: T = t(
    "সেখান থেকে ঠিক শব্দটি বেছে নিতে পারবেন।",
    "So you can pick the right one.",
);
pub const OPT_AUTOCORRECT: T = t(
    "চেনা ভুল বানান নিজে থেকে ঠিক করুন",
    "Fix common spelling mistakes",
);
pub const OPT_AUTOCORRECT_DESC: T = t(
    "যেমন dhaka লিখলে ধাকা নয়, ঢাকা।",
    "For example, dhaka gives ঢাকা, not ধাকা.",
);
pub const OPT_REMEMBER: T = t("আমার বেছে নেওয়া শব্দ মনে রাখুন", "Remember the words I pick");
pub const OPT_REMEMBER_DESC: T = t("পরের বার সেটিই আগে দেখাবে।", "They come first the next time.");
pub const OPT_DICTIONARY_FIRST: T = t(
    "অভিধানের শব্দ আগে বেছে রাখুন",
    "Choose the dictionary word first",
);
pub const OPT_DICTIONARY_FIRST_DESC: T = t(
    "যেমন bhalobashi লিখলে ভালবাশি নয়, ভালবাসি।",
    "For example, bhalobashi gives ভালবাসি, not ভালবাশি.",
);
pub const OPT_TAB_NEXT: T = t(
    "Tab চাবি দিয়ে তালিকার পরের শব্দে যান",
    "Tab moves to the next word in the list",
);
pub const OPT_PIPE_DOT: T = t(
    "Shift + \\ দিয়ে ইংরেজি ফুলস্টপ (.) লিখুন",
    "Shift + \\ types an English full stop (.)",
);
pub const OPT_PIPE_DOT_DESC: T = t(
    "শুধু . চাপলে আগের মতোই দাঁড়ি (।)।",
    "A plain . still gives the Bangla full stop (।).",
);
pub const OPT_JO_NUKTA: T = t("বড় হাতের J দিয়ে জ় লিখুন", "Capital J types জ়");
pub const OPT_COLON: T = t(
    "কোলন (:) দিয়ে বিসর্গ (ঃ) লিখুন",
    "The colon (:) types bisarga (ঃ)",
);
pub const OPT_COLON_DESC: T = t("বন্ধ থাকলে :` লিখলে ঃ হবে।", "When off, :` gives ঃ.");
pub const OPT_ENGLISH_WORD: T = t(
    "তালিকার শেষে ইংরেজি শব্দটিও রাখুন",
    "Keep the English word at the end of the list",
);
pub const OPT_BIJOY: T = t("পুরোনো বিজয় (ANSI)", "Old Bijoy (ANSI)");
pub const OPT_BIJOY_TITLE: T = t("বিজয় ফন্টের জন্য লিখুন", "Type for Bijoy fonts");
pub const OPT_BIJOY_DESC: T = t(
    "শুধু SutonnyMJ-এর মতো ফন্টে পড়া যায়। নিশ্চিত না হলে বন্ধ রাখুন।",
    "Only readable in fonts such as SutonnyMJ. Keep it off if you are not sure.",
);
pub const OUTPUT_KEY: T = t("বিজয় / ইউনিকোড বদলানোর চাবি", "Key to switch Bijoy / Unicode");
pub const OUTPUT_KEY_DESC: T = t("বাংলা লেখার সময় কাজ করে।", "Works while you type Bangla.");
pub const OPT_VOWEL_FORMING: T = t(
    "কার থেকে নিজে থেকে পুরো স্বরবর্ণ বানান",
    "Make full vowels automatically",
);
pub const OPT_VOWEL_FORMING_DESC: T = t(
    "যেমন শব্দের শুরুতে আ-কার চাপলে আ।",
    "For example, া at the start of a word gives আ.",
);
pub const OPT_OLD_REPH: T = t("পুরোনো নিয়মে রেফ", "Old-style reph");
pub const OPT_OLD_REPH_DESC: T = t(
    "ব্যঞ্জনবর্ণের পরে রেফ চাপবেন, আগে নয়।",
    "Type reph after the consonant, not before it.",
);
pub const OPT_CHANDRA: T = t("চন্দ্রবিন্দুর জায়গা ঠিক করুন", "Fix the chandrabindu position");
pub const OPT_OLD_STYLE: T = t(
    "কার আগে লিখুন, বিজয়ের মতো",
    "Type vowel signs first, as in Bijoy",
);
pub const OPT_OLD_STYLE_DESC: T = t(
    "যেমন কি লিখতে আগে ই-কার, পরে ক।",
    "For example, for কি type ি first, then ক.",
);

// ---------------------------------------------------------------- my words

pub const WORDS_INTRO: T = t(
    "যে শব্দ প্রায়ই লেখেন, তার জন্য ছোট রূপ যোগ করুন। যেমন bd লিখলে বাংলাদেশ।",
    "Add short forms for words you often type. For example, bd for বাংলাদেশ.",
);
pub const WORDS_ADD_HEADING: T = t("নতুন শব্দ যোগ করুন", "Add a word");
pub const WORDS_FROM_LABEL: T = t("আমি যা লিখব", "When I type");
pub const WORDS_FROM_PLACEHOLDER: T = t("যেমন: bd", "For example: bd");
pub const WORDS_TO_LABEL: T = t("তা হয়ে যাবে", "Change it to");
pub const WORDS_TO_PLACEHOLDER: T = t("যেমন: bangladesh", "For example: bangladesh");
pub const WORDS_TO_HINT: T = t(
    "দুটি ঘরেই ইংরেজি অক্ষরে লিখুন।",
    "Use English letters in both boxes.",
);
pub const WORDS_PREVIEW: T = t("বাংলায় হবে:", "In Bangla:");
pub const WORDS_ADD: T = t("যোগ করুন", "Add");
pub const WORDS_NEED_BOTH: T = t("দুটি ঘরই পূরণ করুন।", "Please fill in both boxes.");
pub const WORDS_ONE_WORD: T = t(
    "«আমি যা লিখব» ঘরে ফাঁকা জায়গা ছাড়া একটিই শব্দ লিখুন।",
    "Please type a single word, without spaces, in the “When I type” box.",
);
pub const WORDS_ADDED: T = t("«{0}» যোগ করা হয়েছে।", "Added “{0}”.");
pub const WORDS_UPDATED: T = t("«{0}» বদলানো হয়েছে।", "Updated “{0}”.");
pub const WORDS_REMOVED: T = t("«{0}» মুছে ফেলা হয়েছে।", "Removed “{0}”.");
pub const WORDS_UNDO: T = t("ফিরিয়ে আনুন", "Undo");
pub const WORDS_LIST_HEADING: T = t("আমার তালিকা ({0}টি)", "My list ({0})");
pub const WORDS_SEARCH: T = t("তালিকায় খুঁজুন", "Search the list");
pub const WORDS_EMPTY: T = t(
    "এখনো কোনো শব্দ যোগ করা হয়নি।",
    "You have not added any words yet.",
);
pub const WORDS_NO_MATCH: T = t("এই খোঁজার সাথে কিছু মেলেনি।", "Nothing matches your search.");
pub const WORDS_REMOVE: T = t("মুছুন", "Remove");
pub const WORDS_SAVE_FAILED: T = t(
    "আপনার শব্দের তালিকা সংরক্ষণ করা যায়নি। আবার চেষ্টা করুন।",
    "Your word list could not be saved. Please try again.",
);
pub const FORGET_HEADING: T = t("বেছে নেওয়া শব্দ ভুলে যান", "Forget the words I picked");
pub const FORGET_DESC: T = t(
    "তালিকা থেকে বেছে নেওয়া {0}টি শব্দ মনে রাখা আছে।",
    "{0} words picked from the list are remembered.",
);
pub const FORGET_BUTTON: T = t("ভুলে যান", "Forget");
pub const FORGET_CONFIRM: T = t(
    "এটি আর ফেরানো যাবে না। ভুলে যাবেন?",
    "This cannot be undone. Forget them?",
);
pub const FORGET_YES: T = t("হ্যাঁ, ভুলে যান", "Yes, forget them");
pub const FORGET_NO: T = t("না, থাক", "No, keep them");
pub const FORGET_DONE: T = t(
    "মনে রাখা শব্দগুলো মুছে ফেলা হয়েছে।",
    "The remembered words have been cleared.",
);
pub const FORGET_FAILED: T = t(
    "মনে রাখা শব্দগুলো মোছা গেল না। আবার চেষ্টা করুন।",
    "The remembered words could not be cleared. Please try again.",
);

// ---------------------------------------------------------------- look

pub const LOOK_LANGUAGE: T = t("এই জানালার ভাষা", "Language of this window");
pub const LOOK_TEXT_SIZE: T = t("লেখার আকার", "Text size");
pub const LOOK_BAR: T = t("ভাসমান বার", "Floating bar");
pub const LOOK_SCREEN: T = t("পর্দা", "Screen");
pub const SIZE_NORMAL: T = t("সাধারণ", "Normal");
pub const SIZE_LARGE: T = t("বড়", "Large");
pub const SIZE_EXTRA_LARGE: T = t("আরও বড়", "Extra large");
pub const SIZE_HUGE: T = t("সবচেয়ে বড়", "Huge");
pub const PREVIEW_HEADING: T = t(
    "লেখার সময় শব্দের তালিকা এমন দেখাবে",
    "The word list while you type",
);
pub const OPT_HIGH_CONTRAST: T = t("কালো পটে সাদা লেখা", "White text on black");
pub const OPT_HIGH_CONTRAST_DESC: T = t(
    "চোখে কম দেখলে পড়তে সুবিধা হয়।",
    "Easier to read if your eyesight is weak.",
);
pub const OPT_BANNER: T = t(
    "ভাষা বদলালে বড় করে দেখান",
    "Show a big sign when the language changes",
);
pub const OPT_BANNER_DESC: T = t(
    "একটু সময়ের জন্য «বাংলা» বা «English» লেখা আসে।",
    "“বাংলা” or “English” appears for a moment.",
);
pub const OPT_TOP_BAR: T = t("বারটি পর্দায় দেখান", "Show the bar on the screen");
pub const OPT_TOP_BAR_DESC: T = t(
    "এক ক্লিকে বাংলা আর ইংরেজি বদলায়। টেনে সরানো যায়।",
    "One click switches between Bangla and English. Drag it anywhere.",
);
pub const OPT_START_WITH_WINDOWS: T = t("কম্পিউটার চালু হলেই শুরু করুন", "Start with the computer");
pub const OPT_START_WITH_WINDOWS_DESC: T = t(
    "বার আর বাংলা / ইংরেজি বদলানোর চাবি সবসময় তৈরি থাকে।",
    "The bar and the switch key are always ready.",
);
pub const OPT_TYPED_LETTERS: T = t(
    "তালিকার ওপরে আমার লেখা অক্ষর দেখান",
    "Show the letters I typed above the list",
);

// ---------------------------------------------------------------- updates

pub const OPT_AUTO_UPDATE: T = t("নিজে থেকে আপডেট করুন", "Update automatically");
pub const OPT_AUTO_UPDATE_DESC: T = t(
    "নতুন সংস্করণ নিজে থেকে বসে। প্রতিটি যাচাই করা হয়।",
    "New versions install by themselves. Every one is checked.",
);
pub const UPDATES_CHECK: T = t("এখনই খুঁজে দেখুন", "Check now");
pub const UPDATES_CHECKING: T = t("খোঁজা হচ্ছে…", "Looking…");
pub const UPDATES_UP_TO_DATE: T = t("এটিই সবচেয়ে নতুন সংস্করণ।", "This is the newest version.");
pub const UPDATES_AVAILABLE: T = t("নতুন সংস্করণ {0} এসেছে", "Version {0} is available");
pub const UPDATES_INSTALL: T = t("এখনই আপডেট করুন", "Update now");
pub const UPDATES_DOWNLOADING: T = t("আপডেট নামানো হচ্ছে… {0}%", "Downloading the update… {0}%");
pub const UPDATES_DONE: T = t(
    "আপডেট শেষ হয়েছে। এই জানালাটি বন্ধ করে আবার খুলুন।",
    "The update is installed. Close this window and open it again.",
);
pub const UPDATES_INSTALLER_STARTED: T = t(
    "আপডেট বসানোর প্রোগ্রাম চালু হয়েছে। এই জানালাটি এখন বন্ধ হবে।",
    "The update installer has started. This window will now close.",
);
pub const UPDATES_NEEDS_USER: T = t(
    "প্রায় শেষ। বাকিটা আপনাকে করতে হবে: {0}",
    "Almost done. One last step for you: {0}",
);
pub const UPDATES_CHECK_FAILED: T = t(
    "নতুন সংস্করণ খোঁজা গেল না। ইন্টারনেট সংযোগ আছে কিনা দেখে আবার চেষ্টা করুন।",
    "Could not look for a new version. Please check your internet connection and try again.",
);
pub const UPDATES_INSTALL_FAILED: T = t(
    "আপডেট বসানো গেল না। কিছুক্ষণ পরে আবার চেষ্টা করুন। আপনার এখনকার অভ্র আগের মতোই কাজ করবে।",
    "The update could not be installed. Please try again later. Your current Avro keeps working as before.",
);
pub const UPDATES_RELEASE_PAGE: T = t("ওয়েবসাইটে বিস্তারিত দেখুন", "See the details on the website");

// ---------------------------------------------------------------- input method

pub const IM_ENABLE: T = t("বাংলা লেখা চালু করুন", "Turn on Bangla typing");
pub const IM_ENABLING: T = t("চালু করা হচ্ছে…", "Turning it on…");
pub const IM_ENABLE_FAILED: T = t(
    "নিজে থেকে চালু করা গেল না। «কিবোর্ড সেটিংস খুলুন» চাপুন, তারপর সেখানে «Avro Keyboard Revived» যোগ করুন।",
    "It could not be turned on automatically. Press “Open keyboard settings” and add “Avro Keyboard Revived” there.",
);
pub const IM_OPEN_SETTINGS: T = t("কিবোর্ড সেটিংস খুলুন", "Open keyboard settings");
pub const IM_CHECK_AGAIN: T = t("আবার দেখুন", "Check again");
pub const HOW_TO_SWITCH: T = t(
    "বাংলা আর ইংরেজির মধ্যে বদলানো",
    "Switching between Bangla and English",
);

// ---------------------------------------------------------------- help

pub const HELP_CHEAT_SHEET: T = t("কোন অক্ষরে কী হয়", "What each letter gives");
pub const HELP_CHEAT_SHEET_DESC: T = t(
    "অভ্র ফোনেটিকের নিয়ম, প্রিন্টও করা যায়",
    "The Avro Phonetic rules; you can print them",
);
pub const HELP_CHEAT_SHEET_INTRO: T = t(
    "সবুজ ইংরেজি অক্ষর লিখলে তার ওপরের বাংলাটি হয়। ছোট আর বড় হাতের অক্ষর আলাদা।",
    "Type the green English letters to get the Bangla above them. Small and capital letters are different.",
);
pub const HELP_PRINT: T = t("প্রিন্ট করুন", "Print");
pub const HELP_PRINT_OPENED: T = t(
    "নিয়মগুলো আপনার ব্রাউজারে খোলা হয়েছে। সেখান থেকে প্রিন্ট করুন (Ctrl + P)।",
    "The cheat sheet opened in your web browser. Print it from there (Ctrl + P).",
);
pub const HELP_PRINT_OPENED_MAC: T = t(
    "নিয়মগুলো আপনার ব্রাউজারে খোলা হয়েছে। সেখান থেকে প্রিন্ট করুন (Command + P)।",
    "The cheat sheet opened in your web browser. Print it from there (Command + P).",
);
pub const HELP_PRINT_FAILED: T = t(
    "নিয়মগুলো ব্রাউজারে খোলা গেল না। একটু পরে আবার চেষ্টা করুন।",
    "The cheat sheet could not be opened in your web browser. Please try again in a moment.",
);
pub const HELP_MORE: T = t("আরও", "More");
pub const HELP_WELCOME_AGAIN: T = t("শুরুর পরিচিতি আবার দেখুন", "See the welcome guide again");
pub const HELP_WELCOME_AGAIN_DESC: T = t(
    "ভাষা, লেখার আকার আর বাংলা চালু করা, ধাপে ধাপে",
    "Language, text size and turning Bangla on, step by step",
);
pub const HELP_LOGS: T = t("সমস্যার বিবরণ", "Problem reports");
pub const HELP_LOGS_DESC: T = t(
    "যিনি সাহায্য করছেন তাঁকে এই ফোল্ডারের ফাইল পাঠাতে পারেন",
    "You can send the files in this folder to whoever helps you",
);
pub const HELP_WEBSITE: T = t("অভ্রের ওয়েবসাইট", "The Avro website");
pub const HELP_WEBSITE_DESC: T = t(
    "প্রশ্ন, সমস্যা জানানো আর নতুন খবর",
    "Questions, reporting problems and news",
);

pub const CHEAT_VOWELS: T = t("স্বরবর্ণ", "Vowels");
pub const CHEAT_KARS: T = t("কার (ব্যঞ্জনবর্ণের সাথে)", "Vowel signs (after a consonant)");
pub const CHEAT_KARS_NOTE: T = t(
    "ই-কার, এ-কার, ঐ-কার (কি, কে, কৈ) দেখতে ব্যঞ্জনবর্ণের আগে বসলেও আপনি সবসময় পরে লিখবেন: ki লিখলে কি।",
    "You always type the vowel after the consonant, even when its sign sits before it: ki becomes কি.",
);
pub const CHEAT_CONSONANTS: T = t("ব্যঞ্জনবর্ণ", "Consonants");
pub const CHEAT_SPECIAL: T = t("বিশেষ চিহ্ন ও সংখ্যা", "Special signs and numbers");
pub const CHEAT_CONJUNCTS: T = t("যুক্তাক্ষর", "Joined letters (conjuncts)");
pub const CHEAT_CONJUNCTS_NOTE: T = t(
    "পরপর দুটি ব্যঞ্জনবর্ণ লিখলে সেগুলো নিজে থেকেই যুক্ত হয়ে যায়।",
    "Two consonants typed one after the other join by themselves.",
);
pub const CHEAT_BACKTICK: T = t(
    "অক্ষর আলাদা রাখতে ` (ব্যাকটিক)",
    "Keep letters apart with ` (backtick)",
);
pub const CHEAT_BACKTICK_NOTE: T = t(
    "দুটি অক্ষর যুক্ত না করে আলাদা রাখতে মাঝখানে ` চাপুন। এই চাবিটি কিবোর্ডের বাম দিকে ওপরে, 1-এর পাশে থাকে।",
    "To stop two letters from joining, type ` between them. This key is at the top left of the keyboard, next to 1.",
);
pub const CHEAT_PRINT_TITLE: T = t("অভ্র ফোনেটিক: সহজ নিয়ম", "Avro Phonetic: quick rules");
pub const CHEAT_PRINT_YOU_TYPE: T = t("আপনি লিখবেন", "You type");
pub const CHEAT_PRINT_YOU_GET: T = t("হবে", "You get");

// ---------------------------------------------------------------- welcome guide

pub const WELCOME_STEP: T = t("ধাপ {0}/{1}", "Step {0} of {1}");
pub const WELCOME_SKIP: T = t("বাদ দিন", "Skip");
pub const WELCOME_CLOSE: T = t("বন্ধ করুন", "Close");
pub const WELCOME_BACK: T = t("আগের ধাপ", "Back");
pub const WELCOME_NEXT: T = t("পরের ধাপ", "Next");
pub const WELCOME_FINISH: T = t("শেষ করুন", "Finish");
pub const WELCOME_LANGUAGE_Q: T = t("কোন ভাষায় দেখতে চান?", "Which language do you want to use?");
pub const WELCOME_LANGUAGE_DESC: T = t("পরে যেকোনো সময় বদলাতে পারবেন।", "You can change it later.");
pub const WELCOME_SIZE_Q: T = t("কত বড় লেখা পড়তে সুবিধা?", "How big should the text be?");
pub const WELCOME_SIZE_DESC: T = t(
    "যে আকারে আরামে পড়তে পারেন সেটি বাছুন।",
    "Pick the size you read most comfortably.",
);
pub const WELCOME_TYPING_Q: T = t("কীভাবে বাংলা লিখতে চান?", "How do you want to type Bangla?");
pub const WELCOME_TYPING_DESC: T = t(
    "নিশ্চিত না হলে অভ্র ফোনেটিক রাখুন।",
    "If you are not sure, keep Avro Phonetic.",
);
pub const WELCOME_ENABLE_Q: T = t("বাংলা লেখা চালু করুন", "Turn on Bangla typing");
pub const WELCOME_ENABLE_DESC: T = t(
    "তাহলে চিঠি, ফেসবুক, ইমেইল, সব জায়গায় বাংলা লিখতে পারবেন।",
    "Then you can type Bangla everywhere: letters, Facebook, email.",
);
pub const WELCOME_PRACTICE_Q: T = t("একবার লিখে দেখুন", "Try it out");
pub const WELCOME_PRACTICE_DESC: T = t("নিচের ঘরে লিখুন: {0}", "Type this in the box: {0}");
pub const WELCOME_FILL_IN: T = t("আমার হয়ে লিখে দিন", "Type it for me");

// --- Bangla/English switch key ---------------------------------------------
pub const SWITCH_KEY_HEADING: T = t("বাংলা / ইংরেজি বদলানোর চাবি", "Key to switch Bangla / English");
pub const KEYS_HEADING: T = t("শর্টকাট চাবি", "Shortcut key");
pub const KEY_NONE: T = t("কোনোটি নয়", "None");
pub const SWITCH_KEY_NOTE: T = if cfg!(target_os = "windows") {
    t("যেকোনো প্রোগ্রাম থেকে কাজ করে।", "Works from any program.")
} else {
    t(
        "কম্পিউটারের নিজের চাবিও কাজ করবে।",
        "The computer's own shortcut works too.",
    )
};

// ---------------------------------------------------------------- home page

pub const VERSION: T = t("সংস্করণ {0}", "Version {0}");
pub const HOME_READY_TITLE: T = t("বাংলা লেখা চালু আছে", "Bangla typing is ready");
pub const HOME_READY_DESC: T = t(
    "যেকোনো প্রোগ্রামে বাংলা লিখতে পারবেন।",
    "You can type Bangla in any program.",
);
pub const HOME_OFF_TITLE: T = t("বাংলা লেখা এখনো চালু হয়নি", "Bangla typing is not turned on yet");
pub const HOME_OFF_DESC: T = t(
    "বোতামটি একবার চাপুন। বাকিটা অভ্র নিজেই করবে।",
    "Press the button once. Avro does the rest.",
);
pub const HOME_MISSING_TITLE: T = t("অভ্র ঠিকমতো বসানো নেই", "Avro is not fully installed");
pub const HOME_MISSING_DESC: T = t(
    "আবার নামিয়ে ইনস্টল করুন, তারপর এই জানালা আবার খুলুন।",
    "Download and install it again, then open this window again.",
);
pub const HOME_DOWNLOAD_AGAIN: T = t("অভ্র আবার নামান", "Download Avro again");
pub const HOME_UNKNOWN_TITLE: T = t(
    "বাংলা লেখা চালু আছে কিনা বোঝা গেল না",
    "Could not tell whether Bangla typing is on",
);
pub const HOME_CHECKING_TITLE: T = t("দেখা হচ্ছে…", "Checking…");
pub const HOME_CHECKING_DESC: T = t("একটু অপেক্ষা করুন।", "Please wait a moment.");
pub const HOME_LEARN_TITLE: T = t("বাংলা লেখা শিখুন", "Learn to type Bangla");
pub const HOME_LEARN_DESC: T = t("ছোট ছোট পাঠ, ধাপে ধাপে", "Short lessons, step by step");
pub const HOME_UPDATES_OFF: T = t("এখন বন্ধ আছে। চালু রাখাই ভালো।", "Off now. Better to keep it on.");

// ---------------------------------------------------------------- switching keys

pub const SWITCH_TITLE: T = t(
    "বাংলা আর ইংরেজি বদলাতে",
    "To switch between Bangla and English",
);
pub const SWITCH_SYSTEM: T = t("কম্পিউটারের নিজের চাবি", "The computer's own keys");
pub const SWITCH_BAR: T = t(
    "পর্দার ওপরের ছোট বারে ক্লিক করুন",
    "Click the small bar at the top of the screen",
);
pub const SWITCH_KEY: T = t("কিবোর্ডে চাপুন", "Press on the keyboard");
pub const LESSON_CHOOSE: T = t(
    "শব্দের তালিকা: ঠিক শব্দটিতে ক্লিক করুন",
    "The word list: click the right word",
);
pub const LESSON_PICK_HINT: T = t(
    "ওপরের তালিকায় «{0}» শব্দটিতে ক্লিক করুন।",
    "Click “{0}” in the list above.",
);
pub const OPT_ENGLISH_DIGITS: T = t("সংখ্যা ইংরেজিতে লিখুন", "Type numbers in English");
pub const OPT_ENGLISH_DIGITS_DESC: T = t(
    "ফোন নম্বর আর ফর্মের জন্য: 123, ১২৩ নয়।",
    "For phone numbers and forms: 123, not ১২৩.",
);
pub const CONFIG_DAMAGED: T = t(
    "আপনার সেটিংসের ফাইলটি নষ্ট হয়ে গিয়েছিল, তাই সাধারণ সেটিংস দিয়ে আবার শুরু হয়েছে। দরকার হলে সেটিংসগুলো আবার বেছে নিন। পুরোনো ফাইলটি রাখা আছে: {0}",
    "Your settings file was damaged, so Avro started again with the normal settings. Please choose your settings again if needed. The old file was kept: {0}",
);
pub const HOME_CONVERT_DESC: T = t(
    "«Avwg evsjvq»-এর মতো লেখা পড়ার মতো বাংলা করুন",
    "Turn text like “Avwg evsjvq” into readable Bangla",
);
pub const CONVERT_TITLE: T = t("পুরোনো বিজয় লেখা ঠিক করুন", "Fix old Bijoy text");
pub const CONVERT_INTRO: T = t(
    "লেখাটি কপি করুন, তারপর «লেখা বসান» চাপুন।",
    "Copy the text, then press “Paste text”.",
);
pub const CONVERT_PLACEHOLDER: T = t("লেখা এখানে বসান", "Put the text here");
pub const CONVERT_PASTE: T = t("লেখা বসান", "Paste text");
pub const CONVERT_CLEAR: T = t("মুছে ফেলুন", "Clear");
pub const CONVERT_TO_UNICODE: T = t("বিজয় থেকে বাংলা", "Bijoy to Bangla");
pub const CONVERT_TO_BIJOY: T = t("বাংলা থেকে বিজয়", "Bangla to Bijoy");
pub const CONVERT_RESULT: T = t("ফলাফল", "Result");
pub const CONVERT_EMPTY: T = t("ঠিক করা লেখা এখানে আসবে।", "The fixed text appears here.");
pub const CONVERT_COPY: T = t("কপি করুন", "Copy");
pub const CONVERT_COPIED: T = t("কপি হয়েছে।", "Copied.");
pub const CONVERT_BIJOY_NOTE: T = t(
    "এই লেখা শুধু SutonnyMJ-এর মতো বিজয় ফন্টেই ঠিকমতো দেখাবে।",
    "This text only shows correctly in a Bijoy font such as SutonnyMJ.",
);
pub const IMPORT_TITLE: T = t(
    "আগের অভ্র থেকে আমার শব্দ আনুন",
    "Bring my words from the old Avro",
);
pub const IMPORT_DESC: T = t(
    "যোগ করা আর বেছে নেওয়া শব্দগুলো। আগের অভ্রর কিছু বদলাবে না।",
    "The words you added and picked. Nothing in the old Avro changes.",
);
pub const IMPORT_BUTTON: T = t("আনুন", "Bring them");
pub const IMPORT_BUSY: T = t("আনা হচ্ছে…", "Bringing them…");
pub const IMPORT_DONE: T = t(
    "আনা হয়েছে: {0}টি নতুন শব্দ আর {1}টি বেছে নেওয়া শব্দ।",
    "Done: {0} new words and {1} remembered choices.",
);
pub const IMPORT_FAILED: T = t(
    "আগের অভ্রর শব্দগুলো আনা গেল না।",
    "The old Avro's words could not be brought in.",
);
pub const SWITCH_OR_KEY: T = t("অথবা কিবোর্ডে চাপুন", "Or press on the keyboard");
pub const SWITCH_HOLD_HINT: T = t(
    "প্রথমটি চেপে ধরে রেখে অন্যটি চাপুন",
    "Hold the first one down, then press the other",
);

// ---------------------------------------------------------------- lessons

pub const LEARN_LESSONS: T = t("পাঠ", "Lessons");
pub const LEARN_FREE: T = t("নিজের মতো লিখুন", "Free typing");
pub const LESSON_OF: T = t("পাঠ {0}/{1}", "Lesson {0} of {1}");
pub const LESSON_TYPE_THIS: T = t("এটি লিখুন", "Type this");
pub const LESSON_INPUT_LABEL: T = t("এখানে লিখুন", "Type here");
pub const LESSON_CORRECT: T = t(
    "ঠিক হয়েছে! এবার «পরের পাঠ» চাপুন।",
    "Correct! Now press “Next lesson”.",
);
pub const LESSON_NOT_YET: T = t(
    "এখনো মেলেনি। ছোট আর বড় হাতের অক্ষর আলাদা, মিলিয়ে দেখুন।",
    "Not yet. Small and capital letters are different: please compare.",
);
pub const LESSON_NEXT: T = t("পরের পাঠ", "Next lesson");
pub const LESSON_PREV: T = t("আগের পাঠ", "Previous lesson");
pub const LESSON_ALL_DONE: T = t(
    "সব পাঠ শেষ! এখন নিজের মতো লিখে দেখুন।",
    "All lessons done! Now try typing on your own.",
);
pub const LESSON_START_OVER: T = t("আবার প্রথম থেকে", "Start again");
pub const LESSON_PHONETIC_ONLY: T = t(
    "এই পাঠগুলো অভ্র ফোনেটিকের জন্য। আপনি এখন «{0}» কিবোর্ড ব্যবহার করছেন, তাই অন্য প্রোগ্রামে চাবিগুলো অন্য অক্ষর লিখবে।",
    "These lessons teach Avro Phonetic. You are using the {0} keyboard, so in other programs the keys type other letters.",
);

// ---------------------------------------------------------------- keyboard pictures

pub const PICTURE_HOW: T = t(
    "নিচের অক্ষর এমনি চাপলে আসে, ওপরের ডান দিকেরটি Shift চেপে ধরে চাপলে।",
    "The lower letter comes when you press the key; the one at the top right with Shift.",
);

// ---------------------------------------------------------------- confirmations, about

pub const RESTORE_CONFIRM: T = t(
    "লেখার সব সেটিংস শুরুর মতো হয়ে যাবে। করবেন?",
    "All typing settings go back to how they were at first. Do it?",
);
pub const RESTORE_YES: T = t("হ্যাঁ, করুন", "Yes, do it");
pub const RESTORE_NO: T = t("না, থাক", "No, keep mine");
pub const ABOUT_HEADING: T = t("আপডেট", "Updates");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_placeholders() {
        assert_eq!(
            WELCOME_STEP.fill(UiLanguage::English, &["2", "5"]),
            "Step 2 of 5"
        );
        assert_eq!(WELCOME_STEP.fill(UiLanguage::Bangla, &["২", "৫"]), "ধাপ ২/৫");
    }

    #[test]
    fn bangla_digits() {
        assert_eq!(num(UiLanguage::Bangla, 1205), "১২০৫");
        assert_eq!(num(UiLanguage::Bangla, "1.0.0"), "১.০.০");
        assert_eq!(num(UiLanguage::English, 42), "42");
    }
}
