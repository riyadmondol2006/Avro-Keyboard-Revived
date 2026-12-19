# Changelog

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
