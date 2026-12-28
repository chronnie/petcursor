#!/bin/bash
# Builds the extension and installs it for the current user
set -eu
cd "$(dirname "$0")/.."
gnome/build.sh
gnome-extensions install --force dist/petcursor-gnome.zip
# gnome-extensions enable does not know a new extension before the next login
python3 - petcursor@chronnie <<'PY'
import ast, subprocess, sys
key = ['org.gnome.shell', 'enabled-extensions']
value = subprocess.check_output(['gsettings', 'get', *key], text=True).strip().replace('@as ', '')
enabled = ast.literal_eval(value)
enabled += [uuid for uuid in sys.argv[1:] if uuid not in enabled]
subprocess.check_call(['gsettings', 'set', *key, str(enabled)])
PY
echo "Done. Log out and back in to meet your pets."
