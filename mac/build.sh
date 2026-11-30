#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
source "$HOME/.cargo/env"
cargo build --release
APP=build/KitKat.app
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources/assets/coats"
cp target/release/kitkat "$APP/Contents/MacOS/KitKat"
cp mac/Info.plist "$APP/Contents/Info.plist"
cp assets/KitKat.icns "$APP/Contents/Resources/KitKat.icns"
cp assets/*.png "$APP/Contents/Resources/assets/"
cp assets/coats/*.png "$APP/Contents/Resources/assets/coats/"
codesign --force --deep --sign - "$APP"
echo "built $APP"
