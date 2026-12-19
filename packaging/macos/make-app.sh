#!/usr/bin/env bash
# Build "Avro Keyboard Revived.app" (with the input method nested inside),
# ad-hoc sign it, and produce the release artifacts:
#
#   <out-dir>/AvroKeyboardRevived-<version>-macos-universal.dmg
#   <out-dir>/AvroKeyboardRevived-<version>-macos-universal.app.tar.gz   (auto-updater)
#
# Usage: make-app.sh <version> <settings-binary> <input-method-binary> <out-dir>
#
#   <settings-binary>      universal build of crates/avro-app (avro-keyboard-revived)
#   <input-method-binary>  universal build of crates/avro-imk (AvroRevivedInput)
#
# Runs on macOS (needs codesign, hdiutil, ditto). Set AVRO_ALLOW_THIN=1 to
# accept single-architecture binaries for local test builds.

set -euo pipefail

die() {
    echo "make-app.sh: $*" >&2
    exit 1
}

[ "$#" -eq 4 ] || die "usage: make-app.sh <version> <settings-binary> <input-method-binary> <out-dir>"

VERSION=$1
SETTINGS_BIN=$2
IM_BIN=$3
OUT_DIR=$4

# Strip a leading "v" (tags like v1.2.3) and refuse anything that could break sed or paths.
VERSION=${VERSION#v}
[[ "$VERSION" =~ ^[0-9A-Za-z.+-]+$ ]] || die "invalid version '$VERSION'"
[ -f "$SETTINGS_BIN" ] || die "settings binary not found: $SETTINGS_BIN"
[ -f "$IM_BIN" ] || die "input method binary not found: $IM_BIN"

for tool in codesign hdiutil ditto; do
    command -v "$tool" >/dev/null 2>&1 || die "'$tool' not found (this script must run on macOS)"
done

HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)
ICNS="$ROOT/assets/logo/avro-keyboard-revived.icns"
MENU_ICON="$HERE/MenuIcon.tiff"
for f in "$ICNS" "$MENU_ICON" "$HERE/app-Info.plist" "$HERE/input-method-Info.plist"; do
    [ -f "$f" ] || die "missing $f"
done

APP_NAME="Avro Keyboard Revived"
IM_NAME="AvroRevivedInput"
BASE="AvroKeyboardRevived-$VERSION-macos-universal"

mkdir -p "$OUT_DIR"
OUT_DIR=$(cd "$OUT_DIR" && pwd)
WORK=$(mktemp -d "${TMPDIR:-/tmp}/avro-make-app.XXXXXX")
trap 'rm -rf "$WORK"' EXIT

check_arch() {
    local bin=$1 archs
    if ! archs=$(lipo -archs "$bin" 2>/dev/null); then
        archs=$(file -b "$bin")
    fi
    echo "  $(basename "$bin"): $archs"
    if [ "${AVRO_ALLOW_THIN:-0}" != "1" ]; then
        [[ "$archs" == *arm64* && "$archs" == *x86_64* ]] ||
            die "$bin is not a universal (arm64 + x86_64) binary; set AVRO_ALLOW_THIN=1 to allow"
    fi
}

fill_plist() { # template destination
    sed "s/@VERSION@/$VERSION/g" "$1" >"$2"
    if command -v plutil >/dev/null 2>&1; then
        plutil -lint -s "$2" || die "invalid plist $2"
    fi
}

echo "==> Checking binaries"
check_arch "$SETTINGS_BIN"
check_arch "$IM_BIN"

APP="$WORK/$APP_NAME.app"
IM="$APP/Contents/Resources/$IM_NAME.app"

echo "==> Assembling $APP_NAME.app ($VERSION)"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$SETTINGS_BIN" "$APP/Contents/MacOS/AvroKeyboardRevived"
chmod 755 "$APP/Contents/MacOS/AvroKeyboardRevived"
fill_plist "$HERE/app-Info.plist" "$APP/Contents/Info.plist"
printf 'APPL????' >"$APP/Contents/PkgInfo"
cp "$ICNS" "$APP/Contents/Resources/AppIcon.icns"

echo "==> Assembling $IM_NAME.app (input method)"
mkdir -p "$IM/Contents/MacOS" "$IM/Contents/Resources"
cp "$IM_BIN" "$IM/Contents/MacOS/$IM_NAME"
chmod 755 "$IM/Contents/MacOS/$IM_NAME"
fill_plist "$HERE/input-method-Info.plist" "$IM/Contents/Info.plist"
printf 'APPL????' >"$IM/Contents/PkgInfo"
cp "$ICNS" "$IM/Contents/Resources/AppIcon.icns"
cp "$MENU_ICON" "$IM/Contents/Resources/MenuIcon.tiff"

# Remove extended attributes (Finder info, quarantine) that break signing.
xattr -cr "$APP" 2>/dev/null || true

echo "==> Signing (ad-hoc)"
# Inner bundle first, then the outer one (--deep re-seals nested code too).
codesign --force --sign - --timestamp=none "$IM"
codesign --force --deep --sign - --timestamp=none "$APP"
codesign --verify --deep --strict --verbose=1 "$APP"

echo "==> Creating $BASE.app.tar.gz"
TGZ="$OUT_DIR/$BASE.app.tar.gz"
rm -f "$TGZ"
# COPYFILE_DISABLE: no AppleDouble "._*" files in the archive.
COPYFILE_DISABLE=1 tar -C "$WORK" -czf "$TGZ" "$APP_NAME.app"

echo "==> Creating $BASE.dmg"
DMG="$OUT_DIR/$BASE.dmg"
STAGE="$WORK/dmg"
mkdir -p "$STAGE"
ditto "$APP" "$STAGE/$APP_NAME.app"
ln -s /Applications "$STAGE/Applications"
rm -f "$DMG"
# hdiutil sometimes fails with "Resource busy" on CI machines: retry.
ok=0
for attempt in 1 2 3 4 5; do
    if hdiutil create -volname "$APP_NAME" -srcfolder "$STAGE" -fs HFS+ -format UDZO -ov "$DMG"; then
        ok=1
        break
    fi
    echo "hdiutil failed (attempt $attempt), retrying..." >&2
    sleep $((attempt * 3))
done
[ "$ok" = 1 ] || die "hdiutil create failed"

echo "==> Done"
ls -l "$DMG" "$TGZ"
