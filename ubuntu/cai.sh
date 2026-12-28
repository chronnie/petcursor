#!/bin/bash
# Cài mèo tam thể cho GNOME 49 (Ubuntu 25.10). Thêm --tai-dung nếu muốn tai dựng thay vì tai cụp.
set -eu; cd "$(dirname "$0")/.."; X="${HOME:?}/.local/share/gnome-shell/extensions"; U=meo-tam-the@local
[ -d "$X/eye-extended@als.kz" ] || { echo "Cài mèo cam trước: https://extensions.gnome.org/extension/3139/eye-extended/"; exit 1; }
B=core/tam-the; [ "${1:-}" = --tai-dung ] && B=core/tam-the-tai-dung
mkdir -p "$X/$U/cat"; cp ubuntu/$U/* "$X/$U/"; cp $B/*.png core/scales.json "$X/$U/cat/"; cp LICENSE "$X/$U/"
python3 - <<'P'
import ast, subprocess
k = ['org.gnome.shell', 'enabled-extensions']
l = ast.literal_eval(subprocess.check_output(['gsettings', 'get', *k], text=True).strip().replace('@as ', ''))
for u in ('eye-extended@als.kz', 'meo-tam-the@local'):
    if u not in l: l.append(u)
subprocess.check_call(['gsettings', 'set', *k, str(l)])
P
gsettings --schemadir "$X/eye-extended@als.kz/schemas" set org.gnome.shell.extensions.eye-extended cat-enable true
echo "Xong. Đăng xuất rồi đăng nhập lại để GNOME nạp mèo."
