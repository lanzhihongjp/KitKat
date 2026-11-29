#!/bin/sh
# Builds the universal app and packs dist/KitKat-macOS.zip plus its SHA-256.
# This fork has no automatic updater, so no update manifest is generated.
# Usage: sh mac/package.sh
set -eu
cd "$(dirname "$0")/.."
sh mac/build.sh
rm -rf dist
mkdir -p dist
# ditto keeps the bundle's symlinks and permission bits intact; zip(1) would flatten them.
ditto -c -k --keepParent build/KitKat.app dist/KitKat-macOS.zip
# Hash from inside dist/ so `shasum -c KitKat-macOS.zip.sha256` works next to the download.
(cd dist && shasum -a 256 KitKat-macOS.zip | tee KitKat-macOS.zip.sha256)
ls -lh dist
