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
pub const SAVED_AUTOMATICALLY: T = t(
    "সব পরিবর্তন সাথে সাথে সংরক্ষণ হয়ে যায়।",
    "Every change is saved right away.",
);
pub const SAVE_FAILED: T = t(
    "আপনার সেটিংস সংরক্ষণ করা যায়নি। ডিস্কে জায়গা আছে কিনা দেখে আবার চেষ্টা করুন।",
    "Your settings could not be saved. Please check that the disk is not full, then try again.",
);
pub const DETAILS: T = t("বিস্তারিত: {0}", "Details: {0}");
pub const ON: T = t("চালু", "On");
pub const OFF: T = t("বন্ধ", "Off");
pub const SELECTED: T = t("বেছে নেওয়া আছে", "Selected");
pub const LABEL_DONE: T = t("হয়ে গেছে", "Done");
pub const LABEL_PROBLEM: T = t("সমস্যা", "Problem");
pub const LABEL_NOTE: T = t("জেনে রাখুন", "Note");
pub const LABEL_WARNING: T = t("সতর্কতা", "Warning");
pub const OPEN_FAILED: T = t(
    "এটি খোলা গেল না। একটু পরে আবার চেষ্টা করুন।",
    "It could not be opened. Please try again in a moment.",
);

// ---------------------------------------------------------------- navigation

pub const NAV_PRACTICE: T = t("লিখে দেখুন", "Practice");
pub const NAV_TYPING: T = t("লেখার ধরন", "Typing style");
pub const NAV_WORDS: T = t("আমার শব্দ", "My words");
pub const NAV_LOOK: T = t("দেখতে কেমন", "Look");
pub const NAV_UPDATES: T = t("আপডেট", "Updates");
pub const NAV_HELP: T = t("সাহায্য", "Help");
/// The button that switches the interface to the *other* language is always
/// written in that language, so people who cannot read the current one can
/// still find it.
pub const SWITCH_TO_OTHER_LANGUAGE: T = t("English", "বাংলা");

// ---------------------------------------------------------------- practice

pub const PRACTICE_INTRO: T = t(
    "নিচের ঘরে ইংরেজি অক্ষরে লিখুন। সাথে সাথে বাংলা লেখা দেখতে পাবেন।",
    "Type with English letters in the box below. You will see the Bangla right away.",
);
pub const PRACTICE_INPUT_LABEL: T = t("এখানে ইংরেজি অক্ষরে লিখুন", "Type with English letters here");
pub const PRACTICE_PLACEHOLDER: T = t("যেমন: ami banglay likhi", "For example: ami banglay likhi");
pub const PRACTICE_OUTPUT_LABEL: T = t("বাংলা লেখা", "Bangla text");
pub const PRACTICE_OUTPUT_EMPTY: T = t(
    "আপনার বাংলা লেখা এখানে দেখা যাবে।",
    "Your Bangla text will appear here.",
);
pub const PRACTICE_EXAMPLES: T = t(
    "অথবা এগুলোর যেকোনো একটিতে চাপ দিন:",
    "Or click one of these examples:",
);
pub const PRACTICE_COPY: T = t("বাংলা লেখা কপি করুন", "Copy the Bangla text");
pub const PRACTICE_COPIED: T = t(
    "কপি হয়েছে! এখন যেকোনো জায়গায় পেস্ট করতে পারেন (Ctrl + V)।",
    "Copied! You can now paste it anywhere (Ctrl + V).",
);
pub const PRACTICE_COPIED_MAC: T = t(
    "কপি হয়েছে! এখন যেকোনো জায়গায় পেস্ট করতে পারেন (Command + V)।",
    "Copied! You can now paste it anywhere (Command + V).",
);
pub const PRACTICE_CLEAR: T = t("সব মুছে ফেলুন", "Clear");
pub const PRACTICE_SEE_RULES: T = t("লেখার নিয়মগুলো দেখুন", "See the typing rules");
pub const PRACTICE_BIJOY_NOTE: T = t(
    "পুরোনো বিজয় (ANSI) লেখা চালু আছে, তাই আপনার কাজের ফাইলে SutonnyMJ ধরনের ফন্ট লাগবে। এখানে লেখাটি সাধারণ বাংলায় (ইউনিকোড) দেখানো হচ্ছে।",
    "Old Bijoy (ANSI) output is on, so your documents need a SutonnyMJ-type font. Here the text is shown as normal (Unicode) Bangla.",
);
pub const PRACTICE_FIXED_NOTE: T = t(
    "আপনি এখন «{0}» লেআউট ব্যবহার করছেন: প্রতিটি চাবি একটি নির্দিষ্ট বাংলা অক্ষর লেখে।",
    "You are using the “{0}” layout: each key types one fixed Bangla letter.",
);

