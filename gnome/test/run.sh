#!/bin/bash
# Tests the extension in a GNOME Shell without a screen. Leaves pictures in the folder
# given as the argument. Uses its own home folder, so it does not touch your settings.
set -eu
cd "$(dirname "$0")/../.."
out=$(realpath -m "${1:?folder for the pictures}")
mkdir -p "$out"
home=$(mktemp -d)
export HOME="$home" XDG_CONFIG_HOME="$home/config" XDG_CACHE_HOME="$home/cache" XDG_DATA_HOME="$home/data" XDG_STATE_HOME="$home/state"
export XDG_RUNTIME_DIR="$home/run" GSETTINGS_BACKEND=keyfile PETCURSOR_TEST="$out" PETCURSOR_CONFIG="$home/petcursor" NO_AT_BRIDGE=1
unset DISPLAY WAYLAND_DISPLAY SESSION_MANAGER DBUS_SESSION_BUS_ADDRESS
mkdir -m 700 -p "$XDG_RUNTIME_DIR"
extensions="$XDG_DATA_HOME/gnome-shell/extensions"
mkdir -p "$extensions" "$PETCURSOR_CONFIG" "$XDG_CONFIG_HOME"
unzip -q dist/petcursor-gnome.zip -d "$extensions/petcursor@chronnie"
cp -r gnome/test/driver@petcursor "$extensions/"
# Otherwise GNOME looks for updates and loads everything twice
version=$(gnome-shell --version | grep -oE '[0-9]+' | head -1)
touch "$XDG_DATA_HOME/gnome-shell/update-check-$version"
settings() {
    cat > "$PETCURSOR_CONFIG/settings.txt" <<S
distance = 150

[pet]
name = Miu

[pet]
name = Rex
species = dog
pattern = solid
ears = floppy
main = #e4b06a
second = #9c6438
light = #fff3de
roundness = 40

[pet]
name = Sói
species = dog
pattern = solid
main = #707886
light = #f6f8fa
place = bottom-right
S
}

echo "== the settings window"
settings
GSK_RENDERER=cairo LIBGL_ALWAYS_SOFTWARE=1 GDK_BACKEND=x11 timeout 90 xvfb-run -a -s '-screen 0 1280x1024x24' dbus-run-session -- \
    gjs -m gnome/test/window.js "$extensions/petcursor@chronnie"

echo "== the pets, in GNOME $version"
settings
rm -f "$out/result"
cat > "$home/session.sh" <<'S'
gsettings set org.gnome.shell enabled-extensions "['petcursor@chronnie', 'driver@petcursor']"
gsettings set org.gnome.shell welcome-dialog-last-shown-version '99'
gnome-shell --headless --wayland --no-x11 --virtual-monitor 1280x720 &
shell=$!
for _ in $(seq 120); do
    [ -e "$PETCURSOR_TEST/result" ] && break
    kill -0 $shell 2>/dev/null || break
    sleep 1
done
kill $shell 2>/dev/null
S
timeout 180 dbus-run-session -- bash "$home/session.sh" > "$out/shell.log" 2>&1 || true
grep -aE 'PETCURSOR|petcursor|JS ERROR' "$out/shell.log" | sed 's/^.*PETCURSOR //' || true
if [ "$(cat "$out/result" 2>/dev/null)" != passed ]; then
    tail -40 "$out/shell.log"
    exit 1
fi
