#!/bin/sh
# Builds a universal (Apple silicon + Intel) build/KitKat.app at the repo root. Usage: sh mac/build.sh
# Experimental macOS 12 deployment target using the CLT Swift compatibility libraries.
set -eu
cd "$(dirname "$0")/.."
APP=build/KitKat.app
rm -rf "$APP" build/arch
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources/web" build/arch
for arch in arm64 x86_64; do
    xcrun swiftc -O -swift-version 5 -target "$arch-apple-macosx12.0" \
        -framework Cocoa -framework WebKit -o "build/arch/KitKat-$arch" mac/*.swift
done
lipo -create build/arch/KitKat-arm64 build/arch/KitKat-x86_64 -output "$APP/Contents/MacOS/KitKat"
cp mac/Info.plist "$APP/Contents/Info.plist"
cp web/*.html web/*.js web/THREE_LICENSE "$APP/Contents/Resources/web/"
cp mac/KitKat.icns "$APP/Contents/Resources/KitKat.icns"
sh mac/sign.sh "$APP"
echo "built $APP"