// ---------------------------------------------------------------- typing style

pub const TYPING_INTRO: T = t(
    "কীভাবে বাংলা লিখবেন তা বেছে নিন। যা বদলাবেন, সাথে সাথে কাজ করবে।",
    "Choose how you want to type Bangla. Whatever you change works right away.",
);
pub const PHONETIC_NAME: T = t("অভ্র ফোনেটিক", "Avro Phonetic");
pub const PHONETIC_BADGE: T = t("পরামর্শ: এটিই সবচেয়ে সহজ", "Recommended: the easiest");
pub const PHONETIC_EXPLAIN: T = t(
    "শব্দটি যেভাবে উচ্চারণ করেন সেভাবে ইংরেজি অক্ষরে লিখুন, বাংলা হয়ে যাবে। যেমন ami লিখলে হয় আমি।",
    "Type a word the way it sounds, using English letters, and it becomes Bangla. For example, ami becomes আমি.",
);
pub const FIXED_HEADING: T = t("নির্দিষ্ট কিবোর্ড লেআউট", "Fixed keyboard layouts");
pub const FIXED_EXPLAIN: T = t(
    "এতে প্রতিটি চাবিতে একটি নির্দিষ্ট বাংলা অক্ষর থাকে। যাঁরা আগে থেকেই প্রভাত বা জাতীয় লেআউটে লিখতে অভ্যস্ত, তাঁদের জন্য।",
    "Here each key types one fixed Bangla letter. For people who are already used to layouts such as Probhat or National.",
);
pub const FIXED_NONE: T = t(
    "এই সংস্করণে এখনো অন্য কোনো লেআউট নেই।",
    "No other layouts are available in this version yet.",
);
pub const FIXED_BY: T = t("তৈরি করেছেন: {0}", "Made by: {0}");
pub const PHONETIC_HELPERS: T = t("অভ্র ফোনেটিকের সুবিধাগুলো", "Avro Phonetic helpers");
pub const PHONETIC_HELPERS_NOTE: T = t(
    "এগুলো শুধু অভ্র ফোনেটিকে লেখার সময় কাজ করে।",
    "These only work when you type with Avro Phonetic.",
);
pub const ADVANCED_SHOW: T = t("আরও সেটিংস দেখান", "Show more settings");
pub const ADVANCED_HIDE: T = t("আরও সেটিংস লুকান", "Hide more settings");
pub const ADVANCED_NOTE: T = t(
    "এগুলো সাধারণত বদলানোর দরকার হয় না।",
    "You usually do not need to change these.",
);
pub const FIXED_RULES_HEADING: T = t("নির্দিষ্ট লেআউটে লেখার নিয়ম", "Rules for fixed layouts");
pub const RESTORE_TYPING: T = t(
    "শুরুর (পরামর্শ দেওয়া) সেটিংসে ফিরে যান",
    "Go back to the recommended settings",
);
pub const RESTORED_TYPING: T = t(
    "লেখার সেটিংস আবার শুরুর মতো করা হয়েছে।",
    "The typing settings are back to the recommended ones.",
);

