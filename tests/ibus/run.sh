#!/bin/bash
# Run the IBus engine against a private ibus-daemon on an isolated D-Bus
# session bus. Usage: tests/ibus/run.sh [path/to/ibus-engine-avro-revived]
set -u
here=$(cd "$(dirname "$0")" && pwd)
BIN=${1:-$here/../../target/debug/ibus-engine-avro-revived}
BIN=$(realpath "$BIN")
work=$(mktemp -d)
mkdir -p "$work/comp" "$work/config" "$work/cache" "$work/data" "$work/avro"
"$BIN" --xml --exec "$BIN" > "$work/comp/avro.xml"
export XDG_CONFIG_HOME="$work/config" XDG_CACHE_HOME="$work/cache" XDG_DATA_HOME="$work/data"
export IBUS_COMPONENT_PATH="$work/comp"
# Unix socket paths must be short (< 108 bytes).
export IBUS_ADDRESS="unix:path=$(mktemp -u /tmp/aibXXXXXX)"
export AVRO_REVIVED_CONFIG_DIR="$work/avro"
unset DISPLAY WAYLAND_DISPLAY
dbus-run-session -- bash -c "
  ibus-daemon --address='$IBUS_ADDRESS' --panel=disable --emoji-extension=disable --config=disable --cache=none --single > '$work/daemon.log' 2>&1 &
  DPID=\$!
  sleep 2
  timeout 120 python3 '$here/client.py'
  rc=\$?
  kill \$DPID 2>/dev/null
  exit \$rc
"
rc=$?
if [ $rc -ne 0 ]; then
  echo '--- engine log'; cat "$work/avro/logs/ibus-engine.log" 2>/dev/null
  echo '--- daemon log'; cat "$work/daemon.log"
fi
exit $rc
