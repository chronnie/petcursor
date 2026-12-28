#!/bin/bash
# Cần: rust với target x86_64-apple-darwin và aarch64-apple-darwin
set -e; cd "$(dirname "$0")/.."; export MACOSX_DEPLOYMENT_TARGET=12.0 RUSTFLAGS="--remap-path-prefix=$PWD=. --remap-path-prefix=$HOME=~"
for a in x86_64 aarch64; do cargo build --release --locked -p meo --target $a-apple-darwin; done
T=$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')
A="dist/Meo.app"; rm -rf "$A"; mkdir -p "$A/Contents/MacOS" "$A/Contents/Resources"; B=$(mktemp -d)
lipo -create $T/{x86_64,aarch64}-apple-darwin/release/meo -o "$A/Contents/MacOS/Meo"; cp LICENSE "$A/Contents/Resources/"
mkdir $B/i.iconset; for s in 16 32 128 256 512; do sips -z $s $s core/icon.png --out $B/i.iconset/icon_${s}x$s.png >/dev/null; sips -z $((s*2)) $((s*2)) core/icon.png --out $B/i.iconset/icon_${s}x$s@2x.png >/dev/null; done
iconutil -c icns $B/i.iconset -o "$A/Contents/Resources/Meo.icns"; cp mac/Info.plist "$A/Contents/Info.plist"
codesign --force -s - "$A"; codesign --verify "$A"; rm -rf $B; (cd dist && rm -f Meo-mac.zip && ditto -c -k --keepParent Meo.app Meo-mac.zip); ls -lh dist
