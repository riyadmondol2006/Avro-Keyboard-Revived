<p align="center">
  <img src="assets/logo/banner.png" alt="Avro Keyboard Revived" width="560">
</p>

<p align="center">
  <b>Easy Bangla typing for Windows, macOS and Linux.</b><br>
  সহজে বাংলা লিখুন — উইন্ডোজ, ম্যাক আর লিনাক্সে।
</p>

<p align="center">
  <a href="https://github.com/riyadmondol2006/Avro-Keyboard-Revived/releases/latest"><b>⬇ Download the latest version</b></a>
</p>

---

**Avro Keyboard Revived** is a modern, cross-platform rewrite of the much-loved
[Avro Keyboard](https://github.com/mugli/Avro-Keyboard) in Rust. Type Bangla the
way millions already do — with **Avro Phonetic** (`amar sonar bangla` →
আমার সোনার বাংলা) or with a fixed keyboard layout — on every computer you use.

## Install

| Your computer | Download | Then |
|---|---|---|
| **Windows 7, 8, 10, 11** (32 & 64-bit) | `…-windows-setup.exe` | Double-click, press **Next** until it finishes. |
| **Mac** (Apple Silicon & Intel, macOS 11+) | `…-macos-universal.dmg` | Drag the app to **Applications** and open it once. |
| **Ubuntu / Debian / Mint** | `…_amd64.deb` | Double-click to install. |
| **Fedora / openSUSE** | `…x86_64.rpm` | Double-click to install. |
| **Other Linux** | `…-linux-x86_64.tar.gz` | Extract and run `sudo ./install.sh`. |

All files are on the [releases page](https://github.com/riyadmondol2006/Avro-Keyboard-Revived/releases/latest).
After installing, open **Avro Keyboard Revived**: a short welcome guide turns on
Bangla typing and lets you practise.

**Switch between Bangla and English**

* **Windows:** click the big **বাংলা / English** button on the floating bar (bottom right, above the clock). It turns on the Bangla keyboard by itself if needed. **F12** also switches. (Or press **Windows + Space**, Windows 7: left **Alt + Shift**, to choose *Bangla* the usual way.)
* **Mac:** **Control + Space** or the 🌐 Globe key.
* **Linux (GNOME):** **Super + Space** (IBus).

## What's new compared to the original Avro Keyboard

The rewrite was shaped by what people actually complained about (GitHub issues, Microsoft Q&A,
OpenBangla / iAvro / ibus-avro reports):

| Problem people had | What Revived does |
|---|---|
| Garbled or out-of-order letters in Chrome, Edge, Facebook/Messenger; broken by "keyboard protection" in security software | On Windows it is a real **Text Services Framework input method**, not a keyboard hook. The word being typed is a proper composition; no fake Backspaces are ever sent. |
| Word "Not Responding" when typing fast, Excel deleting text | Same fix: text is inserted by Windows' own input method framework. |
| Windows only | **Windows 7–11 (32 & 64-bit), macOS (native InputMethodKit) and Linux (native IBus engine)** from one Rust code base. |
| Mode switches per window, gets "stuck" in the wrong language | One Bangla/English mode shared by all apps, a big **বাংলা / English** sign when it changes, and an অ/A button on the taskbar. |
| Hard to see which language is on; switching needs a key you must remember | The classic Top Bar, rebuilt as a **floating bar** (Windows, on by default): one big বাংলা / English button that also turns the Bangla keyboard on, the typing style, settings. Drag it anywhere and it stays there; it never steals the keyboard focus, hides over full-screen videos and games, follows the text size and high-contrast settings, and can be made smaller or hidden. |
| On Linux, the word vanishes when you click elsewhere; the space ends up before the word | Text is committed on focus loss, and the word and the space are committed together. |
| Old, tiny, hard-to-read interface | Big, clear windows with a **Bangla interface by default**, adjustable text size, high-contrast mode, a welcome guide, a practice box and a printable cheat sheet. |
| No updates for years, manual downloads | **Automatic, signed updates** (Ed25519-signed checksums), on by default, can be turned off. |
| Lost my own autocorrect words after upgrading | Your words live in their own file and are never overwritten, and **My words** can bring in the words from the original Avro Keyboard on the same PC. |
| Text from old SutonnyMJ/Bijoy documents shows as `Avwg evsjvq` | **Fix old Bijoy text** turns it into normal Bangla (and back) with paste and copy. |
| Phone numbers and OTP codes come out as ১২৩ | An option types numbers in English while you type Bangla. |

Everything that made Avro great stays: the same Avro Phonetic rules (ported line by
line from the original Delphi source), the 160,000-word suggestion dictionary,
autocorrect, remembered choices, and the classic fixed layouts — **Probhat,
National (Jatiya), Bornona, Munir Optima, Avro Easy** — including old-style reph and
automatic vowel forming.

## For developers

```
crates/
  avro-core/          the typing engine (phonetic, dictionary, layouts, Bijoy) — platform independent
  avro-shared/        config file, user data, logging
  avro-ibus/          Linux: IBus engine (pure Rust, zbus)
  avro-tsf/           Windows: Text Services Framework input method (COM DLL)
  avro-imk/           macOS: InputMethodKit input method
  avro-app/           settings app, welcome guide, practice box, auto-updater
  avro-release-tool/  release signing
packaging/            Windows installer (Inno Setup), macOS bundle/DMG, Linux deb/rpm
tests/ibus/           IBus integration test (runs a private ibus-daemon)
tools/                data conversion and logo generation scripts
```

```bash
cargo test --workspace                       # unit tests (engine, config, updater, ...)
cargo build -p avro-ibus && tests/ibus/run.sh   # Linux end-to-end IBus test
cargo run -p avro-app                        # settings app
```

Releases are built by GitHub Actions (`.github/workflows/release.yml`) when a `v*` tag
is pushed: Windows installer, universal macOS app, `.deb`, `.rpm` and `.tar.gz`, plus
`SHA256SUMS.txt` signed with the release key (`UPDATE_SIGNING_KEY` secret).

The original Delphi source code of Avro Keyboard is preserved in the git history at
the tag `legacy-delphi`.

## Credits and license

Avro Keyboard was created by Mehdi Hasan Khan and OmicronLab, and released as open source
under the Mozilla Public License 2.0. Avro Keyboard Revived continues that work and is also
licensed under the **[Mozilla Public License 2.0](LICENSE.txt)**. The bundled Noto Sans and
Noto Sans Bengali fonts are licensed under the SIL Open Font License 1.1.
