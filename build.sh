#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
if ! command -v cargo >/dev/null; then source "$HOME/.cargo/env"; fi
export MACOSX_DEPLOYMENT_TARGET=13.0
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
cargo build --locked --release
out="${1:-$PWD/dist}"
app="$out/Kitsu.app/Contents"
mkdir -p "$app/MacOS" "$app/Resources/zsh"
cp resources/Info.plist "$app/"
cp shell/.zshenv "$app/Resources/zsh/"
iconset="$CARGO_TARGET_DIR/Kitsu.iconset"
mkdir -p "$iconset"
for px in 16 32 128 256 512; do
  sips -z "$px" "$px" resources/icon.png --out "$iconset/icon_${px}x${px}.png" >/dev/null
  sips -z "$((px*2))" "$((px*2))" resources/icon.png --out "$iconset/icon_${px}x${px}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Resources/Kitsu.icns"
cp "$CARGO_TARGET_DIR/release/kitsu" "$app/MacOS/Kitsu.new"
mv "$app/MacOS/Kitsu.new" "$app/MacOS/Kitsu"
codesign -f -s - "$out/Kitsu.app"
codesign --verify --deep --strict "$out/Kitsu.app"
echo "Built $out/Kitsu.app"
