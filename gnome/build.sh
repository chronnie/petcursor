#!/bin/bash
# Builds dist/petcursor-gnome.zip. Needs Rust with the target wasm32-unknown-unknown.
set -eu
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export RUSTFLAGS="--remap-path-prefix=$PWD=. --remap-path-prefix=$HOME=~"
cargo build --release --locked -p petcursor-wasm --target wasm32-unknown-unknown
extension=gnome/petcursor@chronnie
cp "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/petcursor_wasm.wasm" $extension/petcursor.wasm
mkdir -p dist
rm -f dist/petcursor-gnome.zip
zip -qj dist/petcursor-gnome.zip $extension/* LICENSE
ls -lh dist/petcursor-gnome.zip
