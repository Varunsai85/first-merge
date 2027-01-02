#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$PWD/target"
cargo build --locked -p first-merge-macos
swiftc -swift-version 6 -module-cache-path target/swift-cache \
    -import-objc-header macos/bridge/FirstMerge.h macos/Sources/Repository.swift \
    macos/Tests/main.swift target/debug/libfirst_merge_macos.a -o target/mac-tests
fixture=$(mktemp -d)
trap 'rm -rf "$fixture"' EXIT
git init -q -b main "$fixture"
git -C "$fixture" config user.name Test
git -C "$fixture" config user.email test@example.com
git -C "$fixture" config commit.gpgsign false
printf 'one\ntwo\n' > "$fixture/demo.txt"
git -C "$fixture" add demo.txt
git -C "$fixture" commit -q -m Initial
git -C "$fixture" switch -qc feature
printf 'one\nthree\n' > "$fixture/demo.txt"
printf 'unrelated\n' > "$fixture/another.txt"
git -C "$fixture" add another.txt
git -C "$fixture" commit -qa -m Change -m 'Full message body.'
git -C "$fixture" switch -q main
git -C "$fixture" merge -q --no-ff feature -m "Merge branch 'feature'"
git -C "$fixture" remote add origin 'https://user:secret@example.com/demo.git?key=secret'
target/mac-tests "$fixture"

swiftc -swift-version 6 -module-cache-path target/swift-cache -D FIRST_MERGE_PREVIEWS \
    macos/Sources/Repository.swift macos/Previews/Sample.swift macos/Tests/PreviewChecks.swift \
    -o target/preview-tests
target/preview-tests
