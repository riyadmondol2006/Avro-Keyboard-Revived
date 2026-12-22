# Changelog

## 1.2.0

### New look
- **Floating bar (Windows), drawn again from nothing.** One switch with both languages on it, বাংলা and
  English, so it says what is on and what a click gives. Smooth edges, a soft shadow, and nothing else on it
  except a gear for the menu. It now sits at the top of the screen, where the original Avro had it, unless you
  drag it somewhere else. Amber labels appear only when they matter: **Caps Lock** (a click turns it off) and
  **বিজয়** while old Bijoy text is on. Its menu follows the text size you chose.
- **Suggestion list and the বাংলা / English sign** in the same style.
- **Settings window:** quiet and tidy. A light sidebar, one white group for each subject, one short line where
  there used to be a paragraph, and no more boxes inside boxes. Rarely used settings are behind one row. The
  typing rules have their own page.

### Keys, as in the original Avro (Windows)
- **F12 gives Bangla from any program**, also while the English keyboard is on. Before, it only worked after
  choosing the Bangla keyboard first.
- **Shift + F12** switches between normal (Unicode) Bangla and old Bijoy (ANSI) text while you type Bangla, and
  shows a sign saying which one it is.
- Choose any key from **F1 to F12**, Ctrl + Space or Ctrl + Alt + B in **Typing style**.
- Holding the key down no longer switches back and forth.
- The keys keep working when the bar is hidden.

### Fixed
- The bar could say বাংলা while the computer typed English letters, on computers that also have Windows' own
  Bangla (India) keyboard. Avro itself now tells the bar whether it is on, and the bar tries every way of
  switching until it really is.
- The message about hiding the bar named a page that does not exist.
- On small laptop screens (1366 × 768) the taskbar covered the bottom of the settings window. It is lower now,
  and fills the screen when it would not fit.

## 1.1.0

### New
- **Floating বাংলা / English bar (Windows), on by default** — the classic Avro Top Bar, rebuilt. One big
  button always shows which language you are typing and switches with one click; it turns the Avro
  keyboard on by itself if another keyboard is active. It also shows the typing style (with a menu to
  change it) and has a settings button. Drag it anywhere and it stays there; make it smaller or hide it
  from its menu or from **Look**. It never takes the keyboard focus from the program you type in, hides
  over full-screen videos and games, follows the text size and high-contrast settings, warns when Caps
  Lock is on (it changes the Bangla letters), and shows a one-time hint where to click. It starts with
  Windows; **Look** has a switch to turn that off.
- **Fix old Bijoy text:** text written with the old Bijoy fonts (SutonnyMJ) shows up as `Avwg evsjvq`
  anywhere else. Paste it into the new page (from **Home** or **Help**) and get আমি বাংলায় back — or
  the other way round, for people who must send Bijoy text.
- **Bring your words from the old Avro Keyboard** (Windows): **My words** finds the original Avro on the
  computer and brings in the words you added and the suggestions you used to pick.
- **Numbers in English** (Typing page): for phone numbers, OTP codes and forms that do not accept ১২৩.
- **Today's date in Bangla:** type `tarikh` and the suggestions include today's date, e.g.
  ২০ ডিসেম্বর ২০২৬ and ৫ পৌষ ১৪৩৩ বঙ্গাব্দ (Bangladesh calendar).
- **Windows 7 and 8**, and **32-bit Windows**: one installer for Windows 7 SP1 to Windows 11, 32-bit and
  64-bit. On Windows 7, Bangla text uses the Vrinda font when Nirmala UI is not installed.
- **A friendlier settings window:** a new home page that says in one sentence whether Bangla typing is
  ready, with one big button to fix it; the switching keys drawn as real keys; six clear pages; ten short
  typing lessons with a ✓ when you get it right — including how to pick the right word from the
  suggestion list; pictures of the fixed keyboards (kept behind one button for people who know one);
  plainer Bangla everywhere; turning on old Bijoy output asks first.
- **Simpler installer:** Install → Finish. Uninstalling also removes Bangla from your keyboard list.

### Faster and lighter
- The settings window uses about a seventh of the memory (about 30 MB instead of 230 MB) and almost no
  CPU: it now draws with the processor instead of starting the graphics card.
- Typing: suggestions take under a millisecond per key; the word list's search uses less memory;
  remembered choices load on the first key press instead of when a program starts; the built-in
  autocorrect list is shared instead of copied.
- The input method applies changes from the settings window and the floating bar at once, and moving the
  bar never interrupts a word you are typing.

### Fixed
- **Updates:** a failed or interrupted update can no longer leave the computer without the program, old
  downloads are cleaned up, and laptops on battery get updates too.
- **Settings are never lost:** a damaged settings file is kept aside (and you are told) instead of being
  replaced by defaults; the Linux and Mac menus and the floating bar change only the one setting instead
  of saving an old copy over newer ones; a word list that cannot be read is never replaced by an empty
  one.
- **Windows typing:** fast typing keeps every word and space in order; the বাংলা / English sign appears
  only in the program you are typing in (not in every open program); password boxes are left alone;
  English mode always types English letters, even when Windows puts one of its own Bangla layouts
  underneath; a word is no longer lost when a program refuses an edit; the taskbar button's menu opens;
  the suggestion window is larger on Windows 7.
- **Typing everywhere:** turning off "fix common misspellings" now really turns it off; looking through
  the suggestions no longer remembers a choice you did not make; Backspace after the number-pad dot
  removes it.
- **Linux:** fixed keyboards no longer swallow keys they have no Bangla letter for (such as the number
  pad), Right Alt no longer gets stuck after switching windows, and password fields are left alone.
- Saving remembered choices no longer rewrites choices made in other programs at the same time.
- The settings window no longer undoes changes made from the floating bar while it is open.

## 1.0.1

### Fixed
- Update checks no longer fail when many people share one internet address (common with mobile and
  home internet): the version information is now read from the release's own `latest.json` file instead
  of the rate-limited GitHub API.

## 1.0.0

The first release of **Avro Keyboard Revived** — a cross-platform rewrite of Avro Keyboard in Rust.

### New
- Runs on **Windows 10/11, macOS 11+ (Apple Silicon and Intel) and Linux (IBus)**.
- **Windows:** a real Text Services Framework input method instead of a keyboard hook. Text is no longer
  garbled in Chrome/Edge/Facebook, Word no longer freezes and Excel no longer loses text. Works with
  security software that blocks keyboard hooks.
- **Linux:** a native IBus engine for GNOME, KDE, Xfce and others, on X11 and Wayland.
- **macOS:** a native input method with its own large suggestion window.
- **Easy for everyone:** Bangla interface by default, adjustable text size, high-contrast mode, a welcome
  guide, a practice box, a printable cheat sheet, and a big বাংলা / English sign when the mode changes.
- One Bangla/English mode shared by all apps; choose the switch key (F12, Ctrl+Space, Ctrl+Alt+B).
- **Automatic updates**, on by default, verified with an Ed25519 signature before installing.
- Your own autocorrect words are kept in a separate file and survive upgrades; "Forget my choices" really
  forgets.

### Kept from Avro Keyboard
- Avro Phonetic, ported rule by rule from the original source, with the 160,000-word suggestion
  dictionary, autocorrect, suffixes, abbreviations and remembered choices.
- Fixed layouts: Probhat, National (Jatiya), Bornona, Munir Optima, Avro Easy — with old-style reph,
  automatic vowel forming and the chandrabindu fix.
- Optional Bijoy (ANSI) output for SutonnyMJ-style fonts.
