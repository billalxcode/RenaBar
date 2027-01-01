#!/usr/bin/env bash
# Build and package RenaBar.app for macOS.
set -euo pipefail
cd "$(dirname "$0")/.."

APP_NAME="RenaBar"
APP_DIR="dist/${APP_NAME}.app"
CONTENTS="${APP_DIR}/Contents"
ICONSET="target/AppIcon.iconset"

cargo build --release -p renabar-app

rm -rf "${APP_DIR}" "${ICONSET}"
mkdir -p "${CONTENTS}/MacOS" "${CONTENTS}/Resources" "${ICONSET}"

cp target/release/renabar "${CONTENTS}/MacOS/renabar"
cp assets/Info.plist "${CONTENTS}/Info.plist"
printf 'APPL????' > "${CONTENTS}/PkgInfo"

for sz in 16 32 128 256 512; do
    rsvg-convert -w "${sz}" -h "${sz}" assets/icon.svg -o "${ICONSET}/icon_${sz}x${sz}.png"
    sz2=$((sz * 2))
    rsvg-convert -w "${sz2}" -h "${sz2}" assets/icon.svg -o "${ICONSET}/icon_${sz}x${sz}@2x.png"
done

iconutil -c icns "${ICONSET}" -o "${CONTENTS}/Resources/AppIcon.icns"
rm -rf "${ICONSET}"

codesign --force --deep --sign - "${APP_DIR}"
echo "Built ${APP_DIR}"
