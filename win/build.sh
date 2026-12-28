#!/bin/bash
# Cần: rust (target x86_64-pc-windows-gnu), cargo-zigbuild, ziglang
set -e; cd "$(dirname "$0")/.."; echo '1 ICON "meo.ico"' > win/meo.rc
(cd win && python-zig rc /:auto-includes none meo.rc meo.res)
MEO_RES="$PWD/win/meo.res" cargo zigbuild --release -p meo --target x86_64-pc-windows-gnu
mkdir -p dist && cp "$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')/x86_64-pc-windows-gnu/release/meo.exe" dist/Meo.exe && ls -lh dist/Meo.exe