pub const OPT_SUGGESTIONS: T = t(
    "লেখার সময় শব্দের পরামর্শ দেখান",
    "Show word suggestions while typing",
);
pub const OPT_SUGGESTIONS_DESC: T = t(
    "লেখার সময় একটি ছোট তালিকায় মিলে যাওয়া বাংলা শব্দ দেখাবে। সেখান থেকে ঠিক শব্দটি বেছে নিতে পারবেন।",
    "A small list shows matching Bangla words as you type, so you can pick the right one.",
);
pub const OPT_AUTOCORRECT: T = t(
    "চেনা ভুল বানান নিজে থেকে ঠিক করুন",
    "Fix common spelling mistakes",
);
pub const OPT_AUTOCORRECT_DESC: T = t(
    "যেমন dhaka লিখলে ধাকা না হয়ে ঢাকা হবে।",
    "For example, dhaka becomes ঢাকা instead of ধাকা.",
);
pub const OPT_REMEMBER: T = t("আমি যে শব্দ বেছে নিই তা মনে রাখুন", "Remember the words I pick");
pub const OPT_REMEMBER_DESC: T = t(
    "পরামর্শ থেকে কোনো শব্দ বেছে নিলে পরের বার সেটিই আগে দেখাবে।",
    "When you pick a suggestion, it comes first the next time.",
);
pub const OPT_DICTIONARY_FIRST: T = t(
    "অভিধানের শব্দ আগে বেছে রাখুন",
    "Choose the dictionary word first",
);
pub const OPT_DICTIONARY_FIRST_DESC: T = t(
    "অক্ষর ধরে বানানো শব্দের বদলে অভিধানের শব্দটি আগে বাছাই থাকবে। যেমন bhalobashi লিখলে ভালবাশি না হয়ে ভালবাসি হবে।",
    "The word from the dictionary is chosen instead of the letter-by-letter one. For example, bhalobashi becomes ভালবাসি instead of ভালবাশি.",
);
pub const OPT_TAB_NEXT: T = t(
    "Tab চাবি দিয়ে পরের পরামর্শে যান",
    "The Tab key moves to the next suggestion",
);
pub const OPT_TAB_NEXT_DESC: T = t(
    "পরামর্শের তালিকা খোলা থাকলে Tab চাপলে পরের শব্দটি বাছাই হবে।",
    "While the suggestion list is open, Tab highlights the next word.",
);
pub const OPT_PIPE_DOT: T = t(
    "Shift + \\ চাপলে ইংরেজি ফুলস্টপ (.) লিখুন",
    "Shift + \\ types an English full stop (.)",
);
pub const OPT_PIPE_DOT_DESC: T = t(
    "শুধু . চাপলে আগের মতোই দাঁড়ি (।) হবে।",
    "A plain . still types the Bangla full stop (।).",
);
pub const OPT_JO_NUKTA: T = t("বড় হাতের J দিয়ে জ় লিখুন", "Capital J types জ়");
pub const OPT_JO_NUKTA_DESC: T = t(
    "কিছু বিদেশি শব্দ লেখার জন্য। বন্ধ থাকলে J আর j একই, দুটোতেই জ হয়।",
    "Useful for some foreign words. When off, J and j are the same: both type জ.",
);
pub const OPT_COLON: T = t(
    ": (কোলন) দিয়ে বিসর্গ (ঃ) লিখুন",
    "The colon (:) types bisarga (ঃ)",
);
pub const OPT_COLON_DESC: T = t(
    "বন্ধ থাকলে : দিয়ে সাধারণ কোলন হবে, আর :` (কোলনের পরে ব্যাকটিক) দিয়ে ঃ হবে।",
    "When off, : types a normal colon and :` (colon, then backtick) types ঃ.",
);
pub const OPT_ENGLISH_WORD: T = t(
    "পরামর্শের শেষে ইংরেজি শব্দটিও রাখুন",
    "Also offer the English word I typed",
);
pub const OPT_ENGLISH_WORD_DESC: T = t(
    "ইংরেজি শব্দটিই রাখতে চাইলে তালিকার শেষ থেকে বেছে নিন।",
    "To keep the English word, pick it from the end of the list.",
);
pub const OPT_BIJOY: T = t("পুরোনো বিজয় (ANSI) লেখা", "Old Bijoy (ANSI) text");
pub const OPT_BIJOY_DESC: T = t(
    "লেখা সাধারণ বাংলার (ইউনিকোড) বদলে পুরোনো বিজয় পদ্ধতিতে যাবে।",
    "Text is typed in the old Bijoy encoding instead of normal (Unicode) Bangla.",
);
pub const OPT_BIJOY_WARNING: T = t(
    "এটি শুধু SutonnyMJ-এর মতো পুরোনো বিজয় ফন্টের জন্য। এমন ফন্ট ছাড়া লেখা অদ্ভুত চিহ্নের মতো দেখাবে, আর অন্যরা আপনার লেখা পড়তে পারবেন না। নিশ্চিত না হলে এটি বন্ধ রাখুন।",
    "Only for old Bijoy fonts such as SutonnyMJ. Without such a font the text looks like strange symbols and other people cannot read it. If you are not sure, keep this off.",
);
pub const OPT_VOWEL_FORMING: T = t(
    "কার থেকে নিজে থেকে পুরো স্বরবর্ণ বানান",
    "Make full vowels automatically",
);
pub const OPT_VOWEL_FORMING_DESC: T = t(
    "শব্দের শুরুতে বা হসন্তের পরে কার চাপলে পুরো স্বরবর্ণ হবে, যেমন া থেকে আ।",
    "A vowel sign typed at the start of a word or after hasanta becomes the full vowel, for example া becomes আ.",
);
pub const OPT_OLD_REPH: T = t("পুরোনো নিয়মে রেফ", "Old-style reph");
pub const OPT_OLD_REPH_DESC: T = t(
    "ব্যঞ্জনবর্ণের পরে রেফ চাপলে রেফটি ব্যঞ্জনবর্ণের আগে চলে যাবে, পুরোনো টাইপরাইটারের মতো।",
    "Reph typed after a consonant moves in front of it, like on old typewriters.",
);
pub const OPT_CHANDRA: T = t("চন্দ্রবিন্দুর জায়গা ঠিক করুন", "Fix the chandrabindu position");
pub const OPT_CHANDRA_DESC: T = t(
    "চন্দ্রবিন্দুর পরে কার চাপলে কারটি চন্দ্রবিন্দুর আগে বসবে।",
    "A vowel sign typed after chandrabindu is placed before it.",
);
pub const OPT_OLD_STYLE: T = t(
    "পুরোনো বিজয়ের মতো কার আগে লিখুন",
    "Type vowel signs first (old Bijoy style)",
);
pub const OPT_OLD_STYLE_DESC: T = t(
    "ি, ে-র মতো কার ব্যঞ্জনবর্ণের আগে চাপবেন, যেমন বিজয়ে লিখতেন।",
    "Type vowel signs such as ি and ে before the consonant, as in Bijoy.",
);

