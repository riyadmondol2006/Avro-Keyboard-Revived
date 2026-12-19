#!/bin/sh
# Manual installation from the .tar.gz (for distributions without .deb/.rpm).
# Usage: sudo ./install.sh        (run from the extracted folder)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
install -Dm755 "$here/avro-keyboard-revived" /usr/bin/avro-keyboard-revived
install -Dm755 "$here/ibus-engine-avro-revived" /usr/libexec/ibus-engine-avro-revived
install -Dm644 "$here/avro-keyboard-revived.xml" /usr/share/ibus/component/avro-keyboard-revived.xml
install -Dm644 "$here/avro-keyboard-revived.desktop" /usr/share/applications/avro-keyboard-revived.desktop
install -Dm644 "$here/avro-keyboard-revived.svg" /usr/share/icons/hicolor/scalable/apps/avro-keyboard-revived.svg
install -Dm644 "$here/avro-keyboard-revived.png" /usr/share/icons/hicolor/256x256/apps/avro-keyboard-revived.png
if [ -d /run/systemd/system ]; then
    install -Dm644 "$here/avro-keyboard-revived-update.service" /usr/lib/systemd/system/avro-keyboard-revived-update.service
    install -Dm644 "$here/avro-keyboard-revived-update.timer" /usr/lib/systemd/system/avro-keyboard-revived-update.timer
    systemctl daemon-reload || true
    systemctl enable --now avro-keyboard-revived-update.timer || true
fi
command -v ibus >/dev/null 2>&1 && ibus write-cache --system >/dev/null 2>&1 || true
echo "Installed. Log out and back in (or run 'ibus restart'), then open 'Avro Keyboard Revived'."
