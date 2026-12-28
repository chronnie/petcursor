#!/bin/bash
# Builds dist/PetCursor.app and dist/PetCursor-macos.zip, for Intel and Apple silicon.
# Needs Rust with the targets x86_64-apple-darwin and aarch64-apple-darwin.
set -eu
cd "$(dirname "$0")/../.."
export MACOSX_DEPLOYMENT_TARGET=12.0
export RUSTFLAGS="--remap-path-prefix=$PWD=. --remap-path-prefix=$HOME=~"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
for arch in x86_64 aarch64; do
    cargo build --release --locked -p petcursor --target $arch-apple-darwin
done

app=dist/PetCursor.app
rm -rf dist/PetCursor.app dist/PetCursor-macos.zip dist/PetCursor.iconset
mkdir -p $app/Contents/MacOS $app/Contents/Resources dist/PetCursor.iconset
lipo -create "$CARGO_TARGET_DIR"/{x86_64,aarch64}-apple-darwin/release/petcursor -output $app/Contents/MacOS/PetCursor
cp packaging/macos/Info.plist $app/Contents/
cp LICENSE $app/Contents/Resources/
for size in 16 32 128 256 512; do
    sips -z $size $size assets/icon.png --out dist/PetCursor.iconset/icon_${size}x$size.png >/dev/null
    sips -z $((size * 2)) $((size * 2)) assets/icon.png --out dist/PetCursor.iconset/icon_${size}x$size@2x.png >/dev/null
done
iconutil -c icns dist/PetCursor.iconset -o $app/Contents/Resources/PetCursor.icns
rm -rf dist/PetCursor.iconset

codesign --force -s - $app
codesign --verify $app
(cd dist && ditto -c -k --keepParent PetCursor.app PetCursor-macos.zip)
ls -lh dist
