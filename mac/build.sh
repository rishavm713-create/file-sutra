#!/bin/bash
# Builds the window for both Mac processors into $1.
set -euo pipefail
t=$(mktemp -d)
for arch in arm64 x86_64; do swiftc -O -target $arch-apple-macos12 "$(dirname "$0")/Window.swift" -o "$t/$arch"; done
lipo -create "$t/arm64" "$t/x86_64" -output "$1"
