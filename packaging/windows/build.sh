#!/bin/bash
# Cross-compiles dist/PetCursor.exe on macOS or Linux. Releases are built on Windows by CI instead.
# Needs Rust with the target x86_64-pc-windows-gnu, and: pip install ziglang cargo-zigbuild
set -eu
cd "$(dirname "$0")/../.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export RUSTFLAGS="--remap-path-prefix=$PWD=. --remap-path-prefix=$HOME=~"
(cd packaging/windows && python-zig rc /:auto-includes none petcursor.rc petcursor.res)
PETCURSOR_RES="$PWD/packaging/windows/petcursor.res" cargo zigbuild --release --locked -p petcursor --target x86_64-pc-windows-gnu
mkdir -p dist
cp "$CARGO_TARGET_DIR/x86_64-pc-windows-gnu/release/petcursor.exe" dist/PetCursor.exe
ls -lh dist/PetCursor.exe
