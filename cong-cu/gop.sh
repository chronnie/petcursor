#!/bin/bash
# Gộp não mèo thành một file chạy được ngoài GNOME
cd "$(dirname "$0")/.."; U=ubuntu/meo-tam-the@local
{ echo "// SPDX-License-Identifier: GPL-3.0-or-later. Tự sinh từ cong-cu/gop.sh, đừng sửa tay."; echo "(function () { 'use strict';"
  sed -E 's/^export //' $U/catBrain.js; sed -E '/^import /d; s/^export //; s/^const (clamp) = .*$//' $U/tamTheBrain.js; cat core/vo.js; echo "})();"; } > core/meo.js
