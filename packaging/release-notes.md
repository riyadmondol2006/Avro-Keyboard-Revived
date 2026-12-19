## Download — which file do I need?

| Your computer | Download this file | Then |
|---|---|---|
| **Windows 7, 8, 10, 11** (32-bit or 64-bit) | `AvroKeyboardRevived-@VERSION@-windows-setup.exe` | Double-click it and press **Next** until it finishes. |
| **Mac** (Apple Silicon or Intel, macOS 11+) | `AvroKeyboardRevived-@VERSION@-macos-universal.dmg` | Open it, drag the app into **Applications**, then open the app once. |
| **Ubuntu / Debian / Linux Mint** | `avro-keyboard-revived_@VERSION@-1_amd64.deb` | Double-click it to install (or `sudo apt install ./avro-keyboard-revived_@VERSION@-1_amd64.deb`). |
| **Fedora / openSUSE** | `avro-keyboard-revived-@VERSION@-1.x86_64.rpm` | Double-click it to install (or `sudo dnf install ./avro-keyboard-revived-@VERSION@-1.x86_64.rpm`). |
| **Other Linux** | `avro-keyboard-revived-@VERSION@-linux-x86_64.tar.gz` | Extract it and run `sudo ./install.sh`. |

After installing, open **Avro Keyboard Revived** — a short welcome guide turns on Bangla typing and lets you practise.

**Switching between Bangla and English**
- Windows 8/10/11: press **Windows + Space** once to choose *Bangla*; on Windows 7 press the left **Alt + Shift**. Then **F12** switches Bangla ↔ English.
- Mac: **Control + Space** or the 🌐 Globe key.
- Linux (GNOME): **Super (Windows key) + Space**.

Updates install automatically (you can turn this off in Settings → Updates). Every update is checked against the project's signing key before it is installed.

> **Mac note:** this build is not notarized by Apple yet. The first time, macOS may say it "cannot be opened". Open **System Settings → Privacy & Security**, scroll down and click **Open Anyway**. You may need to log out and back in once before *Avro Keyboard Revived* appears in your input sources.

`SHA256SUMS.txt` lists the checksum of every file; `SHA256SUMS.txt.sig` is its Ed25519 signature.

