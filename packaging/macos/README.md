# macOS packaging

```
Avro Keyboard Revived.app                      main app (crates/avro-app): settings,
├── Contents/MacOS/AvroKeyboardRevived         welcome guide, practice box, updates
├── Contents/Resources/AppIcon.icns
└── Contents/Resources/AvroRevivedInput.app    the input method (crates/avro-imk)
    ├── Contents/MacOS/AvroRevivedInput
    ├── Contents/Resources/MenuIcon.tiff       menu bar icon (template image)
    └── Contents/Resources/AppIcon.icns
```

| File | What it is |
|---|---|
| `app-Info.plist` | Info.plist template of the main app (`@VERSION@` is filled in) |
| `input-method-Info.plist` | Info.plist template of the input method bundle |
| `MenuIcon.tiff` | 16 pt menu bar icon (16 px @72 dpi + 32 px @144 dpi), made from `assets/logo/symbolic.svg` |
| `make-app.sh` | assembles, ad-hoc signs and packages the app |

## Building (CI)

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
export MACOSX_DEPLOYMENT_TARGET=11.0
for t in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release --locked --target "$t" -p avro-imk --features objc-exceptions
  cargo build --release --locked --target "$t" -p avro-app
done
mkdir -p dist
lipo -create -output dist/AvroRevivedInput \
  target/aarch64-apple-darwin/release/AvroRevivedInput \
  target/x86_64-apple-darwin/release/AvroRevivedInput
lipo -create -output dist/avro-keyboard-revived \
  target/aarch64-apple-darwin/release/avro-keyboard-revived \
  target/x86_64-apple-darwin/release/avro-keyboard-revived
packaging/macos/make-app.sh "$VERSION" dist/avro-keyboard-revived dist/AvroRevivedInput dist
```

This produces `dist/AvroKeyboardRevived-<version>-macos-universal.dmg` (drag
to Applications) and `dist/AvroKeyboardRevived-<version>-macos-universal.app.tar.gz`
(used by the automatic updater).

`--features objc-exceptions` makes the input method catch Objective-C
exceptions raised by client applications instead of crashing. It compiles a
tiny Objective-C helper with clang, which every macOS machine has; it is off
by default only so that `cargo check --target *-apple-darwin` also works
when cross-checking from Linux.

## Installing the input method

macOS loads input methods only from `~/Library/Input Methods` or
`/Library/Input Methods`. The settings app installs it by running

```sh
"/Applications/Avro Keyboard Revived.app/Contents/Resources/AvroRevivedInput.app/Contents/MacOS/AvroRevivedInput" --install
```

which copies the bundle to `~/Library/Input Methods/AvroRevivedInput.app`
(replacing an older copy and stopping its running process), removes the
download quarantine, registers it with Text Input Sources, then enables and
selects it. It prints one line, `ok` or `error: <reason>`, and exits 0 or 1.
The same binary also understands `--uninstall`, `--status` (prints `ready`,
`needs-enabling` or `not-installed`) and `--version`. Without arguments it
runs as the input method; macOS starts it that way.

### Things users may have to do

* **Log out and back in after the first install.** macOS sometimes does not
  pick up a newly installed input method until the next login. Apple DTS
  confirmed there is no supported way around it. `--install` reports
  `error: macOS did not list the input method yet; …` in that case. Run it
  again after logging back in.
* **"Open Anyway" for unsigned builds.** The app is only ad-hoc signed (not
  notarized). On first launch macOS refuses to open it. Open
  System Settings → Privacy & Security and click **Open Anyway** (or
  right-click the app → Open). The installed input method copy has its
  quarantine removed by `--install`, so it needs no extra step.
* Switch between Bangla and English with the input source menu in the menu
  bar, Control-Space, or the 🌐 (Globe) key. The input method's own menu also
  has a Bangla/English toggle for typing English without leaving it.

## Logs

`~/Library/Application Support/Avro Keyboard Revived/logs/input-method.log`
(set `AVRO_REVIVED_DEBUG=1` for more detail, `AVRO_REVIVED_LOG_STDERR=1` to
also log to stderr).

## Regenerating `MenuIcon.tiff`

```sh
sed 's/viewBox="0 0 1024 1024" width="1024" height="1024"/viewBox="-60 -42 1144 1144" width="1144" height="1144"/' \
  assets/logo/symbolic.svg > /tmp/menu.svg
for s in 16:72 32:144; do
  magick -background none -density 300 /tmp/menu.svg -resize ${s%:*}x${s%:*} \
    -alpha on -channel RGB -fill black -colorize 100 +channel \
    -units PixelsPerInch -density ${s#*:} /tmp/menu-${s%:*}.tif
done
magick /tmp/menu-16.tif /tmp/menu-32.tif -compress lzw packaging/macos/MenuIcon.tiff
```

(The view box is widened because the glyph extends past the original one.)
