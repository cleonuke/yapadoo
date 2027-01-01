#!/usr/bin/env bash
# Regenerates the desktop app's icons from icon.svg and tray.svg. Needs Node.js and ImageMagick.
set -euo pipefail
cd "$(dirname "$0")/../apps/desktop/icons"
tmp=$(mktemp -d)
trap 'rm -r "$tmp"' EXIT
tauri() { npx --yes @tauri-apps/cli@2.13.1 icon "$@" >/dev/null; }

tauri icon.svg -o "$tmp/all"
cp "$tmp"/all/{32x32.png,128x128.png,128x128@2x.png,icon.ico} .

# Mac icons have empty space around the tile, or they look bigger than their neighbors in the Dock.
tauri icon.svg -o "$tmp/large" -p 1024
convert "$tmp/large/1024x1024.png" -resize 824x824 -background none -gravity center -extent 1024x1024 PNG32:"$tmp/mac.png"
tauri "$tmp/mac.png" -o "$tmp/mac"
cp "$tmp/mac/icon.icns" .

tauri tray.svg -o "$tmp/tray" -p 64
cp "$tmp/tray/64x64.png" tray.png