// ---------------------------------------------------------------- my words

pub const WORDS_INTRO: T = t(
    "যে শব্দগুলো আপনি প্রায়ই লেখেন, সেগুলোর জন্য এখানে নিজের ছোট রূপ বা পছন্দের বানান যোগ করুন। যেমন bd লিখলে যেন বাংলাদেশ হয়।",
    "Add your own short forms or spellings for words you often type. For example, make bd become বাংলাদেশ.",
);
pub const WORDS_ADD_HEADING: T = t("নতুন শব্দ যোগ করুন", "Add a word");
pub const WORDS_FROM_LABEL: T = t("আমি যা লিখব", "When I type");
pub const WORDS_FROM_PLACEHOLDER: T = t("যেমন: bd", "For example: bd");
pub const WORDS_TO_LABEL: T = t("তা হয়ে যাবে", "Change it to");
pub const WORDS_TO_PLACEHOLDER: T = t("যেমন: bangladesh", "For example: bangladesh");
pub const WORDS_TO_HINT: T = t(
    "ইংরেজি অক্ষরে, উচ্চারণ মতো লিখুন।",
    "Type it with English letters, the way it sounds.",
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
pub const WORDS_LIST_HEADING: T = t("আমার শব্দের তালিকা ({0}টি)", "My list ({0})");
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
pub const FORGET_HEADING: T = t("বেছে নেওয়া পরামর্শ ভুলে যান", "Forget the suggestions I picked");
pub const FORGET_DESC: T = t(
    "পরামর্শের তালিকা থেকে আপনি যে শব্দগুলো বেছে নিয়েছিলেন, অভ্র সেগুলো মনে রাখে। এখন মনে রাখা আছে {0}টি শব্দ।",
    "Avro remembers which suggestions you picked. Words remembered now: {0}.",
);
pub const FORGET_BUTTON: T = t("সব ভুলে যান…", "Forget them…");
pub const FORGET_CONFIRM: T = t(
    "আপনি কি নিশ্চিত? এটি আর ফেরানো যাবে না।",
    "Are you sure? This cannot be undone.",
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

pub const LOOK_LANGUAGE: T = t("এই প্রোগ্রামের ভাষা", "Language of this program");
pub const LOOK_TEXT_SIZE: T = t("লেখার আকার", "Text size");
pub const LOOK_TEXT_SIZE_DESC: T = t(
    "এই জানালা আর লেখার সময় পরামর্শের তালিকা, দুটোতেই এই আকার ব্যবহার হবে।",
    "This size is used for this window and for the suggestion list while you type.",
);
pub const SIZE_NORMAL: T = t("সাধারণ", "Normal");
pub const SIZE_LARGE: T = t("বড়", "Large");
pub const SIZE_EXTRA_LARGE: T = t("আরও বড়", "Extra large");
pub const SIZE_HUGE: T = t("সবচেয়ে বড়", "Huge");
pub const PREVIEW_HEADING: T = t(
    "লেখার সময় পরামর্শের তালিকা এমন দেখাবে:",
    "While you type, the suggestion list will look like this:",
);
pub const OPT_HIGH_CONTRAST: T = t(
    "উচ্চ কনট্রাস্ট (কালোর ওপর সাদা লেখা)",
    "High contrast (white text on black)",
);
pub const OPT_HIGH_CONTRAST_DESC: T = t(
    "চোখে কম দেখলে এতে লেখা পড়তে সুবিধা হয়।",
    "Makes text easier to read if your eyesight is weak.",
);
pub const OPT_BANNER: T = t(
    "বাংলা/ইংরেজি বদলালে বড় করে জানান",
    "Show a big sign when switching Bangla/English",
);
pub const OPT_BANNER_DESC: T = t(
    "বদলানোর সময় পর্দায় কিছুক্ষণের জন্য বড় করে «বাংলা» বা «English» লেখা দেখাবে।",
    "Briefly shows a big “বাংলা” or “English” on the screen.",
);
pub const OPT_TYPED_LETTERS: T = t(
    "পরামর্শের ওপরে আমার লেখা ইংরেজি অক্ষরগুলো দেখান",
    "Show the English letters I typed above the suggestions",
);
pub const OPT_TYPED_LETTERS_DESC: T = t(
    "কী লিখেছেন তা মিলিয়ে দেখতে সুবিধা হয়।",
    "Helps you check what you typed.",
);

// ---------------------------------------------------------------- updates

pub const UPDATES_VERSION: T = t(
    "এই কম্পিউটারে অভ্রের সংস্করণ: {0}",
    "Avro version on this computer: {0}",
);
pub const OPT_AUTO_UPDATE: T = t("নিজে থেকে আপডেট করুন", "Update automatically");
pub const OPT_AUTO_UPDATE_DESC: T = t(
    "নতুন সংস্করণ এলে অভ্র নিজেই তা নামিয়ে বসিয়ে নেবে। এটি নিরাপদ: প্রতিটি আপডেট আসল কিনা তা ডিজিটাল স্বাক্ষর দিয়ে যাচাই করা হয়।",
    "When a new version comes out, Avro downloads and installs it by itself. This is safe: every update is checked with a digital signature to make sure it is genuine.",
);
pub const UPDATES_CHECK: T = t("এখনই খুঁজে দেখুন", "Check now");
pub const UPDATES_CHECKING: T = t(
    "নতুন সংস্করণ খোঁজা হচ্ছে… একটু অপেক্ষা করুন।",
    "Looking for a new version… please wait.",
);
pub const UPDATES_UP_TO_DATE: T = t(
    "আপনার অভ্র একদম নতুন সংস্করণে আছে। কিছু করতে হবে না।",
    "Your Avro is up to date. There is nothing to do.",
);
pub const UPDATES_AVAILABLE: T = t(
    "নতুন সংস্করণ {0} পাওয়া গেছে।",
    "A new version, {0}, is available.",
);
pub const UPDATES_WHATS_NEW: T = t("নতুন কী আছে", "What is new");
pub const UPDATES_INSTALL: T = t("এখনই আপডেট করুন", "Install the update now");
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

pub const IM_HEADING: T = t("বাংলা লেখা কি চালু আছে?", "Is Bangla typing turned on?");
pub const IM_CHECKING: T = t("দেখা হচ্ছে…", "Checking…");
pub const IM_READY: T = t(
    "অভ্র চালু আছে। আপনি বাংলা লিখতে পারবেন।",
    "Avro is turned on. You can type in Bangla.",
);
pub const IM_NEEDS_ENABLING: T = t(
    "অভ্র এই কম্পিউটারে বসানো আছে, কিন্তু এখনো চালু করা হয়নি। নিচের বোতামটি চাপুন।",
    "Avro is installed on this computer but not turned on yet. Press the button below.",
);
pub const IM_NOT_INSTALLED: T = t(
    "অভ্রের কিবোর্ড অংশটি এই কম্পিউটারে পাওয়া যায়নি। অভ্র আবার ইনস্টল করে দেখুন।",
    "The keyboard part of Avro was not found on this computer. Please install Avro again.",
);
pub const IM_UNKNOWN: T = t(
    "অভ্র চালু আছে কিনা বোঝা গেল না। নিচের বোতাম দিয়ে চালু করে দেখুন।",
    "Could not tell whether Avro is turned on. Try the button below.",
);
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

pub const HELP_CHEAT_SHEET: T = t("অভ্র ফোনেটিকের সহজ নিয়ম", "Avro Phonetic quick rules");
pub const HELP_CHEAT_SHEET_INTRO: T = t(
    "প্রতিটি ঘরে ওপরের ইংরেজি অক্ষরগুলো লিখলে নিচের বাংলাটি হবে।",
    "In each box, typing the English letters at the top gives the Bangla below them.",
);
pub const HELP_PRINT: T = t("এই নিয়মগুলো প্রিন্ট করুন", "Print this cheat sheet");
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
pub const HELP_MORE: T = t("আরও সাহায্য", "More help");
pub const HELP_WELCOME_AGAIN: T = t("শুরুর পরিচিতি আবার দেখুন", "Show the welcome guide again");
pub const HELP_LOGS: T = t("লগ ফোল্ডার খুলুন", "Open the log folder");
pub const HELP_LOGS_DESC: T = t(
    "কোনো সমস্যা হলে এই ফোল্ডারের ফাইলগুলো যিনি আপনাকে সাহায্য করছেন তাঁকে পাঠাতে পারেন।",
    "If something goes wrong, you can send the files in this folder to whoever is helping you.",
);
pub const HELP_WEBSITE: T = t("অভ্রের ওয়েবসাইট খুলুন", "Open the Avro website");
pub const HELP_WEBSITE_DESC: T = t(
    "প্রশ্ন, সমস্যা জানানো আর নতুন খবরের জন্য।",
    "For questions, reporting problems and news.",
);

pub const CHEAT_VOWELS: T = t("স্বরবর্ণ", "Vowels");
pub const CHEAT_KARS: T = t("কার (ব্যঞ্জনবর্ণের সাথে)", "Vowel signs (after a consonant)");
pub const CHEAT_KARS_NOTE: T = t(
    "ি, ে, ৈ দেখতে ব্যঞ্জনবর্ণের আগে বসলেও আপনি সবসময় পরে লিখবেন: ki লিখলে কি।",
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

pub const WELCOME_TITLE: T = t(
    "অভ্র কিবোর্ড রিভাইভড-এ স্বাগতম",
    "Welcome to Avro Keyboard Revived",
);
pub const WELCOME_STEP: T = t("ধাপ {0}/{1}", "Step {0} of {1}");
pub const WELCOME_SKIP: T = t("পরিচিতি বাদ দিন", "Skip the guide");
pub const WELCOME_CLOSE: T = t("পরিচিতি বন্ধ করুন", "Close the guide");
pub const WELCOME_BACK: T = t("পেছনে যান", "Back");
pub const WELCOME_NEXT: T = t("পরের ধাপ", "Next");
pub const WELCOME_FINISH: T = t("শেষ করুন", "Finish");
pub const WELCOME_LANGUAGE_Q: T = t("কোন ভাষায় দেখতে চান?", "Which language do you want to use?");
pub const WELCOME_LANGUAGE_DESC: T = t(
    "এই প্রোগ্রামের সব লেখা আপনার বেছে নেওয়া ভাষায় দেখাবে। পরে চাইলে বদলাতে পারবেন।",
    "All the text in this program will be in the language you choose. You can change it later.",
);
pub const WELCOME_SIZE_Q: T = t("লেখা কত বড় হলে আপনার সুবিধা হয়?", "How big should the text be?");
pub const WELCOME_SIZE_DESC: T = t(
    "যে আকারে সবচেয়ে আরামে পড়তে পারেন, সেটি বেছে নিন।",
    "Pick the size you can read most comfortably.",
);
pub const WELCOME_TYPING_Q: T = t("কীভাবে বাংলা লিখতে চান?", "How do you want to type Bangla?");
pub const WELCOME_TYPING_DESC: T = t(
    "নিশ্চিত না হলে অভ্র ফোনেটিক রাখুন। পরে «লেখার ধরন» পাতায় বদলাতে পারবেন।",
    "If you are not sure, keep Avro Phonetic. You can change this later on the “Typing style” page.",
);
pub const WELCOME_ENABLE_Q: T = t("বাংলা লেখা চালু করুন", "Turn on Bangla typing");
pub const WELCOME_ENABLE_DESC: T = t(
    "অন্য প্রোগ্রামে (যেমন চিঠি বা ফেসবুকে) বাংলা লিখতে হলে অভ্রকে আপনার কম্পিউটারে চালু করতে হবে।",
    "To type Bangla in other programs (letters, Facebook and so on), Avro has to be turned on on this computer.",
);
pub const WELCOME_PRACTICE_Q: T = t("একবার লিখে দেখুন", "Try it out");
pub const WELCOME_PRACTICE_DESC: T =
    t("নিচের ঘরে এটি লিখুন: {0}", "Type this in the box below: {0}");
pub const WELCOME_FILL_IN: T = t("আমার হয়ে লিখে দিন", "Fill it in for me");
pub const WELCOME_UPDATES_NOTE: T = t(
    "অভ্রের নতুন সংস্করণ এলে তা নিজে থেকেই নিরাপদে বসে যাবে। না চাইলে «আপডেট» পাতায় এটি বন্ধ করতে পারেন।",
    "New versions of Avro install by themselves, safely. If you do not want that, you can turn it off on the “Updates” page.",
);

// --- Bangla/English switch key ---------------------------------------------
pub const SWITCH_KEY_HEADING: T = t("বাংলা ↔ ইংরেজি বদলানোর বোতাম", "Key to switch Bangla ↔ English");
pub const SWITCH_KEY_NOTE: T = t(
    "এই বোতাম চাপলে বাংলা আর ইংরেজি লেখার মধ্যে বদল হবে। কম্পিউটারের নিজের বোতামও (যেমন Windows + Space) কাজ করবে।",
    "Pressing this key switches between Bangla and English typing. Your computer's own shortcut (like Windows + Space) keeps working too.",
);
pub const SWITCH_KEY_F12: T = t("F12 (অভ্রের পরিচিত বোতাম)", "F12 (the classic Avro key)");
pub const SWITCH_KEY_CTRL_SPACE: T = t("Ctrl + Space", "Ctrl + Space");
pub const SWITCH_KEY_CTRL_ALT_B: T = t("Ctrl + Alt + B", "Ctrl + Alt + B");
pub const SWITCH_KEY_NONE: T = t(
    "কোনোটি নয় (শুধু কম্পিউটারের নিজের বোতাম)",
    "None (only the computer's own shortcut)",
);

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
