# Changelog

## 1.1.0

### New
- **Floating বাংলা / English bar (Windows), on by default** — the classic Avro Top Bar, rebuilt. One big
  button always shows which language you are typing and switches with one click; it turns the Avro
  keyboard on by itself if another keyboard is active. It also shows the typing style (with a menu to
  change it) and has a settings button. Drag it anywhere and it stays there; make it smaller or hide it
  from its menu or from **Look**. It never takes the keyboard focus from the program you type in, hides
  over full-screen videos and games, and follows the text size and high-contrast settings.
- **Windows 7 and 8**, and **32-bit Windows**: one installer for Windows 7 SP1 to Windows 11, 32-bit and
  64-bit. On Windows 7, Bangla text uses the Vrinda font when Nirmala UI is not installed.
- **A friendlier settings window:** a new home page that says in one sentence whether Bangla typing is
  ready, with one big button to fix it; the switching keys drawn as real keys; six clear pages; nine short
  typing lessons with a ✓ when you get it right; pictures of the fixed keyboards; plainer Bangla
  everywhere.

### Faster and lighter
- The settings window uses about a seventh of the memory (about 30 MB instead of 230 MB) and almost no
  CPU: it now draws with the processor instead of starting the graphics card.
- Typing: suggestions take under a millisecond per key; the word list's search uses less memory;
  remembered choices load on the first key press instead of when a program starts; the built-in
  autocorrect list is shared instead of copied.
- The input method applies changes from the settings window and the floating bar at once, and moving the
  bar never interrupts a word you are typing.

### Fixed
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
