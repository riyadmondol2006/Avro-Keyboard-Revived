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
    "আপনি এখন «{0}» কিবোর্ড ব্যবহার করছেন: প্রতিটি চাবি একটি নির্দিষ্ট বাংলা অক্ষর লেখে।",
    "You are using the {0} keyboard: each key types one fixed Bangla letter.",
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
pub const FIXED_HEADING: T = t(
    "অন্য কিবোর্ড: প্রতিটি চাবিতে একটি অক্ষর",
    "Other keyboards: one letter on each key",
);
pub const FIXED_EXPLAIN: T = t(
    "যাঁরা আগে থেকেই প্রভাত, জাতীয় বা অন্য কোনো বাংলা কিবোর্ডে লিখতে অভ্যস্ত, তাঁদের জন্য। এতে প্রতিটি চাবি সবসময় একই বাংলা অক্ষর লেখে।",
    "For people who already type with Probhat, National or another Bangla keyboard. Each key always types the same Bangla letter.",
);
pub const FIXED_NONE: T = t(
    "এই সংস্করণে এখনো অন্য কোনো কিবোর্ড নেই।",
    "No other keyboards are available in this version yet.",
);
pub const FIXED_SHOW: T = t(
    "আগে থেকে প্রভাত, জাতীয় বা অন্য কোনো বাংলা কিবোর্ডে লিখতে জানেন? এখানে চাপুন",
    "Already know Probhat, National or another Bangla keyboard? Click here",
);
pub const FIXED_FOR_AVRO_EASY: T = t("অভ্রর নিজের সহজ কিবোর্ড।", "Avro's own simple keyboard.");
pub const FIXED_FOR_BORNONA: T = t(
    "নব্বইয়ের দশকের বর্ণনা কিবোর্ড, যাঁরা আগে এটি শিখেছেন তাঁদের জন্য।",
    "The 1990s Bornona keyboard, for people who learned it before.",
);
pub const FIXED_FOR_MUNIR: T = t(
    "পুরোনো মুনীর অপটিমা কিবোর্ডের নতুন রূপ।",
    "The old Munir Optima keyboard, for today's computers.",
);
pub const FIXED_FOR_NATIONAL: T = t(
    "বাংলাদেশ কম্পিউটার কাউন্সিলের সরকারি মান কিবোর্ড।",
    "The official standard keyboard of the Bangladesh Computer Council.",
);
pub const FIXED_FOR_PROBHAT: T = t(
    "একটি জনপ্রিয় কিবোর্ড, লিনাক্সেও পাওয়া যায়।",
    "A popular keyboard, also found on Linux.",
);
pub const BIJOY_CONFIRM: T = t(
    "সত্যিই পুরোনো বিজয় (ANSI) লেখা চালু করবেন? SutonnyMJ-এর মতো ফন্ট না থাকলে আপনার লেখা কেউ পড়তে পারবে না।",
    "Really turn on old Bijoy (ANSI) text? Without a font such as SutonnyMJ nobody can read what you type.",
);
pub const BIJOY_YES: T = t("হ্যাঁ, চালু করুন", "Yes, turn it on");
pub const BIJOY_NO: T = t("না, থাক", "No, leave it off");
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
pub const FIXED_RULES_HEADING: T = t(
    "প্রভাত, জাতীয় ইত্যাদি কিবোর্ডের নিয়ম",
    "Rules for Probhat, National and similar keyboards",
);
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
    "শব্দের শুরুতে বা হসন্তের পরে কার চাপলে পুরো স্বরবর্ণ হবে, যেমন আ-কার চাপলে আ।",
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
    "ই-কার, এ-কারের মতো কার ব্যঞ্জনবর্ণের আগে চাপবেন (কি লিখতে আগে ই-কার, পরে ক), যেমন বিজয়ে লিখতেন।",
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
    "দ্বিতীয় ঘরেও ইংরেজি অক্ষরে, উচ্চারণ মতো লিখুন। নিচে বাংলা দেখে মিলিয়ে নিন।",
    "In the second box too, type with English letters, the way it sounds. Check the Bangla shown below it.",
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
    "কালো পটে সাদা লেখা (খুব স্পষ্ট)",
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
pub const OPT_TOP_BAR: T = t(
    "ভাসমান বার দেখান (বাংলা / English বোতাম)",
    "Show the floating bar (বাংলা / English button)",
);
pub const OPT_TOP_BAR_DESC: T = t(
    "পর্দার নিচে ডান দিকে একটি ছোট বার থাকে। এক ক্লিকেই বাংলা আর ইংরেজি বদলানো যায়, আর সবসময় দেখা যায় এখন কোন ভাষায় লেখা হচ্ছে। টেনে যেকোনো জায়গায় সরানো যায়।",
    "A small bar at the bottom right of the screen. One click switches between Bangla and English, and it always shows which one you are typing. Drag it anywhere.",
);
pub const OPT_START_WITH_WINDOWS: T = t(
    "কম্পিউটার চালু হলেই বারটি দেখান",
    "Show the bar as soon as the computer starts",
);
pub const OPT_START_WITH_WINDOWS_DESC: T = t(
    "বন্ধ করলে বারটি শুধু এই সেটিংস খুললে দেখা যাবে। বাংলা লেখা তবুও সবসময় চলবে।",
    "If off, the bar only appears when you open these settings. Bangla typing still works all the time.",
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
pub const HELP_LOGS: T = t(
    "সমস্যার বিবরণের ফোল্ডার খুলুন",
    "Open the folder with problem reports",
);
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

// --- Bangla/English switch key ---------------------------------------------
pub const SWITCH_KEY_HEADING: T = t(
    "বাংলা আর ইংরেজি বদলানোর চাবি",
    "Key to switch between Bangla and English",
);
pub const SWITCH_KEY_NOTE: T = t(
    "এই চাবি চাপলে বাংলা আর ইংরেজি লেখার মধ্যে বদল হবে। কম্পিউটারের নিজের চাবিও (যেমন Windows + Space) কাজ করবে।",
    "Pressing this key switches between Bangla and English typing. Your computer's own shortcut (like Windows + Space) keeps working too.",
);
pub const SWITCH_KEY_F12: T = t("F12 (অভ্রের পরিচিত চাবি)", "F12 (the classic Avro key)");
pub const SWITCH_KEY_CTRL_SPACE: T = t("Ctrl + Space", "Ctrl + Space");
pub const SWITCH_KEY_CTRL_ALT_B: T = t("Ctrl + Alt + B", "Ctrl + Alt + B");
pub const SWITCH_KEY_NONE: T = t(
    "কোনোটি নয় (শুধু কম্পিউটারের নিজের চাবি)",
    "None (only the computer's own keys)",
);

// ---------------------------------------------------------------- home page

pub const VERSION: T = t("সংস্করণ {0}", "Version {0}");
pub const HOME_READY_TITLE: T = t("বাংলা লেখা চালু আছে", "Bangla typing is ready");
pub const HOME_READY_DESC: T = t(
    "যেকোনো প্রোগ্রামে (চিঠি, ফেসবুক, ইমেইল) বাংলা লিখতে পারবেন। কীভাবে বাংলা আর ইংরেজির মধ্যে যাবেন, তা নিচে দেখুন।",
    "You can type Bangla in any program (letters, Facebook, email). See below how to go between Bangla and English.",
);
pub const HOME_OFF_TITLE: T = t("বাংলা লেখা এখনো চালু হয়নি", "Bangla typing is not turned on yet");
pub const HOME_OFF_DESC: T = t(
    "নিচের বড় বোতামটি একবার চাপুন। বাকিটা অভ্র নিজেই করে নেবে।",
    "Press the big button below once. Avro does the rest.",
);
pub const HOME_MISSING_TITLE: T = t(
    "বাংলা লেখার অংশটি এই কম্পিউটারে বসানো নেই",
    "The Bangla typing part is not installed on this computer",
);
pub const HOME_MISSING_DESC: T = t(
    "নিচের বোতাম চেপে অভ্র আবার নামিয়ে ইনস্টল করুন। তারপর এই জানালাটি আবার খুলুন।",
    "Press the button below to download Avro again and install it. Then open this window again.",
);
pub const HOME_DOWNLOAD_AGAIN: T = t("অভ্র আবার নামান", "Download Avro again");
pub const HOME_UNKNOWN_TITLE: T = t(
    "বাংলা লেখা চালু আছে কিনা বোঝা গেল না",
    "Could not tell whether Bangla typing is on",
);
pub const HOME_UNKNOWN_DESC: T = t(
    "নিচের বড় বোতামটি চেপে চালু করে দেখুন।",
    "Press the big button below to turn it on.",
);
pub const HOME_CHECKING_TITLE: T = t("দেখা হচ্ছে…", "Checking…");
pub const HOME_CHECKING_DESC: T = t(
    "বাংলা লেখা চালু আছে কিনা দেখা হচ্ছে। একটু অপেক্ষা করুন।",
    "Checking whether Bangla typing is on. Please wait a moment.",
);
pub const HOME_FALLBACK: T = t(
    "বোতামে কাজ না হলে কম্পিউটারের কিবোর্ড সেটিংসে «Avro Keyboard Revived» যোগ করুন:",
    "If the button does not help, add “Avro Keyboard Revived” in the computer's keyboard settings:",
);
pub const HOME_LEARN_TITLE: T = t("বাংলা লেখা শিখুন", "Learn to type Bangla");
pub const HOME_LEARN_DESC: T = t(
    "ছোট ছোট পাঠে ধাপে ধাপে শিখুন। ভুল হলে কোনো ক্ষতি নেই, আবার লিখলেই হবে।",
    "Learn step by step with short lessons. Mistakes do no harm: just type again.",
);
pub const HOME_LEARN_BUTTON: T = t("লেখা অনুশীলন করুন", "Practise typing");
pub const HOME_UPDATES_ON: T = t(
    "নতুন সংস্করণ নিজে থেকেই বসে যায়।",
    "Updates install by themselves.",
);
pub const HOME_UPDATES_OFF: T = t("নিজে থেকে আপডেট এখন বন্ধ আছে।", "Automatic updates are off.");
pub const HOME_UPDATES_TURN_ON: T = t("চালু করুন", "Turn on");

// ---------------------------------------------------------------- switching keys

pub const SWITCH_TITLE: T = t(
    "বাংলা আর ইংরেজির মধ্যে যাওয়া",
    "Going between Bangla and English",
);
pub const SWITCH_FIRST_CHOOSE: T = t("প্রথমে «বাংলা» বেছে নিন:", "First, choose Bangla:");
pub const SWITCH_THEN_TOGGLE: T = t(
    "তারপর বাংলা আর ইংরেজির মধ্যে যেতে চাপুন:",
    "Then press this to go between Bangla and English:",
);
pub const SWITCH_SYSTEM: T = t(
    "বাংলা আর ইংরেজির মধ্যে যেতে চাপুন:",
    "To go between Bangla and English, press:",
);
pub const SWITCH_BAR: T = t(
    "সবচেয়ে সহজ: পর্দার নিচে ডান দিকের ছোট বারে এই বোতামে ক্লিক করুন।",
    "Easiest: click this button on the small bar at the bottom right of the screen.",
);
pub const SWITCH_BAR_DESC: T = t(
    "বোতামে সবসময় লেখা থাকে এখন কোন ভাষায় লেখা হচ্ছে। আবার ক্লিক করলে ইংরেজি। দরকার হলে বাংলা কিবোর্ডও নিজে থেকে চালু হয়।",
    "The button always shows which language you are typing; click again for English. It turns the Bangla keyboard on by itself if needed.",
);
pub const SWITCH_OR_KEYBOARD: T = t("অথবা কিবোর্ড দিয়ে:", "Or with the keyboard:");
pub const LESSON_CHOOSE: T = t(
    "শব্দের তালিকা (ঠিক শব্দটিতে ক্লিক করুন):",
    "The word list (click the right word):",
);
pub const LESSON_PICK_HINT: T = t(
    "প্রায় হয়ে গেছে! ওপরের তালিকায় «{0}» শব্দটিতে ক্লিক করুন।",
    "Almost there! Click «{0}» in the list above.",
);
pub const OPT_ENGLISH_DIGITS: T = t(
    "সংখ্যা ইংরেজিতে লিখুন (123, ১২৩ নয়)",
    "Type numbers in English (123, not ১২৩)",
);
pub const OPT_ENGLISH_DIGITS_DESC: T = t(
    "ফোন নম্বর, ওটিপি কোড আর অনেক ফর্মে ইংরেজি সংখ্যা লাগে। চালু করলে বাংলা লেখার সময়ও 1 2 3 চাপলে 1 2 3-ই আসবে।",
    "Phone numbers, OTP codes and many forms need English digits. When on, 1 2 3 stay 1 2 3 while typing Bangla.",
);
pub const CONFIG_DAMAGED: T = t(
    "আপনার সেটিংসের ফাইলটি নষ্ট হয়ে গিয়েছিল, তাই সাধারণ সেটিংস দিয়ে আবার শুরু হয়েছে। দরকার হলে সেটিংসগুলো আবার বেছে নিন। পুরোনো ফাইলটি রাখা আছে: {0}",
    "Your settings file was damaged, so Avro started again with the normal settings. Please choose your settings again if needed. The old file was kept: {0}",
);
pub const HOME_CONVERT_TITLE: T = t(
    "কারও পাঠানো লেখা «Avwg evsjvq»-এর মতো অদ্ভুত দেখাচ্ছে?",
    "Someone's text looks like «Avwg evsjvq»?",
);
pub const HOME_CONVERT_DESC: T = t(
    "পুরোনো বিজয় (SutonnyMJ) ফন্টে লেখা অন্য জায়গায় এভাবে দেখায়। এক ক্লিকে পড়ার মতো বাংলা করে নিন।",
    "Text written with the old Bijoy (SutonnyMJ) fonts looks like this elsewhere. Turn it into readable Bangla in one click.",
);
pub const HOME_CONVERT_BUTTON: T = t("লেখা ঠিক করুন", "Fix the text");
pub const CONVERT_TITLE: T = t("পুরোনো বিজয় লেখা ঠিক করুন", "Fix old Bijoy text");
pub const CONVERT_INTRO: T = t(
    "লেখাটি কপি করে নিচের «লেখা বসান» বোতাম চাপুন। ঠিক করা বাংলা নিচে দেখাবে; «কপি করুন» চেপে যেখানে দরকার সেখানে বসান।",
    "Copy the text, then press «Paste text» below. The fixed Bangla appears underneath; press «Copy» and paste it where you need it.",
);
pub const CONVERT_PLACEHOLDER: T = t("এখানে লেখা বসান (Ctrl + V)", "Put the text here (Ctrl + V)");
pub const CONVERT_PASTE: T = t("লেখা বসান", "Paste text");
pub const CONVERT_CLEAR: T = t("মুছে ফেলুন", "Clear");
pub const CONVERT_DIRECTION: T = t("কী করবেন", "What to do");
pub const CONVERT_TO_UNICODE: T = t("বিজয় → সাধারণ বাংলা", "Bijoy → normal Bangla");
pub const CONVERT_TO_UNICODE_DESC: T = t(
    "অদ্ভুত অক্ষরে লেখা (যেমন Avwg evsjvq) পড়ার মতো বাংলা হবে: আমি বাংলায়।",
    "Strange letters (such as Avwg evsjvq) become readable Bangla: আমি বাংলায়.",
);
pub const CONVERT_TO_BIJOY: T = t("সাধারণ বাংলা → বিজয়", "Normal Bangla → Bijoy");
pub const CONVERT_TO_BIJOY_DESC: T = t(
    "শুধু যদি কেউ SutonnyMJ-এর মতো পুরোনো ফন্টে লেখা চায়।",
    "Only if someone needs the text in an old font such as SutonnyMJ.",
);
pub const CONVERT_RESULT: T = t("ফলাফল", "Result");
pub const CONVERT_EMPTY: T = t(
    "ওপরে লেখা বসালে এখানে দেখাবে।",
    "Put text above and it appears here.",
);
pub const CONVERT_COPY: T = t("কপি করুন", "Copy");
pub const CONVERT_COPIED: T = t(
    "কপি হয়েছে। এখন যেখানে দরকার সেখানে Ctrl + V চেপে বসান।",
    "Copied. Now press Ctrl + V where you need it.",
);
pub const CONVERT_BIJOY_NOTE: T = t(
    "এই লেখা শুধু SutonnyMJ-এর মতো বিজয় ফন্টেই ঠিকমতো দেখাবে।",
    "This text only shows correctly in a Bijoy font such as SutonnyMJ.",
);
pub const IMPORT_TITLE: T = t(
    "আগের অভ্র কিবোর্ড থেকে আপনার শব্দ আনুন",
    "Bring your words from the old Avro Keyboard",
);
pub const IMPORT_DESC: T = t(
    "এই কম্পিউটারে আগের অভ্র কিবোর্ডে আপনি যে শব্দগুলো যোগ করেছিলেন, আর তালিকা থেকে যেগুলো বেছে নিতেন, সেগুলো এখানে আনা যায়। আগের অভ্রর কিছুই বদলাবে না।",
    "The words you added to the old Avro Keyboard on this computer, and the suggestions you used to pick, can be brought here. Nothing in the old Avro changes.",
);
pub const IMPORT_BUTTON: T = t("শব্দগুলো আনুন", "Bring the words");
pub const IMPORT_BUSY: T = t("আনা হচ্ছে…", "Bringing them…");
pub const IMPORT_DONE: T = t(
    "আনা হয়েছে: {0}টি নতুন শব্দ আর {1}টি বেছে নেওয়া শব্দ।",
    "Done: {0} new words and {1} remembered choices.",
);
pub const IMPORT_FAILED: T = t(
    "আগের অভ্রর শব্দগুলো আনা গেল না।",
    "The old Avro's words could not be brought in.",
);
pub const SWITCH_OR_KEY: T = t("অথবা এই চাবি:", "Or this key:");
pub const SWITCH_HOLD_HINT: T = t(
    "প্রথম চাবিটি চেপে ধরে রেখে দ্বিতীয়টি একবার চাপুন।",
    "Hold down the first key, then press the second one once.",
);

// ---------------------------------------------------------------- lessons

pub const LEARN_LESSONS: T = t("ধাপে ধাপে পাঠ", "Lessons");
pub const LEARN_FREE: T = t("নিজের মতো লিখুন", "Free typing");
pub const LESSON_OF: T = t("পাঠ {0}/{1}", "Lesson {0} of {1}");
pub const LESSON_TYPE_THIS: T = t("এই ইংরেজি অক্ষরগুলো লিখুন:", "Type these English letters:");
pub const LESSON_INPUT_LABEL: T = t("এখানে লিখুন", "Type here");
pub const LESSON_RESULT: T = t("বাংলায় হলো:", "In Bangla:");
pub const LESSON_CORRECT: T = t("সঠিক হয়েছে!", "Correct!");
pub const LESSON_CORRECT_NEXT: T = t(
    "দারুণ! এবার «পরের পাঠ» চাপুন।",
    "Well done! Now press “Next lesson”.",
);
pub const LESSON_NOT_YET: T = t(
    "এখনো মেলেনি। ওপরের অক্ষরগুলোর সাথে মিলিয়ে দেখুন: ছোট হাতের আর বড় হাতের অক্ষর আলাদা।",
    "Not yet. Compare with the letters above: small and capital letters are different.",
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

pub const PICTURE_TITLE: T = t(
    "«{0}» কিবোর্ডে কোন চাবিতে কোন অক্ষর",
    "Where the letters are on the {0} keyboard",
);
pub const PICTURE_HOW: T = t(
    "প্রতিটি চাবির নিচের বাংলা অক্ষরটি চাবি চাপলেই আসে। ওপরের ডান দিকের বাংলা অক্ষরটির জন্য Shift চেপে ধরে চাবিটি চাপুন।",
    "The Bangla letter at the bottom of a key comes when you press it. For the Bangla letter at the top right, hold Shift and press the key.",
);

// ---------------------------------------------------------------- confirmations, about

pub const RESTORE_CONFIRM: T = t(
    "লেখার সব সেটিংস শুরুর মতো হয়ে যাবে। আপনি কি নিশ্চিত?",
    "All typing settings will go back to the recommended ones. Are you sure?",
);
pub const RESTORE_YES: T = t("হ্যাঁ, শুরুর মতো করুন", "Yes, go back");
pub const RESTORE_NO: T = t("না, যেমন আছে থাক", "No, keep mine");
pub const ABOUT_HEADING: T = t("অভ্র সম্পর্কে ও আপডেট", "About and updates");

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
