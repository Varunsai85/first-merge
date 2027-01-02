#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=14.0
export CARGO_TARGET_DIR="$PWD/target"
app="$CARGO_TARGET_DIR/First Merge.app"
mkdir -p "$app/Contents/MacOS"
cargo build --locked --release -p first-merge-macos
swiftc -swift-version 6 -O -parse-as-library -target "$(uname -m)-apple-macosx14.0" \
    -module-cache-path "$CARGO_TARGET_DIR/swift-cache" \
    -import-objc-header macos/bridge/FirstMerge.h macos/Sources/*.swift \
    "$CARGO_TARGET_DIR/release/libfirst_merge_macos.a" -o "$app/Contents/MacOS/First Merge"
cp macos/Info.plist "$app/Contents/"
codesign --force --sign - "$app"
