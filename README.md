<p align="center">
  <img src="assets/logo/banner.png" alt="Avro Keyboard Revived" width="520">
</p>

<h3 align="center">Type Bangla on Windows, macOS and Linux</h3>
<p align="center">যেভাবে বলেন, সেভাবেই লিখুন: <code>ami banglay likhi</code> → আমি বাংলায় লিখি</p>

<p align="center">
  <a href="https://github.com/riyadmondol2006/Avro-Keyboard-Revived/releases/latest"><img alt="Latest version" src="https://img.shields.io/github/v/release/riyadmondol2006/Avro-Keyboard-Revived?label=download&color=0B7A55"></a>
  <a href="https://github.com/riyadmondol2006/Avro-Keyboard-Revived/actions/workflows/ci.yml"><img alt="Tests" src="https://img.shields.io/github/actions/workflow/status/riyadmondol2006/Avro-Keyboard-Revived/ci.yml?branch=master&label=tests"></a>
  <a href="LICENSE.txt"><img alt="License: MPL 2.0" src="https://img.shields.io/badge/license-MPL%202.0-3E4A46"></a>
</p>

<p align="center">
  <img src="assets/screenshots/home.png" alt="The home page: Bangla typing is ready, and how to switch between Bangla and English" width="720">
</p>

Avro Keyboard Revived is a new version of [Avro Keyboard](https://github.com/mugli/Avro-Keyboard), the
free Bangla keyboard that millions of people learned to type with. The typing rules are the same, taken line by
line from the original. Everything around them is new and written in Rust: a real input method on each
system, large and clear windows, and updates that install by themselves.

**[বাংলায় পড়ুন ↓](#বাংলায়)**

## Download

| Your computer | File | Then |
|---|---|---|
| **Windows 7, 8, 10, 11** (32 or 64-bit) | `…-windows-setup.exe` | Double-click it and press **Install**. |
| **Mac** (macOS 11 or newer) | `…-macos-universal.dmg` | Drag the app to **Applications**, then open it once. |
| **Ubuntu, Debian, Linux Mint** | `…_amd64.deb` | Double-click it. |
| **Fedora, openSUSE** | `….x86_64.rpm` | Double-click it. |
| **Other Linux** | `…-linux-x86_64.tar.gz` | Extract it and run `sudo ./install.sh`. |

Get the file from the **[latest release](https://github.com/riyadmondol2006/Avro-Keyboard-Revived/releases/latest)**.
Then open *Avro Keyboard Revived*: a short guide turns Bangla typing on and lets you try it.

<details>
<summary><b>Windows says “Windows protected your PC”</b></summary>

The installer is not signed with a paid certificate yet, so Windows does not know it. Click **More info**, then
**Run anyway**.
</details>

<details>
<summary><b>macOS says the app “cannot be opened”</b></summary>

The app is not notarized by Apple yet. Open **System Settings → Privacy & Security**, scroll down and click
**Open Anyway**. You may have to log out and in once before *Avro Keyboard Revived* appears in your input
sources.
</details>

## Switch between Bangla and English

On Windows a small bar sits at the top of the screen. Click **বাংলা** or **English** on it, or press **F12** in
any program. Both work while another keyboard is active, too: Avro turns itself on.

<p align="center"><img src="assets/screenshots/bar.png" alt="The floating bar, set to Bangla and set to English" width="560"></p>

| Windows | |
|---|---|
| **F12** | Bangla ↔ English, from any program. Can be any key from F1 to F12, Ctrl + Space or Ctrl + Alt + B. |
| **Shift + F12** | Normal (Unicode) Bangla ↔ old Bijoy (ANSI) text, while typing Bangla. |
| **Tab**, **↑**, **↓** | Another word in the list of suggestions. **Space** or **Enter** types it. |

F12, Shift + F12 and Tab are the keys the original Avro used. Its Ctrl + F7 (spell checker) is not here, because
there is no spell checker yet.

On a **Mac**, press **Control + Space** or the 🌐 key. On **Linux** with GNOME, press **Super + Space**.

## What it does

- **Avro Phonetic.** Write the sound in English letters and get Bangla, with suggestions from 160,000 words,
  autocorrect, and a memory for the words you pick.
- **Fixed keyboards** for people who know one: Probhat, National (Jatiya), Munir Optima, Bornona, Avro Easy.
- **Easy to see.** Everything is in Bangla or English, in four text sizes, with a white-on-black mode for weak
  eyesight.
- **Ten short lessons** for people who have never typed Bangla, and the typing rules on one page to print.
- **Repairs old Bijoy text.** Paste `Avwg evsjvq` and copy আমি বাংলায়, or the other way round.
- **Your own words.** Make `bd` write বাংলাদেশ. Words from the original Avro on the same computer can be
  brought over.
- **Updates itself.** Each update is checked against the project's signature first. You can turn this off.
- **Light.** The bar uses about 16 MB of memory on Windows, and no processor time while it waits.

<table>
  <tr>
    <td width="50%"><img src="assets/screenshots/learn.png" alt="A typing lesson"></td>
    <td width="50%"><img src="assets/screenshots/look.png" alt="Language and text size"></td>
  </tr>
</table>

## Why a new version

The original types by watching the keyboard, deleting letters and typing them again. Modern programs and
security software trip over that. This version is a proper input method on every system (Text Services Framework on
Windows, InputMethodKit on macOS, IBus on Linux), which fixes the complaints people have had for years:

- letters out of order in Chrome, Facebook and Messenger
- Word that stops responding, Excel that deletes text
- on Linux, a word that disappears when you click somewhere else
- nothing for Mac and Linux in the same program

## Privacy

What you type stays on your computer. The program goes online for one thing: to ask GitHub whether there is a new
version. The words you add and pick are kept in plain files in your own user folder.

## বাংলায়

**অভ্র কিবোর্ড রিভাইভড** দিয়ে উইন্ডোজ, ম্যাক আর লিনাক্সে সহজে বাংলা লেখা যায়। ইংরেজি অক্ষরে উচ্চারণ লিখলেই
বাংলা হয়ে যায়।

1. ওপরের [তালিকা](#download) থেকে আপনার কম্পিউটারের ফাইলটি নামিয়ে ইনস্টল করুন। উইন্ডোজে নীল রঙের “Windows
   protected your PC” লেখা এলে **More info**, তারপর **Run anyway** চাপুন।
2. **Avro Keyboard Revived** খুলুন। ছোট একটি পরিচিতি ধাপে ধাপে বাংলা লেখা চালু করে দেবে।
3. বাংলা আর ইংরেজি বদলাতে **F12** চাপুন, অথবা পর্দার ওপরের ছোট বারে **বাংলা** বা **English**-এ ক্লিক করুন।

লেখা ছোট মনে হলে **দেখতে কেমন** পাতায় বড় করে নিন। কোনো সমস্যা হলে
[এখানে জানান](https://github.com/riyadmondol2006/Avro-Keyboard-Revived/issues), বাংলাতেই লিখতে পারেন।

## For developers

```bash
cargo test --workspace                          # engine, settings, updater, every page
cargo run -p avro-app                           # the settings window
cargo build -p avro-ibus && tests/ibus/run.sh   # Linux: types into a private IBus
```

| Crate | |
|---|---|
| [`avro-core`](crates/avro-core) | The typing engine: phonetic rules, dictionary, fixed keyboards, Bijoy. No system code. |
| [`avro-shared`](crates/avro-shared) | Settings file, the user's words, logs. |
| [`avro-tsf`](crates/avro-tsf) | Windows input method (a COM DLL) and the floating bar. |
| [`avro-imk`](crates/avro-imk) | macOS input method. |
| [`avro-ibus`](crates/avro-ibus) | Linux input method for IBus. |
| [`avro-app`](crates/avro-app) | Settings window ([iced](https://iced.rs)), lessons, updater. |
| [`avro-release-tool`](crates/avro-release-tool) | Signs releases. |

The CI types into Notepad on a real Windows desktop, clicks the bar, presses F12, and does the same with IBus on
Linux. Pushing a tag such as `v1.2.0` builds, signs and publishes the installers
([release.yml](.github/workflows/release.yml)). The Delphi source of the original is in the git history under the tag
[`legacy-delphi`](https://github.com/riyadmondol2006/Avro-Keyboard-Revived/tree/legacy-delphi).

Bug reports and fixes are welcome. For a typing problem, say what you typed, what you expected and which program you were in.

## Credits and license

Avro Keyboard was made by Mehdi Hasan Khan and [OmicronLab](https://www.omicronlab.com/), who released it as open
source. This project continues it under the same [Mozilla Public License 2.0](LICENSE.txt). The Noto fonts inside are
under the SIL Open Font License 1.1.
