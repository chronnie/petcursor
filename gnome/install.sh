#!/bin/bash
# Installs the calico cat for GNOME 49. Pass --upright-ears for the variant without folded ears.
set -eu
cd "$(dirname "$0")/.."
extensions="${HOME:?}/.local/share/gnome-shell/extensions"
ginger=eye-extended@als.kz
calico=calico-cat@petcursor

if [ ! -d "$extensions/$ginger" ]; then
    echo "Install the ginger cat first: https://extensions.gnome.org/extension/3139/eye-extended/" >&2
    exit 1
fi
images=assets/calico
[ "${1:-}" = --upright-ears ] && images=assets/calico-upright

mkdir -p "$extensions/$calico/cat"
cp gnome/$calico/* LICENSE "$extensions/$calico/"
cp $images/*.png assets/scales.json "$extensions/$calico/cat/"

# gnome-extensions enable does not know a new extension before the next login
python3 - "$ginger" "$calico" <<'PY'
import ast, subprocess, sys
key = ['org.gnome.shell', 'enabled-extensions']
value = subprocess.check_output(['gsettings', 'get', *key], text=True).strip().replace('@as ', '')
enabled = ast.literal_eval(value)
enabled += [uuid for uuid in sys.argv[1:] if uuid not in enabled]
subprocess.check_call(['gsettings', 'set', *key, str(enabled)])
PY
gsettings --schemadir "$extensions/$ginger/schemas" set org.gnome.shell.extensions.eye-extended cat-enable true
echo "Done. Log out and back in to meet the cats."
